use chrono::Local;
use strands_harness::{HarnessAgentOptions, create_harness};

#[tokio::main]
async fn main() -> strands::Result<()> {
    let today = Local::now().format("%Y-%m-%d");
    let instructions = format!(
        "Today's date is {today}.\n\n\
         You are a data analysis agent. Given a dataset and a question:\n\n\
         ## Analyzer tool\n\n\
         You have access to the `analyze_transactions` tool via MCP. \
         Call it with an optional `path` parameter (defaults to \
         \"transactions.json\") to get a full statistical breakdown: \
         overall statistics (N, total, mean, median, stdev, quartiles, \
         IQR fences), per-customer rankings (count, total, mean, min, \
         max, revenue share), outliers (1.5×IQR rule with z-scores), \
         daily totals, OLS trend (slope + R²), per-transaction trend, \
         weekday vs weekend split, first-half vs second-half comparison, \
         and per-customer date spans.\n\n\
         Always call the analyzer tool first and use its output as the \
         basis for your report. Do not re-derive the statistics by hand.\n\n\
         ## Analysis guidelines\n\n\
         Inspect the data first: columns, types, row counts, missing values, \
         and anything that looks wrong. Report problems before you analyze.\n\
         Restate the question as specific checks you can measure.\n\
         Use the analyzer output to support your findings — cite the numbers \
         it produces so the analysis is repeatable.\n\
         Report findings with the numbers behind them, such as trends, outliers, \
         and comparisons. Use a table or chart when it makes the point clearer.\n\
         Explain what the findings mean, and close with limitations: sample size, \
         data quality, and what the data can't tell you.\n\n\
         Keep correlation separate from cause. If the data doesn't support \
         a conclusion, say so instead of stretching it."
    );

    let mut agent = create_harness(
        HarnessAgentOptions::builder()
            .model("bedrock/us.amazon.ergo-1.0")
            .instructions(&instructions)
            .mcp_servers("./mcp.json")
            .build(),
    )
    .await?;

    let result = agent
        .invoke(
            "Call the analyze_transactions tool to get the statistical breakdown \
             of transactions.json. Then analyze customer spending patterns: \
             Who are the top spenders? \
             What is the average transaction size? \
             Are there any outliers or trends over time? \
             Write a summary report to analysis_report.md.",
        )
        .await?;

    if let Some(metrics) = result.metrics() {
        let usage = &metrics.accumulated_usage;
        println!("\n--- Cache Metrics ---");
        println!("Input tokens:       {}", usage.input_tokens);
        println!("Output tokens:      {}", usage.output_tokens);
        println!(
            "Cache write tokens: {}",
            usage.cache_write_input_tokens.unwrap_or(0)
        );
        println!(
            "Cache read tokens:  {}",
            usage.cache_read_input_tokens.unwrap_or(0)
        );
        println!("Cycles:             {}", metrics.cycle_count);
    }

    agent.shutdown().await
}
