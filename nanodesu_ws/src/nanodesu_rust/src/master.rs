use std::{
    f64::consts::PI,
    future::Future,
    sync::{Arc, Mutex},
    time::Duration,
};

use futures::FutureExt;
use nalgebra::Vector2;
use r2r::{geometry_msgs, nanodesu_msgs, QosProfile};

#[derive(Default, Clone)]
struct Params {
    home: Vector2<f64>,
    crowds_x: [f64; 2],
    building_y: [f64; 3],
    plate_y: [f64; 3],
    bicycle_y: [f64; 2],
    grid_x: [f64; 3],
    grid_y: [f64; 3],
    light1_x: f64,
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

    pub async fn forward_with_handle(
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

    pub async fn forward(
        &self,
        x: f64,
        y: f64,
    ) -> anyhow::Result<(r2r::GoalStatus, nanodesu_msgs::action::Navigation::Result)> {
        self.forward_with_handle(x, y).await?.1.await
    }

    pub async fn spin_with_handle(
        &self,
        theta: f64,
    ) -> anyhow::Result<(
        r2r::ActionClientGoal<nanodesu_msgs::action::Navigation::Action>,
        impl Future<
            Output = anyhow::Result<(r2r::GoalStatus, nanodesu_msgs::action::Navigation::Result)>,
        >,
    )> {
        let (handle, result, _) = loop {
            tokio::select! {
                x = self.client
                .send_goal_request(nanodesu_msgs::action::Navigation::Goal {
                    pose: geometry_msgs::msg::Pose2D {
                        theta,
                        ..Default::default()
                    },
                    type_: 1,
                })? => { break x },
                _ = tokio::time::sleep(Duration::from_millis(1000)) => {}
            };
        }?;
        let result = result.then(|x| async move { x.map_err(anyhow::Error::from) });
        Ok((handle, result))
    }

    pub async fn spin(
        &self,
        theta: f64,
    ) -> anyhow::Result<(r2r::GoalStatus, nanodesu_msgs::action::Navigation::Result)> {
        self.spin_with_handle(theta).await?.1.await
    }
}

struct PlaySoundClient {
    client: r2r::Client<nanodesu_msgs::srv::PlayTTS::Service>,
}

impl PlaySoundClient {
    pub fn new(node: &mut r2r::Node) -> anyhow::Result<Self> {
        Ok(Self {
            client: node.create_client("/nanodesu_playsound/play_tts", QosProfile::default())?,
        })
    }

    pub async fn play_tts(&self, text: &str) -> anyhow::Result<()> {
        println!("{}", text);
        self.client
            .request(&nanodesu_msgs::srv::PlayTTS::Request {
                text: text.to_string(),
            })?
            .await?;
        Ok(())
    }
}

struct RecognizeClient {
    recognize_bicycle: r2r::Client<nanodesu_msgs::srv::RecognizeBicycle::Service>,
    recognize_crowds: r2r::Client<nanodesu_msgs::srv::RecognizeCrowds::Service>,
    recognize_fire: r2r::Client<nanodesu_msgs::srv::RecognizeFire::Service>,
    recognize_plate: r2r::Client<nanodesu_msgs::srv::RecognizePlate::Service>,
    recognize_traffic_light: r2r::Client<nanodesu_msgs::srv::RecognizeTrafficLight::Service>,
    recognize_recyclebin: r2r::Client<nanodesu_msgs::srv::RecognizeRecyclebin::Service>,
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
            recognize_recyclebin: node
                .create_client("/nanodesu_recognize/recyclebin", QosProfile::default())?,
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

    pub async fn recognize_recyclebin(
        &self,
    ) -> anyhow::Result<nanodesu_msgs::srv::RecognizeRecyclebin::Response> {
        Ok(self
            .recognize_recyclebin
            .request(&nanodesu_msgs::srv::RecognizeRecyclebin::Request {})?
            .await?)
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let ctx = r2r::Context::create()?;
    let mut node = r2r::Node::create(ctx, "nanodesu_master", "")?;

    let params = Arc::new(Mutex::new({
        Params {
            home: Vector2::new(
                node.get_parameter::<f64>("home.x").unwrap_or(0.),
                node.get_parameter::<f64>("home.y").unwrap_or(0.),
            ),
            crowds_x: node
                .get_parameter::<Vec<f64>>("crowds_x")
                .unwrap_or(vec![2.4, 1.69])[..2]
                .try_into()
                .expect("failed"),
            building_y: node
                .get_parameter::<Vec<f64>>("building_y")
                .unwrap_or(vec![1.86, 2., 2.86])[..3]
                .try_into()
                .expect("failed"),
            plate_y: node
                .get_parameter::<Vec<f64>>("plate_y")
                .unwrap_or(vec![3.45, 2.7, 2.])[..3]
                .try_into()
                .expect("failed"),
            bicycle_y: node
                .get_parameter::<Vec<f64>>("bicycle_y")
                .unwrap_or(vec![1.45, 0.78])[..2]
                .try_into()
                .expect("failed"),
            grid_x: node
                .get_parameter::<Vec<f64>>("grid.x")
                .unwrap_or(vec![0.5, 1.69, 3.15])[..3]
                .try_into()
                .expect("failed"),
            grid_y: node
                .get_parameter::<Vec<f64>>("grid.y")
                .unwrap_or(vec![0.0, 1.15, 3.45])[..3]
                .try_into()
                .expect("failed"),
            light1_x: node.get_parameter::<f64>("light1_x").unwrap_or(0.78),
        }
    }));

    let nav_client = NavClient::new(&mut node)?;
    let recognize_client = RecognizeClient::new(&mut node)?;
    let playsound_client = PlaySoundClient::new(&mut node)?;

    tokio::spawn(async move {
        let params = params.lock().expect("lock failed").clone();
        nav_client.spin(0.).await.expect("failed");
        nav_client
            .forward(params.light1_x, params.grid_y[0])
            .await
            .expect("failed");
        // light 1
        // 红绿灯还没好
        loop {
            let light = recognize_client
                .recognize_traffic_light()
                .await
                .expect("failed")
                .light;
            let mut rev = 0.2;
            match light {
                0 => {
                    break;
                }
                255 => {
                    if rev > 0.6 {
                        break;
                    }
                    nav_client
                        .forward(params.light1_x - rev, params.grid_y[0])
                        .await
                        .expect("failed");
                    rev += 0.2;
                }
                _ => {}
            }
        }
        nav_client.spin(0.).await.expect("failed");
        nav_client
            .forward(params.grid_x[2], params.grid_y[0])
            .await
            .expect("failed");
        nav_client.spin(PI / 2.).await.expect("failed");
        nav_client
            .forward(params.grid_x[2], params.grid_y[1])
            .await
            .expect("failed");
        {
            tokio::time::sleep(Duration::from_millis(1000)).await;
            playsound_client
                .play_tts("前方是禁止直行指示牌")
                .await
                .expect("play failed");
        }
        nav_client.spin(PI).await.expect("failed");
        nav_client
            .forward(params.crowds_x[0], params.grid_y[1])
            .await
            .expect("failed");
        // 街区 A、B
        nav_client.spin(PI / 2.).await.expect("failed");
        // 街区A
        let (crowds_total_a, crowds_foreigner_a) = {
            let res = recognize_client
                .recognize_crowds()
                .await
                .expect("recognize failed");
            (res.total, res.foreigner)
        };
        nav_client.spin(-PI / 2.).await.expect("failed");
        // 街区B1
        let (crowds_total_b, crowds_foreigner_b) = {
            let res = recognize_client
                .recognize_crowds()
                .await
                .expect("recognize failed");
            (res.total, res.foreigner)
        };
        nav_client.spin(PI).await.expect("failed");
        nav_client
            .forward(params.crowds_x[0], params.grid_y[1])
            .await
            .expect("failed");
        // A、B1检测完成
        nav_client
            .forward(params.crowds_x[1], params.grid_y[1])
            .await
            .expect("failed");
        // 街区 B2
        nav_client.spin(-PI / 2.).await.expect("failed");
        {
            let res = recognize_client
                .recognize_crowds()
                .await
                .expect("recognize failed");
            let crowds_total_b = crowds_total_b + res.total;
            let crowds_foreigner_b = crowds_foreigner_b + res.foreigner;
            let total = crowds_total_a + crowds_total_b;
            playsound_client
                .play_tts(format!("社区内共有{total}人，其中A街人数{crowds_total_a}人，B街人数{crowds_total_b}人，发现{crowds_foreigner_a}名非社区人员在A街，{crowds_foreigner_b}名非社区人员在B街，图片已保存").as_str())
                .await
                .expect("play failed");
        }
        // 街区 B2 检测完成
        nav_client.spin(PI / 2.).await.expect("failed");
        nav_client
            .forward(params.grid_x[1], params.building_y[0])
            .await
            .expect("failed");

        // 楼1
        nav_client.spin(PI).await.expect("failed");
        {
            let res = recognize_client
                .recognize_fire()
                .await
                .expect("recognize failed");
            playsound_client
                .play_tts(format!("{}发现火灾{}个", res.building_name, res.fire_count).as_str())
                .await
                .expect("play failed");
        }
        nav_client.spin(PI / 2.).await.expect("failed");
        // 楼1检测完成
        // light 2
        // 红绿灯还没好
        loop {
            let light = recognize_client
                .recognize_traffic_light()
                .await
                .expect("failed")
                .light;
            let mut rev = 0.2;
            match light {
                0 => {
                    break;
                }
                255 => {
                    if rev > 0.6 {
                        break;
                    }
                    nav_client
                        .forward(params.grid_x[1], params.building_y[0] - rev)
                        .await
                        .expect("failed");
                    rev += 0.2;
                }
                _ => {}
            }
        }
        nav_client
            .forward(params.grid_x[1], params.building_y[2])
            .await
            .expect("failed");
        // 垃圾桶，楼3
        nav_client.spin(PI).await.expect("failed");
        {
            let res = recognize_client
                .recognize_fire()
                .await
                .expect("recognize failed");
            playsound_client
                .play_tts(format!("{}发现火灾{}个", res.building_name, res.fire_count).as_str())
                .await
                .expect("play failed");
        }
        nav_client.spin(0.).await.expect("failed");
        {
            let res = recognize_client
                .recognize_recyclebin()
                .await
                .expect("recognize failed");
            fn bool_to_text(b: bool) -> &'static str {
                if b {
                    "打开"
                } else {
                    "闭合"
                }
            }
            let text_to_tts = format!(
                "{}垃圾桶状态为{}，{}垃圾桶状态为{}，{}垃圾桶状态为{}，{}垃圾桶状态为{}",
                "可回收",
                bool_to_text(res.blue),
                "其他",
                bool_to_text(res.gray),
                "有害",
                bool_to_text(res.red),
                "厨余",
                bool_to_text(res.green)
            );
            playsound_client
                .play_tts(text_to_tts.as_str())
                .await
                .expect("play failed");
            // 可回收/其他/有害/厨余
            // impl PlaySoundClient {
            //     async fn play_recyclebin(&self, recyclebin: &str, state: bool) {
            //         self.play_tts(format!("{}垃圾桶状态为{}", recyclebin, state).as_str())
            //             .await
            //             .expect("play failed");
            //     }
            // }
            // playsound_client.play_recyclebin("可回收", res.blue).await;
            // playsound_client.play_recyclebin("其他", res.gray).await;
            // playsound_client.play_recyclebin("有害", res.red).await;
            // playsound_client.play_recyclebin("厨余", res.green).await;
        }
        nav_client.spin(PI / 2.).await.expect("failed");
        // TODO
        // 垃圾桶，楼3检测完成
        nav_client
            .forward(params.grid_x[1], params.grid_y[2])
            .await
            .expect("failed");
        nav_client.spin(PI).await.expect("failed");
        nav_client
            .forward(params.grid_x[0], params.grid_y[2])
            .await
            .expect("failed");
        nav_client.spin(PI).await.expect("failed");
        // 车牌1
        {
            let res = recognize_client
                .recognize_plate()
                .await
                .expect("recognize failed");
            playsound_client
                .play_tts(format!("1号停车场车牌：{}", res.text).as_str())
                .await
                .expect("play failed");
        }
        // 车牌1检测完成
        nav_client.spin(-PI / 2.).await.expect("failed");
        nav_client
            .forward(params.grid_x[0], params.plate_y[1])
            .await
            .expect("failed");
        nav_client.spin(PI).await.expect("failed");
        // 车牌2
        {
            let res = recognize_client
                .recognize_plate()
                .await
                .expect("recognize failed");
            playsound_client
                .play_tts(format!("2号停车场车牌：{}", res.text).as_str())
                .await
                .expect("play failed");
        }
        // 车牌2检测完成
        nav_client.spin(-PI / 2.).await.expect("failed");
        nav_client
            .forward(params.grid_x[0], params.plate_y[2])
            .await
            .expect("failed");
        // 车牌3，楼2
        nav_client.spin(PI).await.expect("failed");
        {
            let res = recognize_client
                .recognize_plate()
                .await
                .expect("recognize failed");
            playsound_client
                .play_tts(format!("3号停车场车牌：{}", res.text).as_str())
                .await
                .expect("play failed");
        }
        nav_client.spin(0.).await.expect("failed");
        {
            let res = recognize_client
                .recognize_fire()
                .await
                .expect("recognize failed");
            playsound_client
                .play_tts(format!("{}发现火灾{}个", res.building_name, res.fire_count).as_str())
                .await
                .expect("play failed");
        }
        nav_client.spin(-PI / 2.).await.expect("failed");
        // 车牌3，楼2检测完成
        nav_client
            .forward(params.grid_x[0], params.bicycle_y[0])
            .await
            .expect("failed");
        nav_client.spin(PI).await.expect("failed");
        // 电动车1
        let (bicycle_stand_up, bicycle_fall_over) = {
            let res = recognize_client
                .recognize_bicycle()
                .await
                .expect("recognize failed");
            (res.stand_up, res.fall_over)
        };
        // 电动车1检测完成
        nav_client.spin(-PI / 2.).await.expect("failed");
        nav_client
            .forward(params.grid_x[0], params.bicycle_y[1])
            .await
            .expect("failed");
        nav_client.spin(PI).await.expect("failed");
        // 电动车2
        {
            let res = recognize_client
                .recognize_bicycle()
                .await
                .expect("recognize failed");
            let stand_up = res.stand_up + bicycle_stand_up;
            playsound_client
                .play_tts(format!("电动车正常{}辆，倒伏{}辆", stand_up, 10 - stand_up).as_str())
                .await
                .expect("play failed");
        }
        // 电动车2检测完成
        nav_client.spin(-PI / 2.).await.expect("failed");
        nav_client
            .forward(params.grid_x[0], params.grid_y[0])
            .await
            .expect("failed");
        nav_client.spin(0.).await.expect("failed");
        nav_client
            .forward(params.home.x, params.home.y)
            .await
            .expect("failed");
        nav_client.spin(0.).await.expect("failed");
        println!("completed")
    });

    let node_spin = tokio::task::spawn_blocking(move || loop {
        node.spin_once(Duration::from_millis(100));
    });

    node_spin.await?;

    Ok(())
}
