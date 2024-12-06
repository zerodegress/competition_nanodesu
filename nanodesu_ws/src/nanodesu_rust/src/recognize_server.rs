use std::time::Duration;

use futures::StreamExt;
use r2r::{nanodesu_msgs, QosProfile};
use serde::Deserialize;
use url::Url;

#[derive(Deserialize)]
struct RecognizeCrowdsRes {
    pub status: String,
    #[allow(dead_code)]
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
    #[allow(dead_code)]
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
    #[allow(dead_code)]
    pub msg: Option<String>,
    pub data: Option<RecognizePlateResData>,
}

#[derive(Deserialize, Default)]
struct RecognizePlateResData {
    #[serde(rename = "box")]
    #[allow(dead_code)]
    pub box_: Vec<(f32, f32)>,
    pub text: String,
    pub confidence: f32,
}

#[derive(Deserialize)]
struct RecognizeBicycleRes {
    pub status: String,
    #[allow(dead_code)]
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

    let base_url = node
        .get_parameter::<String>("base_url")
        .unwrap_or("http://localhost:2333".to_string());

    let base_url = Url::parse(&base_url).unwrap();

    tokio::spawn({
        let logger = node.logger().to_owned();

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
        let _traffic_light_url = base_url
            .join("bit/recognize/traffic")
            .expect("traffic_light url error!");
        let _traffic_light_url = base_url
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

        let mut recognize_traffic_light_srv = node
            .create_service::<nanodesu_msgs::srv::RecognizeTrafficLight::Service>(
            "/nanodesu_recognize/traffic_light",
            QosProfile::default(),
        )?;

        let mut recognize_bicycle_srv = node
            .create_service::<nanodesu_msgs::srv::RecognizeBicycle::Service>(
                "/nanodesu_recognize/bicycle",
                QosProfile::default(),
            )?;

        let mut recognize_recyclebin_srv = node
            .create_service::<nanodesu_msgs::srv::RecognizeRecyclebin::Service>(
                "/nanodesu_recognize/recyclebin",
                QosProfile::default(),
            )?;

        enum RecognizeReq {
            Plate(r2r::ServiceRequest<nanodesu_msgs::srv::RecognizePlate::Service>),
            Fire(r2r::ServiceRequest<nanodesu_msgs::srv::RecognizeFire::Service>),
            Crowds(r2r::ServiceRequest<nanodesu_msgs::srv::RecognizeCrowds::Service>),
            TrafficLight(r2r::ServiceRequest<nanodesu_msgs::srv::RecognizeTrafficLight::Service>),
            Bicycle(r2r::ServiceRequest<nanodesu_msgs::srv::RecognizeBicycle::Service>),
            Recyclebin(r2r::ServiceRequest<nanodesu_msgs::srv::RecognizeRecyclebin::Service>),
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
                    Some(req) = recognize_traffic_light_srv.next() => {
                        RecognizeReq::TrafficLight(req)
                    }
                    Some(req) = recognize_recyclebin_srv.next() => {
                        RecognizeReq::Recyclebin(req)
                    }
                    else => {
                        println!("closed");
                        RecognizeReq::Closed
                    }
                };
                // println!("req recv");
                match req {
                    RecognizeReq::Plate(req) => {
                        match req_client.get(plate_url.clone()).send().await {
                            Err(err) => {
                                r2r::log_error!(&logger, "recognizing failed: {}", err);
                                if let Err(_err) =
                                    req.respond(nanodesu_msgs::srv::RecognizePlate::Response {
                                        status: "Failed".to_string(),
                                        ..Default::default()
                                    })
                                {
                                    // TODO
                                }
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
                            Err(err) => {
                                r2r::log_error!(&logger, "recognizing failed: {}", err);
                                if let Err(_err) =
                                    req.respond(nanodesu_msgs::srv::RecognizeFire::Response {
                                        status: "Failed".to_string(),
                                        ..Default::default()
                                    })
                                {
                                    // TODO
                                }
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
                        // println!("recognizing crowds");
                        match req_client.get(crowds_url.clone()).send().await {
                            Err(err) => {
                                r2r::log_error!(&logger, "recognizing failed: {}", err);
                                if let Err(_err) =
                                    req.respond(nanodesu_msgs::srv::RecognizeCrowds::Response {
                                        status: "Failed".to_string(),
                                        ..Default::default()
                                    })
                                {
                                    // TODO
                                }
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
                        match req_client
                            .get(
                                base_url
                                    .join("/yolo/predict/traffic_light")
                                    .expect("traffic_light_url failed"),
                            )
                            .send()
                            .await
                        {
                            Err(_err) => {
                                // TODO
                            }
                            Ok(res) => {
                                if let Ok(value) = serde_json::from_str::<serde_json::Value>(
                                    res.text().await.expect("text decode failed").as_str(),
                                ) {
                                    let is_green = value["data"]
                                        .as_array()
                                        .unwrap()
                                        .iter()
                                        .map(|x| x.as_object().unwrap()["name"].as_str().unwrap())
                                        .any(|x| x == "green-light");
                                    req.respond(
                                        nanodesu_msgs::srv::RecognizeTrafficLight::Response {
                                            status: "Success".to_string(),
                                            light: if is_green { 0 } else { 2 },
                                        },
                                    )
                                    .expect("failed");
                                } else {
                                    req.respond(
                                        nanodesu_msgs::srv::RecognizeTrafficLight::Response {
                                            status: "Error".to_string(),
                                            light: 255,
                                        },
                                    )
                                    .expect("failed");
                                }
                            }
                        }
                    }
                    RecognizeReq::Bicycle(req) => {
                        match req_client.get(bicycle_url.clone()).send().await {
                            Err(err) => {
                                r2r::log_error!(&logger, "recognizing failed: {}", err);
                                if let Err(_err) =
                                    req.respond(nanodesu_msgs::srv::RecognizeBicycle::Response {
                                        status: "Failed".to_string(),
                                        ..Default::default()
                                    })
                                {
                                    // TODO
                                }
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
                    RecognizeReq::Recyclebin(req) => {
                        match req_client
                            .get(
                                base_url
                                    .join("/yolo/predict/recyclebin")
                                    .expect("recyclebin_url failed"),
                            )
                            .send()
                            .await
                        {
                            Err(_err) => {
                                // TODO
                            }
                            Ok(res) => {
                                let res: serde_json::Value = serde_json::from_str(
                                    res.text().await.expect("text decode failed").as_str(),
                                )
                                .expect("json decode failed");
                                let [red, blue, green, gray] = {
                                    let mut states = [true; 4];
                                    for entry in res["data"].as_array().expect("no data in json") {
                                        let entry = entry.as_object().expect("incorrect data");
                                        let name = entry["name"].as_str().expect("name incorrect");
                                        match name {
                                            "red_close" => {
                                                states[0] = false;
                                            }
                                            "blue_close" => {
                                                states[1] = false;
                                            }
                                            "green_close" => {
                                                states[2] = false;
                                            }
                                            "gray_close" => {
                                                states[3] = false;
                                            }
                                            _ => {}
                                        }
                                    }
                                    states
                                };
                                if let Err(_err) =
                                    req.respond(nanodesu_msgs::srv::RecognizeRecyclebin::Response {
                                        status: "Success".to_string(),
                                        red,
                                        blue,
                                        green,
                                        gray,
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
