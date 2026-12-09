//! 📈️ Order statistics of the latency samples: the nearest-rank percentile of `bim.tool-latency.scenarios/v1`, in integer microseconds, so a second implementation agrees to the digit.

/// 🎯️ The nearest-rank percentile: the sample at rank `ceil(percent * n / 100)` of the sorted samples, zero for no sample.
pub fn percentile(samples: &[u64], percent: usize) -> u64 {
    if samples.is_empty() {
        return 0;
    }
    let mut sorted = samples.to_vec();
    sorted.sort_unstable();
    let rank = (percent * sorted.len()).div_ceil(100);
    sorted[rank.clamp(1, sorted.len()) - 1]
}

/// 🔝️ The largest sample, zero for no sample.
pub fn maximum(samples: &[u64]) -> u64 {
    samples.iter().copied().max().unwrap_or(0)
}

/// 🔢️ Microseconds as milliseconds.
pub fn millis(micros: u64) -> f64 {
    micros as f64 / 1000.0
}

/// 🧮️ The element-wise sum of two equally long sample lists.
pub fn total(first: &[u64], second: &[u64]) -> Vec<u64> {
    first.iter().zip(second).map(|(a, b)| a + b).collect()
}
