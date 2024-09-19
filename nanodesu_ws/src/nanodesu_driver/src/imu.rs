use std::{
    f64::consts::PI,
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

use anyhow::{anyhow, Context};
use nalgebra::{UnitQuaternion, Vector3};
use tokio::io::AsyncReadExt;
use tokio_serial::{SerialPortBuilderExt, SerialStream};

use r2r::QosProfile;

const GRAVITY_ACCELERATION: f64 = 9.8;

enum DataPacket {
    LinearAcceleration(Vector3<f64>),
    AngularVelocity(Vector3<f64>),
    Angle(Vector3<f64>),
}

struct ImuSerial {
    serial: SerialStream,
}

impl ImuSerial {
    async fn new() -> anyhow::Result<Self> {
        let serial = tokio_serial::new("/dev/imu", 9600).open_native_async()?;

        let res = Self { serial };

        // if res.read_packet().await.is_err() {
        //     return Err(anyhow!("Cannot connect to '/dev/imu'"));
        // }
        Ok(res)
    }

    pub async fn read_raw_packet(&mut self) -> anyhow::Result<[u8; 11]> {
        let mut buf = [0u8; 11];
        self.serial
            .read(&mut buf)
            .await
            .context("read_raw_packet: 1")?;
        let (start, nbuf) = if let Some(i) = buf.iter().position(|x| x == &0x55) {
            if i != 0 {
                let mut nbuf = Vec::with_capacity(i);
                self.serial
                    .read_exact(&mut nbuf)
                    .await
                    .context("read_raw_packet: 4")?;
                (i, nbuf)
            } else {
                (0, Vec::new())
            }
        } else {
            return Err(anyhow!("cannot find header '0x55'")).context("read_raw_packet: 3");
        };
        let pre = buf[start..].to_vec();
        for (i, byte) in pre.into_iter().chain(nbuf.into_iter()).enumerate() {
            buf[i] = byte;
        }
        match buf[1] {
            0x51..=0x53 => {}
            ty => {
                return Err(anyhow!("unknown type: '{}'", ty)).context("read_raw_packet: 6");
            }
        }
        // let presum = buf[..=9].iter().fold(0u8, |x, y| x.wrapping_add(*y));
        // if presum != buf[10] {
        //     println!(
        //         "packet: {}",
        //         buf.iter()
        //             .map(|x| format!("{:x}", x))
        //             .collect::<Vec<_>>()
        //             .join(",")
        //     );
        //     println!("mismatch: {} != {}", presum, buf[10]);
        //     return Err(anyhow!("sum mismatch")).context("read_raw_packet: 5");
        // }
        Ok(buf)
    }

    pub async fn read_packet(&mut self) -> anyhow::Result<DataPacket> {
        let raw_packet = self.read_raw_packet().await.context("read_packet: 1")?;
        match raw_packet[1] {
            0x51 => {
                let ax = (i16::from_ne_bytes(
                    (((raw_packet[3] as u16) << 8) | (raw_packet[2] as u16)).to_ne_bytes(),
                ) as f64
                    / 32768.)
                    * 16.
                    * GRAVITY_ACCELERATION;
                let ay = (i16::from_ne_bytes(
                    (((raw_packet[5] as u16) << 8) | (raw_packet[4] as u16)).to_ne_bytes(),
                ) as f64
                    / 32768.)
                    * 16.
                    * GRAVITY_ACCELERATION;
                let az = (i16::from_ne_bytes(
                    (((raw_packet[7] as u16) << 8) | (raw_packet[6] as u16)).to_ne_bytes(),
                ) as f64
                    / 32768.)
                    * 16.
                    * GRAVITY_ACCELERATION;
                Ok(DataPacket::LinearAcceleration(Vector3::new(ax, ay, az)))
            }
            0x52 => {
                let ax = (i16::from_ne_bytes(
                    (((raw_packet[3] as u16) << 8) | (raw_packet[2] as u16)).to_ne_bytes(),
                ) as f64
                    / 32768.)
                    * PI
                    / 180.
                    * 2000.;
                let ay = (i16::from_ne_bytes(
                    (((raw_packet[5] as u16) << 8) | (raw_packet[4] as u16)).to_ne_bytes(),
                ) as f64
                    / 32768.)
                    * PI
                    / 180.
                    * 2000.;
                let az = (i16::from_ne_bytes(
                    (((raw_packet[7] as u16) << 8) | (raw_packet[6] as u16)).to_ne_bytes(),
                ) as f64
                    / 32768.)
                    * PI
                    / 180.
                    * 2000.;
                Ok(DataPacket::AngularVelocity(Vector3::new(ax, ay, az)))
            }
            0x53 => {
                let ax = (i16::from_ne_bytes(
                    (((raw_packet[3] as u16) << 8) | (raw_packet[2] as u16)).to_ne_bytes(),
                ) as f64
                    / 32768.)
                    * 180.
                    * PI
                    / 180.;
                let ay = (i16::from_ne_bytes(
                    (((raw_packet[5] as u16) << 8) | (raw_packet[4] as u16)).to_ne_bytes(),
                ) as f64
                    / 32768.)
                    * 180.
                    * PI
                    / 180.;
                let az = (i16::from_ne_bytes(
                    (((raw_packet[7] as u16) << 8) | (raw_packet[6] as u16)).to_ne_bytes(),
                ) as f64
                    / 32768.)
                    * 180.
                    * PI
                    / 180.;
                Ok(DataPacket::Angle(Vector3::new(ax, ay, az)))
            }
            _ => {
                unreachable!()
            }
        }
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let serial = Arc::new(tokio::sync::Mutex::new(ImuSerial::new().await.unwrap()));

    let ctx = r2r::Context::create()?;
    let mut node = r2r::Node::create(ctx, "imu", "/nanodesu_driver")?;

    let logger = node.logger().to_owned();

    r2r::log_info!(&logger, "connected to '/dev/imu'");

    let imu_pub =
        node.create_publisher::<r2r::sensor_msgs::msg::Imu>("/imu", QosProfile::default())?;

    let nodespin = tokio::task::spawn_blocking(move || loop {
        node.spin_once(std::time::Duration::from_millis(10));
    });

    let read_task = {
        let logger = logger.to_owned();
        let serial_read = serial;

        tokio::spawn(async move {
            let serial_read = serial_read;

            r2r::log_info!(&logger, "reader started");

            let (mut linear_acceleration, mut angular_velocity, mut orientation) = (
                Vector3::zeros(),
                Vector3::zeros(),
                UnitQuaternion::identity(),
            );
            loop {
                let mut serial_read = serial_read.lock().await;
                match serial_read.read_packet().await {
                    Err(_err) => {
                        // r2r::log_warn!(&logger, "Read failed: '{}'", err);
                    }
                    Ok(packet) => match packet {
                        DataPacket::LinearAcceleration(vec) => {
                            linear_acceleration = vec;
                        }
                        DataPacket::AngularVelocity(vec) => {
                            angular_velocity = vec;
                        }
                        DataPacket::Angle(vec) => {
                            orientation = UnitQuaternion::from_euler_angles(vec.x, vec.y, vec.z);
                        }
                    },
                }
                let time_stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
                if let Err(err) = imu_pub.publish(&r2r::sensor_msgs::msg::Imu {
                    header: r2r::std_msgs::msg::Header {
                        stamp: r2r::builtin_interfaces::msg::Time {
                            sec: time_stamp.as_secs() as i32,
                            nanosec: time_stamp.subsec_nanos(),
                        },
                        frame_id: "imu_link".to_string(),
                    },
                    orientation: r2r::geometry_msgs::msg::Quaternion {
                        x: orientation.i,
                        y: orientation.j,
                        z: orientation.k,
                        w: orientation.w,
                    },
                    orientation_covariance: Vec::from([-1.; 9]),
                    angular_velocity: r2r::geometry_msgs::msg::Vector3 {
                        x: angular_velocity.x,
                        y: angular_velocity.y,
                        z: angular_velocity.z,
                    },
                    angular_velocity_covariance: Vec::from([-1.; 9]),
                    linear_acceleration: r2r::geometry_msgs::msg::Vector3 {
                        x: linear_acceleration.x,
                        y: linear_acceleration.y,
                        z: linear_acceleration.z,
                    },
                    linear_acceleration_covariance: Vec::from([-1.; 9]),
                }) {
                    r2r::log_warn!(&logger, "send msg failed: {}", err);
                }
            }
        })
    };

    read_task.await?;

    nodespin.await?;
    Ok(())
}
