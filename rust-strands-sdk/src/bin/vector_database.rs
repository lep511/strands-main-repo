use chrono::Local;
use strands_harness::{HarnessAgentOptions, create_harness};

#[tokio::main]
async fn main() -> strands::Result<()> {
    let today = Local::now().format("%Y-%m-%d");
    let instructions = format!("Today's date is {today}.");

    let mut agent = create_harness(
        HarnessAgentOptions::builder()
            .model("bedrock/us.amazon.ergo-1.0")
            .instructions(&instructions)
            .build(),
    )
    .await?;
    let result = agent
        .invoke("Research the top three vector databases, compare pricing and limits, and write it up in comparison.md")
        .await?;

    if let Some(metrics) = result.metrics() {
        let usage = &metrics.accumulated_usage;
        println!("\n--- Cache Metrics ---");
        println!("Input tokens:       {}", usage.input_tokens);
        println!("Output tokens:      {}", usage.output_tokens);
        println!("Cache write tokens: {}", usage.cache_write_input_tokens.unwrap_or(0));
        println!("Cache read tokens:  {}", usage.cache_read_input_tokens.unwrap_or(0));
        println!("Cycles:             {}", metrics.cycle_count);
    }

    agent.shutdown().await
}
