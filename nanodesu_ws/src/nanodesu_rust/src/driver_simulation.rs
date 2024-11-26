use std::time::Duration;

use futures::StreamExt;
use nalgebra::{Rotation3, UnitQuaternion, Vector3};
use r2r::QosProfile;

#[derive(Debug)]
struct Robot {
    pub transform: Vector3<f64>,
    pub velocity: Vector3<f64>,
}

impl Default for Robot {
    fn default() -> Self {
        Self {
            transform: Vector3::zeros(),
            velocity: Vector3::zeros(),
        }
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let ctx = r2r::Context::create()?;
    let mut node = r2r::Node::create(ctx, "simulation", "nanodesu_driver")?;

    let timer_spin = tokio::task::spawn({
        let mut robot = Robot::default();
        let logger = node.logger().to_owned();
        let mut timer = node.create_timer(Duration::from_micros(100))?;
        let clock = node.get_ros_clock();
        let map_to_baselink_pub = tf_r2r::TfBroadcaster::new(&mut node);
        let odom_pub =
            node.create_publisher::<r2r::nav_msgs::msg::Odometry>("/odom", QosProfile::default())?;
        let mut cmd_vel_sub =
            node.subscribe::<r2r::geometry_msgs::msg::Twist>("/cmd_vel", QosProfile::default())?;
        let mut last_time = clock
            .lock()
            .expect("lock failed")
            .get_now()
            .expect("get now failed");

        async move {
            loop {
                enum Select {
                    Twist(r2r::geometry_msgs::msg::Twist),
                    Tick,
                }
                let select = tokio::select! {
                    twist = cmd_vel_sub.next() => {
                        Select::Twist(twist.unwrap())
                    }
                    _tick = timer.tick() => {
                        Select::Tick
                    }
                };

                match select {
                    Select::Twist(twist) => {
                        robot.velocity.x = twist.linear.x;
                        robot.velocity.y = twist.linear.y;
                        robot.velocity.z = twist.angular.z;
                    }
                    Select::Tick => {
                        let now = clock
                            .lock()
                            .expect("lock failed")
                            .get_now()
                            .expect("get now failed");

                        let delta = now - last_time;
                        let delta_secs = delta.as_secs_f64();
                        last_time = now;

                        let delta_translation = {
                            Rotation3::from_euler_angles(0., 0., robot.transform.z)
                                * Vector3::new(
                                    robot.velocity.x * delta_secs,
                                    robot.velocity.y * delta_secs,
                                    0.,
                                )
                        };
                        robot.transform.x += delta_translation.x;
                        robot.transform.y += delta_translation.y;
                        robot.transform.z += robot.velocity.z * delta_secs;

                        let quat = UnitQuaternion::from_euler_angles(0., 0., robot.transform.z);

                        let odom_pub_res = odom_pub.publish(&r2r::nav_msgs::msg::Odometry {
                            header: r2r::std_msgs::msg::Header {
                                stamp: r2r::builtin_interfaces::msg::Time {
                                    sec: now.as_secs() as i32,
                                    nanosec: now.subsec_nanos(),
                                },
                                frame_id: "odom".to_string(),
                            },
                            child_frame_id: "base_link".to_string(),
                            pose: r2r::geometry_msgs::msg::PoseWithCovariance {
                                pose: r2r::geometry_msgs::msg::Pose {
                                    position: r2r::geometry_msgs::msg::Point {
                                        x: robot.transform.x,
                                        y: robot.transform.y,
                                        z: 0.,
                                    },
                                    orientation: r2r::geometry_msgs::msg::Quaternion {
                                        x: quat.i,
                                        y: quat.j,
                                        z: quat.k,
                                        w: quat.w,
                                    },
                                },
                                covariance: vec![0.; 6 * 6],
                            },
                            twist: r2r::geometry_msgs::msg::TwistWithCovariance {
                                twist: r2r::geometry_msgs::msg::Twist {
                                    linear: r2r::geometry_msgs::msg::Vector3 {
                                        x: robot.velocity.x,
                                        y: robot.velocity.y,
                                        z: 0.,
                                    },
                                    angular: r2r::geometry_msgs::msg::Vector3 {
                                        x: 0.,
                                        y: 0.,
                                        z: robot.velocity.z,
                                    },
                                },
                                covariance: vec![0.; 6 * 6],
                            },
                        });

                        if let Err(err) = odom_pub_res {
                            r2r::log_warn!(&logger, "{:?}", err);
                        }

                        let send_res = map_to_baselink_pub.send_transform(
                            r2r::geometry_msgs::msg::TransformStamped {
                                header: r2r::std_msgs::msg::Header {
                                    stamp: r2r::builtin_interfaces::msg::Time {
                                        sec: now.as_secs() as i32,
                                        nanosec: now.subsec_nanos(),
                                    },
                                    frame_id: "odom".to_string(),
                                },
                                child_frame_id: "base_link".to_string(),
                                transform: r2r::geometry_msgs::msg::Transform {
                                    translation: r2r::geometry_msgs::msg::Vector3 {
                                        x: robot.transform.x,
                                        y: robot.transform.y,
                                        z: 0.,
                                    },
                                    rotation: r2r::geometry_msgs::msg::Quaternion {
                                        x: quat.i,
                                        y: quat.j,
                                        z: quat.k,
                                        w: quat.w,
                                    },
                                },
                            },
                        );
                        if let Err(err) = send_res {
                            r2r::log_warn!(&logger, "{:?}", err);
                        }

                        let send_res = map_to_baselink_pub.send_transform(
                            r2r::geometry_msgs::msg::TransformStamped {
                                header: r2r::std_msgs::msg::Header {
                                    stamp: r2r::builtin_interfaces::msg::Time {
                                        sec: now.as_secs() as i32,
                                        nanosec: now.subsec_nanos(),
                                    },
                                    frame_id: "map".to_string(),
                                },
                                child_frame_id: "odom".to_string(),
                                transform: r2r::geometry_msgs::msg::Transform {
                                    translation: r2r::geometry_msgs::msg::Vector3 {
                                        x: 0.,
                                        y: 0.,
                                        z: 0.,
                                    },
                                    rotation: r2r::geometry_msgs::msg::Quaternion {
                                        x: 0.,
                                        y: 0.,
                                        z: 0.,
                                        w: 1.,
                                    },
                                },
                            },
                        );

                        if let Err(err) = send_res {
                            r2r::log_warn!(&logger, "{:?}", err);
                        }
                    }
                }
            }
        }
    });

    let nodespin = tokio::task::spawn_blocking({
        move || loop {
            node.spin_once(std::time::Duration::from_millis(100));
        }
    });

    timer_spin.await?;
    nodespin.await?;

    Ok(())
}
