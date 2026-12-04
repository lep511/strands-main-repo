# Customer Spending Analysis Agent

Data analysis agent built with the [Strands Agents SDK](https://strandsagents.com/) and Amazon Bedrock.

## What it does

The agent calls the `analyze_transactions` MCP tool to get a statistical breakdown of `transactions.json`, then produces an analysis report covering:

- Top spenders
- Average transaction size
- Outliers and trends over time

Results are written to `analysis_report.md`.

## Prerequisites

- Rust 2024 edition
- AWS credentials configured with access to Amazon Bedrock (`us.amazon.ergo-1.0`)

## Usage

Build the MCP server first, then run the agent:

```bash
cargo build --release --bin analyze
cargo run
```

The agent connects to `./target/release/analyze` as an MCP server (configured in `mcp.json`) and calls its `analyze_transactions` tool to get the statistical breakdown.

You can also run the analyzer standalone as an MCP server for testing:

```bash
./target/release/analyze
```

## Dataset

`transactions.json` — customer transactions from 2026-03-14 to 2026-03-30.

## Project structure

```
src/
├── main.rs              # Data analysis agent
└── bin/
    └── analyze.rs       # MCP server exposing the analyze_transactions tool
mcp.json                 # MCP server configuration for the harness
transactions.json        # Input dataset
analysis_report.md       # Agent output (generated at runtime)
```
