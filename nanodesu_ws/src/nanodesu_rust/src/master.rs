use std::{
    f64::consts::PI,
    future::Future,
    sync::{Arc, Mutex},
    time::Duration,
};

use futures::FutureExt;
use nalgebra::{Isometry2, Vector2};
use r2r::{geometry_msgs, nanodesu_msgs, QosProfile};
use regex::Regex;

#[derive(Default)]
struct Params {
    home_pose: Isometry2<f64>,
    script: Vec<String>,
}

struct NavClient {
    client: r2r::ActionClient<nanodesu_msgs::action::Navigation::Action>,
}

impl NavClient {
    pub fn new(node: &mut r2r::Node) -> anyhow::Result<Self> {
        let nav_client = node.create_action_client::<nanodesu_msgs::action::Navigation::Action>(
            "/nanodesu_navigation",
        )?;
        Ok(Self { client: nav_client })
    }

    pub async fn forward(
        &self,
        x: f64,
        y: f64,
    ) -> anyhow::Result<(
        r2r::ActionClientGoal<nanodesu_msgs::action::Navigation::Action>,
        impl Future<
            Output = anyhow::Result<(r2r::GoalStatus, nanodesu_msgs::action::Navigation::Result)>,
        >,
    )> {
        let (handle, result, _) = self
            .client
            .send_goal_request(nanodesu_msgs::action::Navigation::Goal {
                pose: geometry_msgs::msg::Pose2D {
                    x,
                    y,
                    ..Default::default()
                },
                type_: 0,
            })?
            .await?;
        let result = result.then(|x| async move { x.map_err(anyhow::Error::from) });
        Ok((handle, result))
    }

    pub async fn spin(
        &self,
        theta: f64,
    ) -> anyhow::Result<(
        r2r::ActionClientGoal<nanodesu_msgs::action::Navigation::Action>,
        impl Future<
            Output = anyhow::Result<(r2r::GoalStatus, nanodesu_msgs::action::Navigation::Result)>,
        >,
    )> {
        let (handle, result, _) = self
            .client
            .send_goal_request(nanodesu_msgs::action::Navigation::Goal {
                pose: geometry_msgs::msg::Pose2D {
                    theta,
                    ..Default::default()
                },
                type_: 1,
            })?
            .await?;
        let result = result.then(|x| async move { x.map_err(anyhow::Error::from) });
        Ok((handle, result))
    }
}

struct RecognizeClient {
    recognize_bicycle: r2r::Client<nanodesu_msgs::srv::RecognizeBicycle::Service>,
    recognize_crowds: r2r::Client<nanodesu_msgs::srv::RecognizeCrowds::Service>,
    recognize_fire: r2r::Client<nanodesu_msgs::srv::RecognizeFire::Service>,
    recognize_plate: r2r::Client<nanodesu_msgs::srv::RecognizePlate::Service>,
    recognize_traffic_light: r2r::Client<nanodesu_msgs::srv::RecognizeTrafficLight::Service>,
}

impl RecognizeClient {
    pub fn new(node: &mut r2r::Node) -> anyhow::Result<Self> {
        Ok(Self {
            recognize_bicycle: node
                .create_client("/nanodesu_recognize/bicycle", QosProfile::default())?,
            recognize_crowds: node
                .create_client("/nanodesu_recognize/crowds", QosProfile::default())?,
            recognize_fire: node
                .create_client("/nanodesu_recognize/fire", QosProfile::default())?,
            recognize_plate: node
                .create_client("/nanodesu_recognize/plate", QosProfile::default())?,
            recognize_traffic_light: node
                .create_client("/nanodesu_recognize/traffic_light", QosProfile::default())?,
        })
    }

    pub async fn recognize_bicycle(
        &self,
    ) -> anyhow::Result<nanodesu_msgs::srv::RecognizeBicycle::Response> {
        Ok(self
            .recognize_bicycle
            .request(&nanodesu_msgs::srv::RecognizeBicycle::Request {})?
            .await?)
    }

    pub async fn recognize_crowds(
        &self,
    ) -> anyhow::Result<nanodesu_msgs::srv::RecognizeCrowds::Response> {
        Ok(self
            .recognize_crowds
            .request(&nanodesu_msgs::srv::RecognizeCrowds::Request {})?
            .await?)
    }

    pub async fn recognize_fire(
        &self,
    ) -> anyhow::Result<nanodesu_msgs::srv::RecognizeFire::Response> {
        Ok(self
            .recognize_fire
            .request(&nanodesu_msgs::srv::RecognizeFire::Request {})?
            .await?)
    }

    pub async fn recognize_plate(
        &self,
    ) -> anyhow::Result<nanodesu_msgs::srv::RecognizePlate::Response> {
        Ok(self
            .recognize_plate
            .request(&nanodesu_msgs::srv::RecognizePlate::Request {})?
            .await?)
    }

    pub async fn recognize_traffic_light(
        &self,
    ) -> anyhow::Result<nanodesu_msgs::srv::RecognizeTrafficLight::Response> {
        Ok(self
            .recognize_traffic_light
            .request(&nanodesu_msgs::srv::RecognizeTrafficLight::Request {})?
            .await?)
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let ctx = r2r::Context::create()?;
    let mut node = r2r::Node::create(ctx, "nanodesu_master", "")?;

    let params = Arc::new(Mutex::new({
        let mut params = Params::default();
        // let home_pose_x = node
        //     .get_parameter::<f64>("home_pose.x")
        //     .expect("get parameter failed");
        // let home_pose_y = node
        //     .get_parameter::<f64>("home_pose.y")
        //     .expect("get parameter failed");
        // let home_pose_a = node
        //     .get_parameter::<f64>("home_pose.a")
        //     .expect("get parameter failed");
        // params.home_pose = Isometry2::new(Vector2::new(home_pose_x, home_pose_y), home_pose_a);
        // let script = node
        //     .get_parameter::<Vec<String>>("script")
        //     .expect("get parameter failed");
        // params.script = script;
        params
    }));

    let nav_client = NavClient::new(&mut node)?;
    let recognize_client = RecognizeClient::new(&mut node)?;

    tokio::spawn(async move {
        nav_client
            .spin(0.)
            .await
            .expect("failed")
            .1
            .await
            .expect("failed");
        nav_client
            .forward(0.78, 0.)
            .await
            .expect("failed")
            .1
            .await
            .expect("failed");
        // light 1
        nav_client
            .forward(3.25, 0.)
            .await
            .expect("failed")
            .1
            .await
            .expect("failed");
        nav_client
            .spin(1.57)
            .await
            .expect("failed")
            .1
            .await
            .expect("failed");
        nav_client
            .forward(3.25, 1.1)
            .await
            .expect("failed")
            .1
            .await
            .expect("failed");
        nav_client
            .spin(PI)
            .await
            .expect("failed")
            .1
            .await
            .expect("failed");
        nav_client
            .forward(1.69, 1.1)
            .await
            .expect("failed")
            .1
            .await
            .expect("failed");
        nav_client
            .spin(1.57)
            .await
            .expect("failed")
            .1
            .await
            .expect("failed");
        nav_client
            .forward(1.69, 1.86)
            .await
            .expect("failed")
            .1
            .await
            .expect("failed");
        // light 2
        nav_client
            .forward(1.69, 3.45)
            .await
            .expect("failed")
            .1
            .await
            .expect("failed");
        nav_client
            .spin(PI)
            .await
            .expect("failed")
            .1
            .await
            .expect("failed");
        nav_client
            .forward(0.5, 3.45)
            .await
            .expect("failed")
            .1
            .await
            .expect("failed");
        nav_client
            .spin(-1.57)
            .await
            .expect("failed")
            .1
            .await
            .expect("failed");
        nav_client
            .forward(0.5, 0.)
            .await
            .expect("failed")
            .1
            .await
            .expect("failed");
        nav_client
            .spin(0.)
            .await
            .expect("failed")
            .1
            .await
            .expect("failed");
        nav_client
            .forward(0., 0.)
            .await
            .expect("failed")
            .1
            .await
            .expect("failed");
        println!("completed")
    });

    let node_spin = tokio::task::spawn_blocking(move || loop {
        node.spin_once(Duration::from_millis(100));
    });

    node_spin.await?;

    Ok(())
}
