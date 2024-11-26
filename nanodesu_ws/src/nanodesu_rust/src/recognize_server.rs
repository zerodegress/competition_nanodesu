use std::time::Duration;

use futures::StreamExt;
use r2r::{nanodesu_msgs, QosProfile};
use serde::Deserialize;
use url::Url;

#[derive(Deserialize)]
struct RecognizeCrowdsRes {
    pub status: String,
    pub msg: Option<String>,
    pub data: Option<RecognizeCrowdsResData>,
}

#[derive(Deserialize, Default)]
struct RecognizeCrowdsResData {
    pub total_count: i32,
    pub foreigner_count: i32,
}

#[derive(Deserialize)]
struct RecognizeFireRes {
    pub status: String,
    pub msg: Option<String>,
    pub data: Option<RecognizeFireResData>,
}

#[derive(Deserialize, Default)]
struct RecognizeFireResData {
    pub building_name: String,
    pub fire_count: i32,
}

#[derive(Deserialize)]
struct RecognizePlateRes {
    pub status: String,
    pub msg: Option<String>,
    pub data: Option<RecognizePlateResData>,
}

#[derive(Deserialize, Default)]
struct RecognizePlateResData {
    #[serde(rename = "box")]
    pub box_: Vec<(f32, f32)>,
    pub text: String,
    pub confidence: f32,
}

#[derive(Deserialize)]
struct RecognizeBicycleRes {
    pub status: String,
    pub msg: Option<String>,
    pub data: Option<RecognizeBicycleResData>,
}

#[derive(Deserialize, Default)]
struct RecognizeBicycleResData {
    pub count: i32,
    pub stand_up_count: i32,
    pub fall_over_count: i32,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let ctx = r2r::Context::create()?;
    let mut node = r2r::Node::create(ctx, "recognize_server", "nanodesu_recognize")?;

    let base_url = Url::parse("http://localhost:2333").unwrap();

    tokio::spawn({
        let req_client = reqwest::Client::new();

        let plate_url = base_url
            .join("bit/recognize/plate")
            .expect("plate url error!");
        let fire_url = base_url
            .join("bit/recognize/fire")
            .expect("fire url error!");
        let crowds_url = base_url
            .join("bit/recognize/crowds")
            .expect("crowds url error!");
        let bicycle_url = base_url
            .join("bit/recognize/bicycle")
            .expect("bicycle url error!");
        let traffic_light_url = base_url
            .join("bit/recognize/traffic")
            .expect("traffic_light url error!");

        let mut recognize_plate_srv = node
            .create_service::<nanodesu_msgs::srv::RecognizePlate::Service>(
                "/nanodesu_recognize/plate",
                QosProfile::default(),
            )?;

        let mut recognize_fire_srv = node
            .create_service::<nanodesu_msgs::srv::RecognizeFire::Service>(
                "/nanodesu_recognize/fire",
                QosProfile::default(),
            )?;

        let mut recognize_crowds_srv = node
            .create_service::<nanodesu_msgs::srv::RecognizeCrowds::Service>(
                "/nanodesu_recognize/crowds",
                QosProfile::default(),
            )?;

        let mut _recognize_traffic_light_srv = node
            .create_service::<nanodesu_msgs::srv::RecognizeTrafficLight::Service>(
            "/nanodesu_recognize/traffic_light",
            QosProfile::default(),
        )?;

        let mut recognize_bicycle_srv = node
            .create_service::<nanodesu_msgs::srv::RecognizeBicycle::Service>(
                "/nanodesu_recognize/bicycle",
                QosProfile::default(),
            )?;

        enum RecognizeReq {
            Plate(r2r::ServiceRequest<nanodesu_msgs::srv::RecognizePlate::Service>),
            Fire(r2r::ServiceRequest<nanodesu_msgs::srv::RecognizeFire::Service>),
            Crowds(r2r::ServiceRequest<nanodesu_msgs::srv::RecognizeCrowds::Service>),
            TrafficLight(r2r::ServiceRequest<nanodesu_msgs::srv::RecognizeTrafficLight::Service>),
            Bicycle(r2r::ServiceRequest<nanodesu_msgs::srv::RecognizeBicycle::Service>),
            Closed,
        }

        async move {
            println!("waiting...");
            println!("service up");
            loop {
                let req = tokio::select! {
                    Some(req) = recognize_plate_srv.next() => {
                        RecognizeReq::Plate(req)
                    }
                    Some(req) = recognize_fire_srv.next() => {
                        RecognizeReq::Fire(req)
                    }
                    Some(req) = recognize_crowds_srv.next() => {
                        RecognizeReq::Crowds(req)
                    }
                    Some(req) = recognize_bicycle_srv.next() => {
                        RecognizeReq::Bicycle(req)
                    }
                    else => {
                        RecognizeReq::Closed
                    }
                };
                match req {
                    RecognizeReq::Plate(req) => {
                        match req_client.get(plate_url.clone()).send().await {
                            Err(_err) => {
                                // TODO
                            }
                            Ok(res) => {
                                let res: RecognizePlateRes = serde_json::from_str(
                                    res.text().await.expect("text decode failed").as_str(),
                                )
                                .expect("json decode failed");
                                let res_data = res.data.unwrap_or_default();
                                if let Err(_err) =
                                    req.respond(nanodesu_msgs::srv::RecognizePlate::Response {
                                        status: res.status,
                                        text: res_data.text,
                                        confidence: res_data.confidence,
                                    })
                                {
                                    // TODO
                                }
                            }
                        }
                    }
                    RecognizeReq::Fire(req) => {
                        match req_client.get(fire_url.clone()).send().await {
                            Err(_err) => {
                                // TODO
                            }
                            Ok(res) => {
                                let res: RecognizeFireRes = serde_json::from_str(
                                    res.text().await.expect("text decode failed").as_str(),
                                )
                                .expect("json decode failed");
                                let res_data = res.data.unwrap_or_default();
                                if let Err(_err) =
                                    req.respond(nanodesu_msgs::srv::RecognizeFire::Response {
                                        status: res.status,
                                        building_name: res_data.building_name,
                                        fire_count: res_data.fire_count,
                                    })
                                {
                                    // TODO
                                }
                            }
                        }
                    }
                    RecognizeReq::Crowds(req) => {
                        match req_client.get(crowds_url.clone()).send().await {
                            Err(_err) => {
                                // TODO
                            }
                            Ok(res) => {
                                let res: RecognizeCrowdsRes = serde_json::from_str(
                                    res.text().await.expect("text decode failed").as_str(),
                                )
                                .expect("json decode failed");
                                let res_data = res.data.unwrap_or_default();
                                if let Err(_err) =
                                    req.respond(nanodesu_msgs::srv::RecognizeCrowds::Response {
                                        status: res.status,
                                        total: res_data.total_count,
                                        foreigner: res_data.foreigner_count,
                                    })
                                {
                                    // TODO
                                }
                            }
                        }
                    }
                    RecognizeReq::TrafficLight(req) => {
                        todo!()
                    }
                    RecognizeReq::Bicycle(req) => {
                        match req_client.get(bicycle_url.clone()).send().await {
                            Err(_err) => {
                                // TODO
                            }
                            Ok(res) => {
                                let res: RecognizeBicycleRes = serde_json::from_str(
                                    res.text().await.expect("text decode failed").as_str(),
                                )
                                .expect("json decode failed");
                                let res_data = res.data.unwrap_or_default();
                                if let Err(_err) =
                                    req.respond(nanodesu_msgs::srv::RecognizeBicycle::Response {
                                        status: res.status,
                                        total: res_data.count,
                                        stand_up: res_data.stand_up_count,
                                        fall_over: res_data.fall_over_count,
                                    })
                                {
                                    // TODO
                                }
                            }
                        }
                    }
                    RecognizeReq::Closed => {
                        break;
                    }
                }
            }
        }
    });

    let node_spin = tokio::task::spawn_blocking(move || loop {
        node.spin_once(Duration::from_millis(100));
    });

    node_spin.await?;

    Ok(())
}
