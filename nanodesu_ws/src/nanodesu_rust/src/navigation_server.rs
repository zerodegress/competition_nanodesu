use std::{
    f64::consts::PI,
    sync::{Arc, RwLock},
    time::Duration,
};

use futures::StreamExt;
use nalgebra::{Isometry2, Point2, Quaternion, Translation2, UnitComplex, UnitQuaternion};
use pid::Pid;

use r2r::{geometry_msgs, nanodesu_msgs, QosProfile};

struct NavigationServer {
    robot_pose: Arc<RwLock<Isometry2<f64>>>,
    cmd_vel_pub: r2r::Publisher<geometry_msgs::msg::Twist>,
    sample_timer: r2r::Timer,
    sample_duration: Duration,
    xy_tolerance: f64,
    a_tolerance: f64,
    forward_x_pid: [f64; 3],
    forward_y_pid: [f64; 3],
    spin_pid: [f64; 3],
}

impl NavigationServer {
    fn new(
        node: &mut r2r::Node,
        robot_pose: Arc<RwLock<Isometry2<f64>>>,
        cmd_vel_pub: r2r::Publisher<geometry_msgs::msg::Twist>,
        forward_x_pid: [f64; 3],
        forward_y_pid: [f64; 3],
        spin_pid: [f64; 3],
    ) -> Self {
        Self {
            sample_timer: {
                {
                    node.create_timer(Duration::from_secs_f64(0.05))
                        .expect("create timer failed")
                }
            },
            sample_duration: Duration::from_secs_f64(0.05),
            robot_pose,
            cmd_vel_pub,
            xy_tolerance: 0.05,
            a_tolerance: 0.1,
            forward_x_pid,
            forward_y_pid,
            spin_pid,
        }
    }
}

impl NavigationServer {
    async fn stop(&mut self) {
        let _ = self
            .cmd_vel_pub
            .publish(&geometry_msgs::msg::Twist::default());
    }

    pub async fn turn_to_angle(&mut self, angle: f64) {
        let mut _last_pose = *self.robot_pose.read().expect("read failed");
        let timer = &mut self.sample_timer;
        let mut a_pid_controller = Pid::new(0, 2.0);
        a_pid_controller.p(self.spin_pid[0], 100.0);
        a_pid_controller.i(self.spin_pid[1], 100.0);
        a_pid_controller.d(self.spin_pid[2], 100.0);
        loop {
            let delta = timer.tick().await.expect("tick failed");
            let pose = *self.robot_pose.read().expect("read failed");
            // println!("goal:{:?}", (angle - pose.rotation.angle()).abs());
            let diff = {
                let diff = pose.rotation.angle() - angle;
                if diff.abs() > PI {
                    -diff.signum() * (2. * PI - diff.abs())
                } else {
                    diff
                }
            };
            // println!("diff: {}", diff);
            if diff.abs() <= self.a_tolerance {
                self.stop().await;
                break;
            }
            let ctrl = a_pid_controller.next_control_output(diff);
            // println!("ctrl: {}", ctrl.output);
            let ctrl_output =
                ctrl.output * delta.as_secs_f64() / self.sample_duration.as_secs_f64();

            if let Err(_err) = self.cmd_vel_pub.publish(&geometry_msgs::msg::Twist {
                linear: geometry_msgs::msg::Vector3::default(),
                angular: geometry_msgs::msg::Vector3 {
                    z: if ctrl_output.abs() < 0.5 {
                        0.5 * ctrl_output.signum()
                    } else {
                        ctrl_output
                    },
                    ..Default::default()
                },
            }) {
                // TODO
            }
        }
        tokio::time::sleep(Duration::from_secs_f64(2.)).await;
        // self.trans_to_position(cur_pose.translation.x, cur_pose.translation.y)
        //     .await;
    }

    pub async fn forward_to_position(&mut self, x: f64, y: f64) {
        let (mut last_pose, cur_angle) = {
            let pose = self.robot_pose.read().expect("read failed");
            (*pose, pose.rotation.angle())
        };
        let timer = &mut self.sample_timer;
        let mut x_pid_controller = Pid::new(0., 0.5);
        x_pid_controller.p(self.forward_x_pid[0], 100.0);
        x_pid_controller.i(self.forward_x_pid[1], 100.0);
        x_pid_controller.d(self.forward_x_pid[2], 100.0);
        let mut y_pid_controller = Pid::new(0., 0.5);
        y_pid_controller.p(self.forward_y_pid[0], 100.0);
        y_pid_controller.i(self.forward_y_pid[1], 100.0);
        y_pid_controller.d(self.forward_y_pid[2], 100.0);
        let mut a_pid_controller = Pid::new(cur_angle, 0.5);
        a_pid_controller.p(0.05, 100.0);
        loop {
            let delta = timer.tick().await.expect("tick failed");
            let pose = *self.robot_pose.read().expect("read failed");
            let vel =
                (pose.translation.vector - last_pose.translation.vector) / delta.as_secs_f64();
            // println!("vel: {}", vel);
            last_pose = pose;
            let goal = pose.inverse_transform_point(&Point2::new(x, y));
            // println!("goal:{goal:?}");
            if goal.x.abs() <= self.xy_tolerance && vel.norm() <= 0.1 {
                self.stop().await;
                // println!("ok");
                break;
            }
            let x_ctrl = x_pid_controller.next_control_output(-goal.x);
            let y_ctrl = y_pid_controller.next_control_output(-goal.y);
            let a_ctrl = a_pid_controller.next_control_output(pose.rotation.angle());
            let _a_ctrl_output =
                a_ctrl.output * delta.as_secs_f64() / self.sample_duration.as_secs_f64();
            // println!("{:?}, {:?}", x_ctrl, y_ctrl);
            if let Err(_err) = self.cmd_vel_pub.publish(&geometry_msgs::msg::Twist {
                linear: geometry_msgs::msg::Vector3 {
                    x: x_ctrl.output * delta.as_secs_f64() / self.sample_duration.as_secs_f64(),
                    y: y_ctrl.output * delta.as_secs_f64() / self.sample_duration.as_secs_f64(),
                    ..Default::default()
                },
                angular: geometry_msgs::msg::Vector3 {
                    // z: if a_ctrl_output.abs() < 0.2 {
                    //     0.
                    // } else {
                    //     a_ctrl_output
                    // },
                    ..Default::default()
                },
            }) {
                // TODO
            }
        }
        // println!("next step");
    }

    pub async fn trans_to_position(&mut self, x: f64, y: f64) {
        let timer = &mut self.sample_timer;
        let mut x_pid_controller = Pid::new(0., 0.05);
        x_pid_controller.p(0.5, 100.0);
        let mut y_pid_controller = Pid::new(0., 0.05);
        y_pid_controller.p(0.5, 100.0);
        loop {
            let delta = timer.tick().await.expect("tick failed");
            let pose = *self.robot_pose.read().expect("read failed");
            let goal = pose.inverse_transform_point(&Point2::new(x, y));
            // println!("goal:{goal:?}");
            if nalgebra::distance(
                &Point2::new(goal.x, goal.y),
                &Point2::new(pose.translation.x, pose.translation.y),
            ) <= self.xy_tolerance
            {
                self.stop().await;
                // println!("ok");
                break;
            }
            let x_ctrl = x_pid_controller.next_control_output(-goal.x);
            let y_ctrl = y_pid_controller.next_control_output(-goal.y);
            // println!("{:?}, {:?}", x_ctrl, y_ctrl);
            if let Err(_err) = self.cmd_vel_pub.publish(&geometry_msgs::msg::Twist {
                linear: geometry_msgs::msg::Vector3 {
                    x: x_ctrl.output * delta.as_secs_f64() / self.sample_duration.as_secs_f64(),
                    y: y_ctrl.output * delta.as_secs_f64() / self.sample_duration.as_secs_f64(),
                    ..Default::default()
                },
                angular: geometry_msgs::msg::Vector3 {
                    ..Default::default()
                },
            }) {
                // TODO
            }
        }
        // println!("next step");
    }
}

#[derive(Clone, Debug)]
struct Params {
    pid: PidParams,
}

#[derive(Clone, Debug)]

struct PidParams {
    forward_x: [f64; 3],
    forward_y: [f64; 3],
    spin: [f64; 3],
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let ctx = r2r::Context::create()?;
    let mut node = r2r::Node::create(ctx, "navigation_server", "nanodesu_navigation")?;

    let robot_pose = Arc::new(RwLock::new(Isometry2::default()));

    let params = Arc::new(RwLock::new(Params {
        pid: PidParams {
            forward_x: node
                .get_parameter::<Vec<f64>>("pid.forward_x")
                .unwrap_or(vec![0.5, 0., 1.0])[..3]
                .try_into()
                .expect("pid.forward_x incorrect"),
            forward_y: node
                .get_parameter::<Vec<f64>>("pid.forward_x")
                .unwrap_or(vec![0.3, 0., 0.08])[..3]
                .try_into()
                .expect("pid.forward_x incorrect"),
            spin: node
                .get_parameter::<Vec<f64>>("pid.forward_x")
                .unwrap_or(vec![0.5, 0., 0.5])[..3]
                .try_into()
                .expect("pid.forward_x incorrect"),
        },
    }));

    tokio::spawn({
        let robot_pose = robot_pose.clone();
        let mut robot_pose_sub =
            node.subscribe::<r2r::geometry_msgs::msg::Pose>("/robot_pose", QosProfile::default())?;
        async move {
            while let Some(pose) = robot_pose_sub.next().await {
                let mut robot_pose = robot_pose.write().expect("lock failed");
                robot_pose.translation = Translation2::new(pose.position.x, pose.position.y);
                robot_pose.rotation = UnitComplex::from_angle({
                    let quat = Quaternion::new(
                        pose.orientation.w,
                        pose.orientation.x,
                        pose.orientation.y,
                        pose.orientation.z,
                    );
                    UnitQuaternion::from_quaternion(quat).euler_angles().2
                });
            }
        }
    });

    tokio::spawn({
        let cmd_vel_pub = node.create_publisher::<r2r::geometry_msgs::msg::Twist>(
            "/cmd_vel",
            QosProfile::default(),
        )?;
        let mut ext_stop_sub = node.subscribe::<r2r::std_msgs::msg::Empty>(
            "/nanodesu_navigation/stop",
            QosProfile::default(),
        )?;
        let params = params.clone().read().expect("read failed").clone();
        let mut nav = NavigationServer::new(
            &mut node,
            robot_pose,
            cmd_vel_pub,
            params.pid.forward_x,
            params.pid.forward_y,
            params.pid.spin,
        );
        let mut navigation_action_server = node
            .create_action_server::<nanodesu_msgs::action::Navigation::Action>(
                "/nanodesu_navigation",
            )?;
        enum GoalState {
            GoalReached,
            GoalCanceled(r2r::ActionServerCancelRequest),
            ExternalStop,
        }
        async move {
            println!("waiting for requests");
            while let Some(req) = navigation_action_server.next().await {
                match req.goal.type_ {
                    0..=2 => {
                        println!("goal recv");
                        let (mut goal, mut cancel) = req.accept().expect("accept action failed");
                        let pose = goal.goal.pose.clone();

                        let state = match goal.goal.type_ {
                            0 => {
                                tokio::select! {
                                    _ = nav.forward_to_position(pose.x, pose.y) => {
                                        GoalState::GoalReached
                                    },
                                    Some(req) = cancel.next() => {
                                        GoalState::GoalCanceled(req)
                                    }
                                    _ = ext_stop_sub.next() => {
                                        GoalState::ExternalStop
                                    }
                                }
                            }
                            1 => {
                                tokio::select! {
                                    _ = nav.turn_to_angle(pose.theta) => {
                                        GoalState::GoalReached
                                    },
                                    Some(req) = cancel.next() => {
                                        GoalState::GoalCanceled(req)
                                    }
                                    _ = ext_stop_sub.next() => {
                                        GoalState::ExternalStop
                                    }
                                }
                            }
                            2 => {
                                tokio::select! {
                                    _ = nav.trans_to_position(pose.x, pose.y) => {
                                        GoalState::GoalReached
                                    },
                                    Some(req) = cancel.next() => {
                                        GoalState::GoalCanceled(req)
                                    }
                                    _ = ext_stop_sub.next() => {
                                        GoalState::ExternalStop
                                    }
                                }
                            }
                            _ => unreachable!(),
                        };
                        match state {
                            GoalState::GoalReached => {
                                // println!("goal succeed");
                                goal.succeed(nanodesu_msgs::action::Navigation::Result {
                                    error_code: 0,
                                })
                                .expect("send succeed failed");
                            }
                            GoalState::GoalCanceled(req) => {
                                nav.stop().await;
                                req.accept();
                            }
                            GoalState::ExternalStop => {
                                nav.stop().await;
                                goal.abort(nanodesu_msgs::action::Navigation::Result {
                                    error_code: 1,
                                })
                                .expect("send abort failed");
                                break;
                            }
                        }
                    }
                    _ => req.reject().expect("reject failed"),
                }
            }
            println!("nav out");
        }
        // nav.turn_to_angle(1.57).await;
        // nav.forward_to_position(3.25, 0.).await;
        // nav.turn_to_angle(1.57).await;
        // nav.forward_to_position(3.25, 1.1).await;
        // nav.turn_to_angle(PI).await;
        // nav.forward_to_position(1.69, 1.1).await;
        // nav.turn_to_angle(1.57).await;
        // nav.forward_to_position(1.69, 3.45).await;
        // nav.turn_to_angle(PI).await;
        // nav.forward_to_position(0.5, 3.45).await;
        // nav.turn_to_angle(-1.57).await;
        // nav.forward_to_position(0.5, 0.).await;
        // nav.turn_to_angle(0.).await;
        // nav.forward_to_position(0., 0.).await;
        // println!("completed");
    });

    let node_spin = tokio::task::spawn_blocking(move || loop {
        node.spin_once(Duration::from_millis(100));
    });

    node_spin.await?;

    Ok(())
}
