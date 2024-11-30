use std::time::Duration;

use futures::StreamExt;
use r2r::{nanodesu_msgs, QosProfile};
use url::Url;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let ctx = r2r::Context::create()?;
    let mut node = r2r::Node::create(ctx, "playsound_server", "nanodesu_playsound")?;

    let base_url = node
        .get_parameter::<String>("base_url")
        .unwrap_or("http://localhost:2333".to_string());

    let base_url = Url::parse(&base_url).unwrap();

    tokio::spawn({
        let client = reqwest::Client::new();
        let play_tts_url_base = base_url
            .join("/tts/tts/oneline/")
            .expect("incorrect play tts url");

        let mut play_tts_service = node.create_service::<nanodesu_msgs::srv::PlayTTS::Service>(
            "/nanodesu_playsound/play_tts",
            QosProfile::default(),
        )?;
        async move {
            while let Some(req) = play_tts_service.next().await {
                let tts_text = req.message.text.to_owned();
                match client
                    .get(
                        play_tts_url_base
                            .join(&tts_text)
                            .expect("tts url combine failed"),
                    )
                    .send()
                    .await
                {
                    Err(_err) => {
                        // TODO
                    }
                    Ok(_res) => {
                        if let Err(_err) = req.respond(nanodesu_msgs::srv::PlayTTS::Response {
                            status: "Success".to_string(),
                        }) {
                            // TODO
                        }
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
