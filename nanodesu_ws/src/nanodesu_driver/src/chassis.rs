use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

use futures::{StreamExt, TryStreamExt};
use nalgebra::Vector3;
use tokio::io::AsyncWriteExt;
use tokio_serial::{SerialPort, SerialPortBuilderExt, SerialStream};

use r2r::{
    geometry_msgs::msg::{Quaternion, TransformStamped, Twist},
    QosProfile,
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut serial = ChassisSerial::new().await?;

    let ctx = r2r::Context::create()?;
    let mut node = r2r::Node::create(ctx, "chassis", "nanodesu_driver")?;
    let spin_dur = std::time::Duration::from_millis(100);
    let mut cmd_vel =
        node.subscribe::<r2r::geometry_msgs::msg::Twist>("/cmd_vel", QosProfile::default())?;

    let nodespin = tokio::task::spawn_blocking(move || async move {
        loop {
            node.spin_once(spin_dur);
        }
    });

    while let Some(msg) = cmd_vel.next().await {
        let x: f64 = msg.linear.x;
        let y: f64 = msg.linear.y;
        let a: f64 = msg.angular.z;

        serial.set_vel(Vector3::new(x, y, a)).await?;
    }

    let _ = nodespin.await;
    Ok(())
}

struct ChassisSerial {
    serial: SerialStream,
}

impl ChassisSerial {
    async fn new() -> anyhow::Result<Self> {
        let mut serial = tokio_serial::new("/dev/ttyUSB0", 115200).open_native_async()?;
        serial.write_all(b"\x11").await?;
        tokio::time::sleep(Duration::from_secs_f32(0.001)).await;
        serial.write_all(b"\x00").await?;
        tokio::time::sleep(Duration::from_secs_f32(0.001)).await;
        serial.write_all(b"\x00").await?;
        tokio::time::sleep(Duration::from_secs_f32(0.001)).await;
        serial.write_all(b"\x00").await?;
        tokio::time::sleep(Duration::from_secs_f32(0.001)).await;
        serial.write_all(b"\x00").await?;
        tokio::time::sleep(Duration::from_secs_f32(0.001)).await;
        serial.write_all(b"\x00").await?;
        tokio::time::sleep(Duration::from_secs_f32(0.001)).await;
        serial.write_all(b"\x00").await?;
        tokio::time::sleep(Duration::from_secs_f32(0.001)).await;
        serial.write_all(b"\x00").await?;
        tokio::time::sleep(Duration::from_secs_f32(0.001)).await;
        serial.write_all(b"\x00").await?;
        tokio::time::sleep(Duration::from_secs_f32(0.001)).await;

        Ok(Self { serial })
    }

    async fn set_vel(&mut self, vel: nalgebra::Vector3<f64>) -> anyhow::Result<()> {
        fn msb_lsb_of_int(x: i32) -> (String, String) {
            let x = format!("{:04x}", x & 0xffff);
            let x_msb = x[..2].to_string();
            let x_lsb = x[(x.len() - 2)..].to_string();
            (x_msb, x_lsb)
        }

        let x = (vel.x * 1000.) as i32;
        let y = (vel.y * 1000.) as i32;
        let a = (vel.z * 1000.) as i32;
        let (x_msb, x_lsb) = msb_lsb_of_int(x);
        let (y_msb, y_lsb) = msb_lsb_of_int(y);
        let (a_msb, a_lsb) = msb_lsb_of_int(a);

        self.serial.write_all(&[0xAA]).await?;
        tokio::time::sleep(Duration::from_secs_f32(0.0004)).await;
        self.serial.write_all(&[0xBB]).await?;
        tokio::time::sleep(Duration::from_secs_f32(0.0004)).await;
        self.serial.write_all(b"\x0A").await?;
        tokio::time::sleep(Duration::from_secs_f32(0.0004)).await;
        self.serial.write_all(b"\x12").await?;
        tokio::time::sleep(Duration::from_secs_f32(0.0004)).await;
        self.serial.write_all(b"\x02").await?;
        tokio::time::sleep(Duration::from_secs_f32(0.0004)).await;

        self.serial.write_all(x_lsb.as_bytes()).await?;
        tokio::time::sleep(Duration::from_secs_f32(0.0004)).await;
        self.serial.write_all(x_msb.as_bytes()).await?;
        tokio::time::sleep(Duration::from_secs_f32(0.0004)).await;

        self.serial.write_all(y_lsb.as_bytes()).await?;
        tokio::time::sleep(Duration::from_secs_f32(0.0004)).await;
        self.serial.write_all(y_msb.as_bytes()).await?;
        tokio::time::sleep(Duration::from_secs_f32(0.0004)).await;

        self.serial.write_all(a_lsb.as_bytes()).await?;
        tokio::time::sleep(Duration::from_secs_f32(0.0004)).await;
        self.serial.write_all(a_msb.as_bytes()).await?;
        tokio::time::sleep(Duration::from_secs_f32(0.0004)).await;

        self.serial.write_all(b"\x00").await?;
        tokio::time::sleep(Duration::from_secs_f32(0.0004)).await;
        todo!()
    }
}
