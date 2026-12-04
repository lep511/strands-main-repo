# Customer Spending Analysis Report

**Dataset:** `transactions.json` — 100 transactions, 11 customers (C102–C112), 2026-03-14 to 2026-03-30
**Method:** Statistics produced by the `analyze_transactions` tool (N, distribution, per-customer rankings, 1.5×IQR outlier rule, OLS daily trend, weekday/weekend and half-period splits). Raw file inspected separately for structure and quality.

## 1. Data Inspection & Quality

| Check | Result |
|---|---|
| Rows / schema | 100 rows; fields: `customer_id` (C###), `date` (YYYY-MM-DD), `amount` (float) |
| Missing fields | 0 |
| Non-positive or non-numeric amounts | 0 |
| Malformed dates / customer IDs | 0 |
| Exact duplicate rows | 0 |
| Coverage | 11 customers, 15 distinct dates; 1–14 transactions per day |

No data-quality problems found. Note the panel is uneven: transaction counts per customer range from 6 (C109) to 11 (C102, C105), and daily volume varies widely (1–14/day), so per-day and per-customer comparisons rest on small, unequal samples.

## 2. Questions as Measurable Checks

- **Top spenders** → rank customers by total spend and by mean transaction size; measure revenue concentration.
- **Average transaction size** → mean and median of all 100 amounts; compare mean vs. median to gauge skew.
- **Outliers** → 1.5×IQR rule (fences) plus z-scores; identify who/when.
- **Trends over time** → OLS slope of daily totals and of per-transaction amount vs. day; weekday vs. weekend split; first-half vs. second-half comparison.

## 3. Overall Statistics

| Metric | Value |
|---|---|
| N | 100 |
| Total revenue | $9,409.47 |
| **Mean transaction** | **$94.09** |
| **Median transaction** | **$82.37** |
| Std. deviation | $69.29 |
| Min / Max | $10.25 / $500.00 |
| Q1 / Q3 / IQR | $53.59 / $112.50 / $58.91 |
| IQR fences | −$34.77 / $200.87 |

The mean ($94.09) sits ~14% above the median ($82.37), and the max ($500) is >5× the mean — a right-skewed distribution driven by a handful of large purchases.

## 4. Top Spenders

| Rank | Customer | Txns | Total spend | Mean/txn | Max/txn | Revenue share |
|---|---|---|---|---|---|---|
| 1 | **C107** | 10 | $1,458.24 | $145.82 | $500.00 | 15.5% |
| 2 | **C105** | 11 | $1,247.09 | $113.37 | $310.00 | 13.3% |
| 3 | **C104** | 10 | $1,145.53 | $114.55 | $250.75 | 12.2% |
| 4 | C106 | 10 | $1,077.66 | $107.77 | $275.50 | 11.5% |
| 5 | C102 | 11 | $793.14 | $72.10 | $121.41 | 8.4% |
| 6 | C111 | 8 | $703.13 | $87.89 | $131.37 | 7.5% |
| 7 | C103 | 10 | $657.22 | $65.72 | $118.67 | 7.0% |
| 8 | C112 | 9 | $630.08 | $70.01 | $124.15 | 6.7% |
| 9 | C108 | 8 | $629.69 | $78.71 | $120.04 | 6.7% |
| 10 | C110 | 7 | $589.94 | $84.28 | $128.63 | 6.3% |
| 11 | C109 | 6 | $477.75 | $79.63 | $117.30 | 5.1% |

- The same four customers lead on both total spend and average ticket: **C107, C105, C104, C106**.
- **Concentration:** top 3 = 40.9% of revenue; top 4 = 52.4%. The top-4 totals are partly inflated by single large transactions (see §5) — e.g., C107's two outlier purchases ($500 + $350) are 58% of its total.
- Lowest totals (C109, C110, C108) also have the fewest transactions (6–8), so their lower spend reflects fewer visits as much as smaller baskets.

## 5. Outliers

Six transactions exceed the upper fence of **$200.87** (1.5×IQR rule):

| Date | Customer | Amount | z-score |
|---|---|---|---|
| 2026-03-19 | C107 | $500.00 | +5.86 |
| 2026-03-25 | C107 | $350.00 | +3.69 |
| 2026-03-18 | C105 | $310.00 | +3.12 |
| 2026-03-23 | C106 | $275.50 | +2.62 |
| 2026-03-16 | C104 | $250.75 | +2.26 |
| 2026-03-21 | C104 | $220.00 | +1.82 |

- All six outliers belong to the top-4 spenders (C104, C105, C106, C107) — no other customer exceeded $131.37.
- These 6 transactions (6% of volume) account for **$1,906.25, or ~20% of total revenue**. The $500 purchase (z = +5.86) is the single most extreme point.
- No low-side outliers (lower fence is negative, −$34.77, so small amounts like the $10.25 minimum are not flagged).

## 6. Trends Over Time

**Daily totals — no trend.** OLS slope of daily revenue is **+$1.37/day with R² = 0.000** — statistically, daily totals are flat across 2026-03-14 → 2026-03-30 ($1,079.59 on day 0 vs. $735.12 on day 16). Day-to-day variation is dominated by transaction count (1–14/day), not by a directional shift.

**Per-transaction amount — flat in aggregate.** Slope of amount vs. day is **+$0.10/day**, i.e., no meaningful change in ticket size over the period.

**Weekday vs. weekend.**

| Segment | Txns | Mean | Total |
|---|---|---|---|
| Weekday | 61 | $100.32 | $6,119.33 |
| Weekend | 39 | $84.36 | $3,290.14 |

Weekday mean ticket is ~19% higher, but 5 of the 6 outliers fall on weekdays — the gap is partly an outlier-placement effect, not necessarily a behavioral pattern.

**First half vs. second half.**

| Period | Txns | Mean | Total |
|---|---|---|---|
| First half (< 2026-03-21) | 43 | $95.06 | $4,087.74 |
| Second half (≥ 2026-03-21) | 57 | $93.36 | $5,321.73 |

Mean ticket is essentially unchanged (−1.8%); the second half simply contains more transactions (57 vs. 43). The higher second-half total reflects volume, not larger baskets.

**Within-customer pattern (observation).** In the per-customer date spans, most customers' individual amounts rise across their own transaction sequence (e.g., C103: $20.00 → $118.67; C111: $36.47 → $131.37). The aggregate per-transaction slope stays flat because the largest purchases (the §5 outliers) are concentrated in the *early* part of the window, offsetting that within-customer rise. This is an observation about the shape of the data, not evidence of a causal driver.

## 7. Summary of Findings

1. **Average transaction size is $94.09 (median $82.37)** on $9,409.47 total revenue; the distribution is right-skewed by a few large tickets.
2. **Top spenders are C107, C105, C104, and C106** — 52.4% of revenue combined; C107 alone is 15.5% and also has the highest average ticket ($145.82).
3. **Six outliers** (all from those four customers) exceed the $200.87 fence and drive ~20% of revenue; the $500 C107 purchase (z = +5.86) is the extreme.
4. **No aggregate trend over time**: daily-total slope +$1.37/day (R² = 0.000) and per-transaction slope +$0.10/day are both effectively zero; first-half and second-half mean tickets are nearly identical.
5. **Weekday tickets average more than weekend** ($100.32 vs. $84.36), but this is confounded by outlier placement.

## 8. Limitations

- **Small, short window:** 100 transactions over 17 days — slopes and segment splits have high variance and would not support forecasting.
- **Uneven sampling:** 6–11 transactions per customer and 1–14 per day; per-customer and per-day comparisons are not like-for-like.
- **Outlier influence:** a few large tickets move means and the weekday/weekend gap; medians and trimmed views would be more robust for decision-making.
- **No covariates:** the file has only customer, date, and amount — no product, channel, or category fields — so the data shows *what* was spent but cannot explain *why*. Correlation (e.g., weekday vs. spend) is not causation.