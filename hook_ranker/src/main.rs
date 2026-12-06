use std::env;
use std::fs;
use std::process;

#[derive(Debug, Clone)]
struct HookMetrics {
    hook_id: String,
    views: f64,
    three_sec_holds: f64,
    audit_clicks: f64,
    conversions: f64,
    revenue_usd: f64,
}

impl HookMetrics {
    /// Computes the Wilson score lower bound (95% confidence, z = 1.96)
    /// Prevents small-sample flukes from outranking proven hooks.
    fn wilson_lower_bound(successes: f64, trials: f64) -> f64 {
        if trials <= 0.0 {
            return 0.0;
        }
        let z = 1.96_f64;
        let z2 = z * z;
        let p = (successes / trials).clamp(0.0, 1.0);
        let numerator = p + z2 / (2.0 * trials)
            - z * ((p * (1.0 - p) + z2 / (4.0 * trials)) / trials).sqrt();
        let denominator = 1.0 + z2 / trials;
        (numerator / denominator).max(0.0)
    }

    fn hold_rate_lcb(&self) -> f64 {
        Self::wilson_lower_bound(self.three_sec_holds, self.views)
    }

    fn ctr_lcb(&self) -> f64 {
        Self::wilson_lower_bound(self.audit_clicks, self.views)
    }

    fn epc(&self) -> f64 {
        if self.audit_clicks <= 0.0 {
            0.0
        } else {
            self.revenue_usd / self.audit_clicks
        }
    }

    /// Composite quantitative score weighting validated CTR (60%), 3s hold rate (25%), and EPC (15%)
    fn composite_score(&self) -> f64 {
        (self.ctr_lcb() * 100.0 * 0.60)
            + (self.hold_rate_lcb() * 100.0 * 0.25)
            + (self.epc() * 0.15)
    }
}

fn parse_csv(path: &str) -> Vec<HookMetrics> {
    let content = fs::read_to_string(path).unwrap_or_else(|err| {
        eprintln!("Failed to read '{}': {}", path, err);
        process::exit(1);
    });

    let mut records = Vec::new();
    for (idx, line) in content.lines().enumerate() {
        let trimmed = line.trim();
        if idx == 0 || trimmed.is_empty() {
            continue;
        }
        let cols: Vec<&str> = trimmed.split(',').collect();
        if cols.len() < 6 {
            continue;
        }
        records.push(HookMetrics {
            hook_id: cols[0].trim().to_string(),
            views: cols[1].trim().parse().unwrap_or(0.0),
            three_sec_holds: cols[2].trim().parse().unwrap_or(0.0),
            audit_clicks: cols[3].trim().parse().unwrap_or(0.0),
            conversions: cols[4].trim().parse().unwrap_or(0.0),
            revenue_usd: cols[5].trim().parse().unwrap_or(0.0),
        });
    }
    records
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let csv_path = args.get(1).map(String::as_str).unwrap_or("telemetry.csv");

    let mut hooks = parse_csv(csv_path);
    hooks.sort_by(|a, b| {
        b.composite_score()
            .partial_cmp(&a.composite_score())
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let total = hooks.len();
    let keep_cutoff = ((total as f64) * 0.20).ceil() as usize;

    println!("\n=== SLEZAR QUANTITATIVE HOOK RANKER (WILSON 95% LCB) ===");
    println!(
        "{:<6} | {:>7} | {:>9} | {:>8} | {:>7} | {:>7} | {}",
        "HOOK", "VIEWS", "3S_LCB%", "CTR_LCB%", "EPC($)", "SCORE", "ACTION"
    );
    println!("{}", "-".repeat(68));

    for (i, h) in hooks.iter().enumerate() {
        let action = if i < keep_cutoff && h.views >= 100.0 {
            "SCALE (TOP 20%)"
        } else if h.views < 100.0 {
            "COLLECTING DATA"
        } else {
            "KILL / MUTATE"
        };

        println!(
            "{:<6} | {:>7.0} | {:>8.2}% | {:>7.2}% | {:>7.2} | {:>7.3} | {}",
            h.hook_id,
            h.views,
            h.hold_rate_lcb() * 100.0,
            h.ctr_lcb() * 100.0,
            h.epc(),
            h.composite_score(),
            action
        );
    }
    println!();
}