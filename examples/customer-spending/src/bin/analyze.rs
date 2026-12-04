use chrono::{Datelike, NaiveDate};
use rmcp::{
    ServerHandler, ServiceExt,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{ServerCapabilities, ServerConfig},
    schemars, tool, tool_handler, tool_router,
    transport::stdio,
};
use serde::Deserialize;
use std::{collections::HashMap, fmt::Write, fs};

#[derive(Deserialize)]
struct Transaction {
    customer_id: String,
    amount: f64,
    date: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct AnalyzeParams {
    /// Path to the transactions JSON file. Defaults to "transactions.json".
    path: Option<String>,
}

fn mean(vals: &[f64]) -> f64 {
    vals.iter().sum::<f64>() / vals.len() as f64
}

fn median(vals: &mut [f64]) -> f64 {
    vals.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = vals.len();
    if n.is_multiple_of(2) {
        (vals[n / 2 - 1] + vals[n / 2]) / 2.0
    } else {
        vals[n / 2]
    }
}

fn stdev_sample(vals: &[f64]) -> f64 {
    let m = mean(vals);
    let var = vals.iter().map(|v| (v - m).powi(2)).sum::<f64>() / (vals.len() - 1) as f64;
    var.sqrt()
}

fn quartiles(vals: &mut [f64]) -> (f64, f64) {
    vals.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = vals.len();
    let q1 = median_of_slice(&vals[..n / 2]);
    let upper_start = if n.is_multiple_of(2) {
        n / 2
    } else {
        n / 2 + 1
    };
    let q3 = median_of_slice(&vals[upper_start..]);
    (q1, q3)
}

fn median_of_slice(vals: &[f64]) -> f64 {
    let n = vals.len();
    if n.is_multiple_of(2) {
        (vals[n / 2 - 1] + vals[n / 2]) / 2.0
    } else {
        vals[n / 2]
    }
}

fn parse_date(s: &str) -> NaiveDate {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").expect("invalid date")
}

fn run_analysis(path: &str) -> Result<String, String> {
    let data =
        fs::read_to_string(path).map_err(|e| format!("Error reading {path}: {e}"))?;
    let txns: Vec<Transaction> =
        serde_json::from_str(&data).map_err(|e| format!("Error parsing JSON: {e}"))?;

    let mut out = String::new();

    let amounts: Vec<f64> = txns.iter().map(|t| t.amount).collect();
    let n = txns.len();
    let total: f64 = amounts.iter().sum();
    let mean_amt = mean(&amounts);
    let median_amt = median(&mut amounts.clone());
    let std_amt = stdev_sample(&amounts);
    let (q1, q3) = quartiles(&mut amounts.clone());
    let iqr = q3 - q1;
    let lo_fence = q1 - 1.5 * iqr;
    let hi_fence = q3 + 1.5 * iqr;

    writeln!(out, "N={n}  total={total:.2}  mean={mean_amt:.2}  median={median_amt:.2}").unwrap();
    writeln!(
        out,
        "stdev={std_amt:.2}  min={:.2}  max={:.2}",
        amounts.iter().cloned().reduce(f64::min).unwrap(),
        amounts.iter().cloned().reduce(f64::max).unwrap()
    )
    .unwrap();
    writeln!(out, "Q1={q1:.2}  Q3={q3:.2}  IQR={iqr:.2}  fences=[{lo_fence:.2}, {hi_fence:.2}]")
        .unwrap();

    let mut by_cust: HashMap<&str, Vec<f64>> = HashMap::new();
    for t in &txns {
        by_cust.entry(&t.customer_id).or_default().push(t.amount);
    }

    let mut cust_rows: Vec<(&str, usize, f64, f64, f64, f64, f64)> = by_cust
        .iter()
        .map(|(&cid, amts)| {
            let cust_total: f64 = amts.iter().sum();
            (
                cid,
                amts.len(),
                cust_total,
                mean(amts),
                amts.iter().cloned().reduce(f64::min).unwrap(),
                amts.iter().cloned().reduce(f64::max).unwrap(),
                cust_total / total * 100.0,
            )
        })
        .collect();
    cust_rows.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap());

    writeln!(out, "\nPER CUSTOMER (ranked by total spend):").unwrap();
    writeln!(
        out,
        "{:6}{:>3}{:>10}{:>9}{:>9}{:>9}{:>8}",
        "id", "n", "total", "mean", "min", "max", "share%"
    )
    .unwrap();
    for (cid, cnt, cust_total, cust_mean, cust_min, cust_max, share) in &cust_rows {
        writeln!(
            out,
            "{cid:6}{cnt:>3}{cust_total:>10.2}{cust_mean:>9.2}{cust_min:>9.2}{cust_max:>9.2}{share:>8.1}"
        )
        .unwrap();
    }

    let top3_share: f64 = cust_rows.iter().take(3).map(|r| r.6).sum();
    writeln!(out, "Top-3 concentration: {top3_share:.1}% of revenue").unwrap();

    writeln!(out, "\nOUTLIERS (IQR rule, 1.5xIQR):").unwrap();
    let mut outlier_txns: Vec<&Transaction> = txns
        .iter()
        .filter(|t| t.amount > hi_fence || t.amount < lo_fence)
        .collect();
    outlier_txns.sort_by(|a, b| b.amount.partial_cmp(&a.amount).unwrap());
    for t in &outlier_txns {
        let z = (t.amount - mean_amt) / std_amt;
        writeln!(out, "  {} {} {:>8.2}  z={z:+.2}", t.date, t.customer_id, t.amount).unwrap();
    }

    let mut by_day: HashMap<&str, Vec<f64>> = HashMap::new();
    for t in &txns {
        by_day.entry(&t.date).or_default().push(t.amount);
    }
    let mut days: Vec<&&str> = by_day.keys().collect();
    days.sort();

    writeln!(out, "\nDAILY TOTALS:").unwrap();
    for d in &days {
        let amts = &by_day[**d];
        let day_total: f64 = amts.iter().sum();
        let day_mean = mean(amts);
        writeln!(
            out,
            "  {}  n={}  total={:>8.2}  mean={:>7.2}",
            d,
            amts.len(),
            day_total,
            day_mean
        )
        .unwrap();
    }

    let day0 = parse_date(days[0]);
    let xs: Vec<f64> = days
        .iter()
        .map(|d| (parse_date(d) - day0).num_days() as f64)
        .collect();
    let ys: Vec<f64> = days.iter().map(|d| by_day[**d].iter().sum()).collect();
    let nd = xs.len() as f64;
    let sx: f64 = xs.iter().sum();
    let sy: f64 = ys.iter().sum();
    let sxx: f64 = xs.iter().map(|x| x * x).sum();
    let sxy: f64 = xs.iter().zip(&ys).map(|(x, y)| x * y).sum();
    let slope = (nd * sxy - sx * sy) / (nd * sxx - sx * sx);
    let intercept = (sy - slope * sx) / nd;
    let ybar = sy / nd;
    let ss_tot: f64 = ys.iter().map(|y| (y - ybar).powi(2)).sum();
    let ss_res: f64 = xs
        .iter()
        .zip(&ys)
        .map(|(x, y)| (y - (intercept + slope * x)).powi(2))
        .sum();
    let r2 = 1.0 - ss_res / ss_tot;
    let last_idx = xs.len() - 1;
    writeln!(
        out,
        "\nDaily-total trend: slope={slope:+.2} $/day  R^2={r2:.3}  \
         (day0={} total {:.2}, day{}={} total {:.2})",
        days[0], ys[0], xs[last_idx] as i64, days[last_idx], ys[last_idx]
    )
    .unwrap();

    let xs2: Vec<f64> = txns
        .iter()
        .map(|t| (parse_date(&t.date) - day0).num_days() as f64)
        .collect();
    let all_amounts: Vec<f64> = txns.iter().map(|t| t.amount).collect();
    let mx = mean(&xs2);
    let my = mean(&all_amounts);
    let num: f64 = xs2
        .iter()
        .zip(&all_amounts)
        .map(|(x, y)| (x - mx) * (y - my))
        .sum();
    let den: f64 = xs2.iter().map(|x| (x - mx).powi(2)).sum();
    let slope_t = num / den;
    writeln!(out, "Per-transaction amount vs day: slope={slope_t:+.2} $/day").unwrap();

    let (mut we, mut wd): (Vec<f64>, Vec<f64>) = (Vec::new(), Vec::new());
    for t in &txns {
        let d = parse_date(&t.date);
        if d.weekday().num_days_from_monday() >= 5 {
            we.push(t.amount);
        } else {
            wd.push(t.amount);
        }
    }
    let wd_total: f64 = wd.iter().sum();
    let we_total: f64 = we.iter().sum();
    writeln!(
        out,
        "Weekday (n={}): mean={:.2} total={:.2} | Weekend (n={}): mean={:.2} total={:.2}",
        wd.len(),
        mean(&wd),
        wd_total,
        we.len(),
        mean(&we),
        we_total
    )
    .unwrap();

    let mid = days[days.len() / 2];
    let h1: Vec<f64> = txns
        .iter()
        .filter(|t| t.date.as_str() < *mid)
        .map(|t| t.amount)
        .collect();
    let h2: Vec<f64> = txns
        .iter()
        .filter(|t| t.date.as_str() >= *mid)
        .map(|t| t.amount)
        .collect();
    let h1_total: f64 = h1.iter().sum();
    let h2_total: f64 = h2.iter().sum();
    writeln!(
        out,
        "First half  (<{}): n={} mean={:.2} total={:.2}",
        mid,
        h1.len(),
        mean(&h1),
        h1_total
    )
    .unwrap();
    writeln!(
        out,
        "Second half (>={}): n={} mean={:.2} total={:.2}",
        mid,
        h2.len(),
        mean(&h2),
        h2_total
    )
    .unwrap();

    writeln!(out, "\nPER-CUSTOMER DATE SPANS:").unwrap();
    let mut cust_ids: Vec<&str> = by_cust.keys().copied().collect();
    cust_ids.sort();
    for cid in cust_ids {
        let mut dates: Vec<&str> = txns
            .iter()
            .filter(|t| t.customer_id == cid)
            .map(|t| t.date.as_str())
            .collect();
        dates.sort();
        let amts: Vec<f64> = txns
            .iter()
            .filter(|t| t.customer_id == cid)
            .map(|t| t.amount)
            .collect();
        writeln!(
            out,
            "  {}: {} txns {}..{}  amounts={:?}",
            cid,
            dates.len(),
            dates[0],
            dates[dates.len() - 1],
            amts
        )
        .unwrap();
    }

    Ok(out)
}

#[derive(Debug, Clone)]
struct AnalyzeServer {
    tool_router: ToolRouter<Self>,
}

impl AnalyzeServer {
    fn new() -> Self {
        Self {
            tool_router: Self::tool_router(),
        }
    }
}

#[tool_router]
impl AnalyzeServer {
    /// Run a full statistical breakdown of a transactions JSON file.
    /// Returns overall statistics (N, total, mean, median, stdev, quartiles, IQR fences),
    /// per-customer rankings (count, total, mean, min, max, revenue share),
    /// outliers (1.5xIQR rule with z-scores), daily totals, OLS trend (slope + R²),
    /// per-transaction trend, weekday vs weekend split, first-half vs second-half
    /// comparison, and per-customer date spans.
    #[tool(description = "Analyze a transactions JSON file and return a full statistical breakdown: \
        overall stats, per-customer rankings, outliers, daily totals, trends, and date spans.")]
    fn analyze_transactions(
        &self,
        Parameters(AnalyzeParams { path }): Parameters<AnalyzeParams>,
    ) -> String {
        let path = path.unwrap_or_else(|| "transactions.json".to_string());
        match run_analysis(&path) {
            Ok(report) => report,
            Err(e) => format!("ERROR: {e}"),
        }
    }
}

#[tool_handler]
impl ServerHandler for AnalyzeServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_instructions("Transaction analysis MCP server")
    }
}

#[tokio::main]
async fn main() {
    let server = AnalyzeServer::new();
    let service = server.serve(stdio()).await.expect("failed to start MCP server");
    service.waiting().await.expect("MCP server error");
}
