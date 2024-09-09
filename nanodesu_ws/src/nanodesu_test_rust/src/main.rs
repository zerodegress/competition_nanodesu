use futures::{future, stream::StreamExt};
use r2r::QosProfile;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ctx = r2r::Context::create()?;
    let mut node = r2r::Node::create(ctx, "minimal_subscriber", "")?;
    let logger = node.logger().to_owned();

    let sub = node.subscribe::<r2r::std_msgs::msg::String>("/topic", QosProfile::default())?;
    
    let handle = tokio::task::spawn_blocking(move || loop {
        node.spin_once(std::time::Duration::from_millis(100));
    });

    sub.for_each(|msg| {
        r2r::log_info!(logger.as_str(), "I heard '{}'", msg.data);
        future::ready(())
    })
    .await;

    handle.await?;

    Ok(())
}