//! 🪟️ Adds the merged fleet counters over shared trailing intervals.

use super::{read_series_with, Directory, RingInput, MetricsError, Point, Selection};
use std::{fs::File, io};
use std::collections::BTreeMap;
use std::path::Path;

fn share(point: &Point, from: u64, to: u64) -> f64 {
    let st = point.start.max(from);
    let end = point.start.saturating_add(point.width).min(to);
    let overlap = end.saturating_sub(st);
    if overlap == 0 { 0.0 } else if overlap >= point.width { point.sum } else { point.sum * overlap as f64 / point.width as f64 }
}

/// 🧮️ Reads the longest window once and sums each counter's share in every requested window.
pub fn metric_window_totals(directory: &Path, ids: &[String], now: u64, windows_seconds: &[u64]) -> Result<BTreeMap<String, Vec<i64>>, MetricsError> {
    metric_window_totals_with(directory, ids, now, windows_seconds, |path, _| File::open(path).map(RingInput::from))
}

/// 🔄️ Computes the same windows from supplied physical ring streams and verified observations.
pub fn metric_window_totals_with(directory: &Path, ids: &[String], now: u64, windows_seconds: &[u64], open: impl FnMut(&Path, u16) -> io::Result<RingInput>) -> Result<BTreeMap<String, Vec<i64>>, MetricsError> {
    let longest = windows_seconds.iter().copied().max().unwrap_or_default().saturating_mul(1000);
    let series = read_series_with(Directory::Live(directory), now.saturating_sub(longest), now, Selection::Required(ids), true, &|| false, open)?;
    Ok(series.metrics.into_iter().map(|(id, points)| {
        let totals = windows_seconds.iter().map(|seconds| {
            let from = now.saturating_sub(seconds.saturating_mul(1000));
            let sum: f64 = points.iter().map(|point| share(point, from, now)).sum();
            (sum + 0.5).floor() as i64
        }).collect();
        (id, totals)
    }).collect())
}
