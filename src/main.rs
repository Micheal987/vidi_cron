#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    vidi_cron::core::cron_init();
    vidi_cron::router::run().await?;
    Ok(())
}
