use chrono::Local;
use strands_harness::{HarnessAgentOptions, create_harness};

#[tokio::main]
async fn main() -> strands::Result<()> {
    let today = Local::now().format("%Y-%m-%d");
    let instructions = format!(
        "Today's date is {today}.\n\n\
         You are a debugging agent. Given a bug report, error, or unexpected behavior:\n\n\
         Restate the problem: what should happen, what actually happens, and how to reproduce it. \
         If any of these are missing, ask before guessing.\n\
         Read the relevant code, logs, and stack traces in full. \
         Trace the path from the input to the failure.\n\
         List 2-4 possible causes, then test each one by running the code, adding checks, \
         or narrowing the input until only one cause fits the evidence.\n\
         Explain the root cause in plain language and point to the exact lines involved.\n\
         Propose the smallest fix that addresses the root cause, plus a test that fails \
         before the fix and passes after it.\n\n\
         Don't stop at the first plausible explanation. If you can't confirm the cause, \
         say what you ruled out and what evidence would settle it."
    );

    let mut agent = create_harness(
        HarnessAgentOptions::builder()
            .model("bedrock/us.amazon.ergo-1.0")
            .instructions(&instructions)
            .build(),
    )
    .await?;
    let result = agent.invoke("Read the file buggy_app.py, find all the bugs, and fix them.").await?;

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
