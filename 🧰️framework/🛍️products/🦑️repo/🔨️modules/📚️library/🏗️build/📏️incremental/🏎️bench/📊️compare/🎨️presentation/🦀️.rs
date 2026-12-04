//! 🎨️ Renders benchmark comparisons in the authored language and output format.

use super::{rows, text, ResultRows, OBJECTIVES};
use serde_json::{Number, Value};
use std::collections::BTreeMap;

fn trim(value: f64, digits: u32) -> String {
    if value.abs() >= 1e21 && value.is_finite() {
        let scientific = format!("{value:e}");
        return scientific.replace('e', "e+");
    }
    if !value.is_finite() { return if value.is_sign_negative() { "-Infinity" } else { "Infinity" }.into(); }
    let bits = value.abs().to_bits();
    let biased = ((bits >> 52) & 0x7ff) as i32;
    let mantissa = u128::from((bits & ((1 << 52) - 1)) | if biased == 0 { 0 } else { 1 << 52 });
    let scale = 10u128.pow(digits);
    let exponent = biased.max(1) - 1075;
    let scaled = mantissa * scale;
    let rounded = if exponent >= 0 {
        scaled << exponent
    } else if exponent > -128 {
        (scaled + (1u128 << (-exponent - 1))) >> -exponent
    } else { 0 };
    let sign = if rounded > 0 && value.is_sign_negative() { "-" } else { "" };
    let whole = rounded / scale;
    let fraction = rounded % scale;
    if fraction == 0 { return format!("{sign}{whole}"); }
    let fraction = format!("{fraction:0width$}", width = digits as usize);
    format!("{sign}{whole}.{}", fraction.trim_end_matches('0'))
}

/// 🔢️ Uses the authored benchmark's unit conversion and decimal presentation.
pub fn format_metric(metric: &str, value: Option<f64>) -> String {
    let Some(value) = value else { return "-".into(); };
    let (value, digits, unit) = match metric {
        "hitRatio" | "readyRatio" => (value * 100.0, 1, " %"),
        "peakRssBytes" | "swapBytes" | "availableBytes" | "storeBytes" | "reservedBytes" => (value / 1_048_576.0, 1, " MiB"),
        "speedup" => (value, 2, ""),
        "fuelPerSecond" => (value / 1e6, 2, " M/s"),
        "fuelSpent" => (value / 1e6, 1, " M"),
        "executedActions" | "inferredProjects" | "closuresVerified" | "closuresReused" | "staleFacts" | "oomKills" | "divergentWrites" | "offloadedUnits" | "capacityBreaches" => (value, 2, ""),
        _ => (value, if value < 10.0 { 2 } else { 1 }, ""),
    };
    format!("{}{unit}", trim(value, digits))
}

fn grid<const N: usize>(head: [&str; N], rows: &[[String; N]], left: &[usize], markdown: bool) -> Vec<String> {
    if markdown {
        let mut lines = vec![format!("| {} |", head.join(" | ")), format!("| {} |", (0..N).map(|i| if left.contains(&i) { ":--" } else { "--:" }).collect::<Vec<_>>().join(" | "))];
        lines.extend(rows.iter().map(|row| format!("| {} |", row.iter().map(|cell| cell.replace('|', "\\|")).collect::<Vec<_>>().join(" | "))));
        return lines;
    }
    let mut widths = head.map(|cell| cell.chars().count());
    for row in rows {
        for (width, cell) in widths.iter_mut().zip(row) { *width = (*width).max(cell.chars().count()); }
    }
    let line = |cells: [&str; N]| cells.into_iter().zip(widths).enumerate().map(|(i, (cell, width))| {
        if left.contains(&i) { format!("{cell:<width$}") } else { format!("{cell:>width$}") }
    }).collect::<Vec<_>>().join("  ");
    std::iter::once(line(head)).chain(rows.iter().map(|row| line(std::array::from_fn(|i| row[i].as_str())))).collect()
}

pub(super) fn render(result: &ResultRows<'_>, over: &[&Value], language: &str, markdown: bool) -> String {
    fn label<'a>(key: &'a str, language: &str) -> &'a str { OBJECTIVES["labels"][key][language].as_str().unwrap_or(key) }
    let t = |key| label(key, language);
    let titles: BTreeMap<_, _> = rows(&OBJECTIVES["slos"]).iter().map(|slo| (text(&slo["id"]), text(&slo["title"][language]))).collect();
    let title = |key| titles.get(key).copied().unwrap_or(key);
    let marker = |enforcement| if enforcement == "blocking" { " !" } else { "" };
    let head = |value| if markdown { format!("## {value}") } else { value };
    let tally = &result.tally;
    let counts = [
        ("improved", tally.improved), ("same", tally.same), ("regressed", tally.regressed), ("inconclusive", tally.inconclusive),
        ("incomparable", tally.incomparable), ("new", tally.new), ("missing", tally.missing),
    ];
    let summary = counts.iter().map(|(key, value)| format!("{} {value}", t(key))).collect::<Vec<_>>().join(", ");
    let mut out = vec![
        head(format!("{} ({} -> {})", t("comparison"), result.baseline_host_class, result.current_host_class)),
        String::new(),
        format!("{}: {summary}; {}: {}", t("summary"), t("blockingRegressed"), tally.blocking_regressed),
        String::new(),
    ];
    let table = result.rows.iter().map(|row| [
        title(row.slo).into(), t(row.tool).into(), row.statistic.into(),
        format_metric(row.metric, row.base.as_ref().and_then(Number::as_f64)),
        format_metric(row.metric, row.current.as_ref().and_then(Number::as_f64)),
        row.relative.as_ref().and_then(Number::as_f64).map_or_else(|| "-".into(), |value| format!("{} %", trim(value * 100.0, 1))),
        format!("{} % + {}", trim(row.tolerance_relative.as_f64().unwrap() * 100.0, 1), format_metric(row.metric, row.tolerance_absolute.as_f64())),
        format!("{}{}", t(row.status), marker(row.enforcement)),
    ]).collect::<Vec<_>>();
    out.extend(grid(["slo", "tool", "statistic", "baseline", "current", "relative", "tolerance", "status"].map(t), &table, &[0, 1, 2, 7], markdown));
    out.extend(result.rows.iter().filter_map(|row| row.reason.map(|reason| format!("- {} / {}: {}", title(row.slo), t(row.tool), t(reason)))));
    if !over.is_empty() {
        out.extend([String::new(), head(t("overBudget").into()), String::new()]);
        let table = over.iter().map(|row| {
            let metric = text(&row["metric"]);
            [title(text(&row["slo"])).into(), t(text(&row["tool"])).into(), text(&row["statistic"]).into(),
                format_metric(metric, row["value"].as_f64()), format_metric(metric, row["goal"].as_f64()),
                format_metric(metric, row["gate"].as_f64()), format!("{}{}", t(text(&row["status"])), marker(text(&row["enforcement"])))]
        }).collect::<Vec<_>>();
        out.extend(grid(["slo", "tool", "statistic", "value", "goal", "gate", "status"].map(t), &table, &[0, 1, 2, 6], markdown));
    }
    out.join("\n")
}
