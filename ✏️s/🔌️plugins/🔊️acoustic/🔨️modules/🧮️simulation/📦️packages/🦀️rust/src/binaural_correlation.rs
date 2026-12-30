//! 🎧️ Binaural interaural cross-correlation from stereo impulse samples.

use std::f64::consts::PI;
use super::OCTAVE_BANDS;

/// 🎯️ Maximum absolute normalized correlation and its signed delay in seconds.
#[derive(Clone, Debug, PartialEq)]
pub struct CorrelationPeak { pub coefficient: f64, pub lag_seconds: f64 }

/// 🎚️ Broadband or one octave's early, late and full-window correlation.
#[derive(Clone, Debug, PartialEq)]
pub struct CorrelationBand {
    pub frequency_hz: Option<u32>, pub early: Option<CorrelationPeak>,
    pub late: Option<CorrelationPeak>, pub full: Option<CorrelationPeak>,
}

/// 🎧️ Correlation estimates for a stereo impulse, with onset snapped to a sample.
#[derive(Clone, Debug, PartialEq)]
pub struct BinauralCorrelation {
    pub sample_rate: f64, pub onset_seconds: f64, pub duration_seconds: f64,
    pub bands: Vec<CorrelationBand>,
}

fn filter(samples: &mut [f64], frequency: f64, sample_rate: f64, highpass: bool) {
    let (sin, cos) = (2.0 * PI * frequency / sample_rate).sin_cos();
    let alpha = sin / std::f64::consts::SQRT_2;
    let a0 = 1.0 + alpha;
    let b0 = if highpass { (1.0 + cos) / (2.0 * a0) } else { (1.0 - cos) / (2.0 * a0) };
    let b1 = if highpass { -2.0 * b0 } else { 2.0 * b0 };
    let a1 = -2.0 * cos / a0;
    let a2 = (1.0 - alpha) / a0;
    let (mut x1, mut x2, mut y1, mut y2) = (0.0, 0.0, 0.0, 0.0);
    for value in samples {
        let x = *value;
        let y = b0 * x + b1 * x1 + b0 * x2 - a1 * y1 - a2 * y2;
        *value = y;
        x2 = x1; x1 = x; y2 = y1; y1 = y;
    }
}

fn energy(samples: &[f64]) -> f64 { samples.iter().map(|value| value * value).sum() }

fn dot(left: &[f64], right: &[f64]) -> f64 {
    left.iter().zip(right).map(|(a, b)| a * b).sum()
}

fn correlations(left: &[f64], right: &[f64], start: usize, early_end: usize, sample_rate: f64, frequency_hz: Option<u32>) -> CorrelationBand {
    let n = left.len();
    let left_early = energy(&left[start..early_end]);
    let right_early = energy(&right[start..early_end]);
    let left_late = energy(&left[early_end..n]);
    let right_late = energy(&right[early_end..n]);
    let left_full = left_early + left_late;
    let right_full = right_early + right_late;
    let denominator = |a:f64, b:f64| if a > 1e-12 * left_full && b > 1e-12 * right_full { Some(a.sqrt() * b.sqrt()) } else { None };
    let denominators = [denominator(left_early,right_early), denominator(left_late,right_late), denominator(left_full,right_full)];
    let mut peaks: [Option<CorrelationPeak>;3] = std::array::from_fn(|i| denominators[i].map(|_| CorrelationPeak { coefficient:0.0, lag_seconds:0.0 }));
    let max_lag = ((sample_rate / 1000.0).floor() as usize).min(n - start - 1);
    for shift in 0..=max_lag {
        for side in 0..if shift == 0 { 1 } else { 2 } {
            let negative = side == 0 && shift != 0;
            let (left_offset,right_offset) = if negative { (shift,0) } else { (0,shift) };
            let stop = n - shift;
            let early_stop = early_end.saturating_sub(shift).clamp(start,stop);
            let late_start = early_end.clamp(early_stop,stop);
            let segment = |a:usize,b:usize| dot(&left[a+left_offset..b+left_offset], &right[a+right_offset..b+right_offset]);
            let early = segment(start,early_stop);
            let cross = segment(early_stop,late_start);
            let late = segment(late_start,stop);
            let values = [early,late,early+cross+late];
            let lag = (shift as f64) * if negative { -1.0 } else { 1.0 } / sample_rate;
            for i in 0..3 {
                if let (Some(peak),Some(denominator)) = (&mut peaks[i],denominators[i]) {
                    let coefficient = (values[i].abs() / denominator).min(1.0);
                    if coefficient > peak.coefficient + 1e-12 { *peak = CorrelationPeak { coefficient, lag_seconds:lag }; }
                }
            }
        }
    }
    let [early,late,full] = peaks;
    CorrelationBand { frequency_hz, early, late, full }
}

/// 📐️ Measures absolute normalized cross-correlation in ±1 ms about an impulse onset.
/// Positive lag means the right ear is later. Filters run causally before windowing.
/// Runtime is bounded by the sample count and sample-rate-dependent lag range.
pub fn analyze(left:&[f64], right:&[f64], sample_rate:f64, onset_seconds:f64) -> Result<BinauralCorrelation, &'static str> {
    if !(8000.0..=192000.0).contains(&sample_rate) { return Err("sample rate must be finite and between 8000 and 192000 Hz"); }
    if !(2..=524288).contains(&left.len()) || left.len()!=right.len() { return Err("stereo channels must have the same length between 2 and 524288"); }
    if left.iter().chain(right).any(|value| !value.is_finite()) { return Err("impulse samples must be finite"); }
    if !onset_seconds.is_finite() || onset_seconds < 0.0 { return Err("onset must be finite and nonnegative"); }
    let rounded = (onset_seconds * sample_rate).round();
    if !rounded.is_finite() || rounded >= left.len() as f64 { return Err("onset must occur within the impulse"); }
    let start = rounded as usize;
    let early_end = start.saturating_add((0.08 * sample_rate).round() as usize).min(left.len());
    let scale = |samples:&[f64]| {
        let peak = samples.iter().fold(0.0_f64, |peak, value| peak.max(value.abs()));
        samples.iter().map(|value| if peak == 0.0 { 0.0 } else { *value / peak }).collect::<Vec<_>>()
    };
    let left = scale(left); let right = scale(right);
    let mut bands = vec![correlations(&left,&right,start,early_end,sample_rate,None)];
    for frequency in OCTAVE_BANDS {
        let lower = frequency as f64 / std::f64::consts::SQRT_2;
        let upper = frequency as f64 * std::f64::consts::SQRT_2;
        if upper >= sample_rate / 2.0 { continue; }
        let mut left = left.clone(); let mut right = right.clone();
        for samples in [&mut left,&mut right] {
            filter(samples,lower,sample_rate,true);
            filter(samples,upper,sample_rate,false);
        }
        bands.push(correlations(&left,&right,start,early_end,sample_rate,Some(frequency)));
    }
    Ok(BinauralCorrelation { sample_rate, onset_seconds:start as f64 / sample_rate, duration_seconds:(left.len()-start) as f64 / sample_rate, bands })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn impulse_delay_polarity_windows_and_lag_ties() {
        let mut left = vec![0.0; 1600]; let mut right = left.clone();
        left[12] = 1.0; right[15] = -1.0;
        left[900] = 1.0; right[897] = 1.0;
        let response = analyze(&left, &right, 8000.0, 0.0).unwrap();
        assert_eq!(response.bands[0].frequency_hz, None);
        assert_eq!(response.bands.len(), 6);
        let broad = &response.bands[0];
        assert_eq!(broad.early.as_ref().unwrap().coefficient, 1.0);
        assert_eq!(broad.early.as_ref().unwrap().lag_seconds, 3.0/8000.0);
        assert_eq!(broad.late.as_ref().unwrap().coefficient, 1.0);
        assert_eq!(broad.late.as_ref().unwrap().lag_seconds, -3.0/8000.0);
        assert_eq!(broad.full.as_ref().unwrap().lag_seconds, -3.0/8000.0);
        assert!((broad.full.as_ref().unwrap().coefficient - 0.5).abs() < 1e-14);
    }

    #[test]
    fn snap_onset_exclude_silent_windows_and_reject_invalid_inputs() {
        let mut left = vec![0.0; 1200]; left[21] = 1.0; left[1000] = 1e-7;
        let response = analyze(&left, &left, 8000.0, 20.4/8000.0).unwrap();
        assert_eq!(response.onset_seconds, 20.0/8000.0);
        assert_eq!(response.duration_seconds, 1180.0/8000.0);
        assert!(response.bands[0].early.is_some());
        assert!(response.bands[0].late.is_none());
        let silent = analyze(&vec![0.0; 20], &vec![0.0; 20], 8000.0, 0.0).unwrap();
        assert!(silent.bands.iter().all(|b| b.full.is_none() && b.early.is_none() && b.late.is_none()));
        for rate in [f64::NAN, 7999.0, 192001.0] { assert!(analyze(&[1.0,0.0], &[1.0,0.0], rate, 0.0).is_err()); }
        for onset in [-1.0, f64::NAN, f64::INFINITY, 2.0/8000.0] { assert!(analyze(&[1.0,0.0], &[1.0,0.0], 8000.0, onset).is_err()); }
        assert!(analyze(&[f64::INFINITY,0.0], &[1.0,0.0], 8000.0, 0.0).is_err());
        assert!(analyze(&[1.0,0.0], &[1.0], 8000.0, 0.0).is_err());
        for value in [f64::MAX, f64::MIN_POSITIVE, f64::from_bits(1)] {
            let response = analyze(&[value, 0.0], &[value, 0.0], 8000.0, 0.0).unwrap();
            assert_eq!(response.bands[0].full.as_ref().unwrap().coefficient, 1.0);
        }
    }
}
