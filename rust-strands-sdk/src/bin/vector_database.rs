use chrono::Local;
use strands_harness::{HarnessAgentOptions, create_harness};

#[tokio::main]
async fn main() -> strands::Result<()> {
    let today = Local::now().format("%Y-%m-%d");
    let instructions = format!("Today's date is {today}.");

    let mut agent = create_harness(
        HarnessAgentOptions::builder()
            .model("bedrock/us.anthropic.claude-opus-4-6-v1")
            .instructions(&instructions)
            .build(),
    )
    .await?;
    agent
        .invoke("Research the top three vector databases, compare pricing and limits, and write it up in comparison.md")
        .await?;
    agent.shutdown().await
}
