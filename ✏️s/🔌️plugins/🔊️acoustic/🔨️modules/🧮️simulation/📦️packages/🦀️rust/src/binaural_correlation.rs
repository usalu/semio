//! 🎧️ Binaural interaural cross-correlation from stereo impulse samples.

#[path = "correlation_cursor.rs"]
mod cursor;

pub use cursor::{CorrelationCursor, MAX_CORRELATION_WORK_PER_ADVANCE};


/// 🎯️ Maximum absolute normalized correlation and its signed delay in seconds.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CorrelationPeak { pub coefficient: f64, pub lag_seconds: f64 }

/// 🎚️ Broadband or one octave's early, late and full-window correlation.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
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

/// 🎧️ A borrowed binaural correlation result for bounded publication.
#[derive(Clone, Copy)]
pub struct BinauralCorrelationView<'a> {
    pub sample_rate: f64,
    pub onset_seconds: f64,
    pub duration_seconds: f64,
    pub bands: &'a [CorrelationBand],
}

impl BinauralCorrelation {
    /// 📑️ Borrows result bands without making a copy.
    pub fn view(&self) -> BinauralCorrelationView<'_> {
        BinauralCorrelationView { sample_rate: self.sample_rate, onset_seconds: self.onset_seconds, duration_seconds: self.duration_seconds, bands: &self.bands }
    }
}

/// 📐️ Measures absolute normalized cross-correlation in ±1 ms about an impulse onset.
/// Positive lag means the right ear is later. Filters run causally before windowing.
pub fn analyze(left: &[f64], right: &[f64], sample_rate: f64, onset_seconds: f64) -> Result<BinauralCorrelation, &'static str> {
    let mut cursor = CorrelationCursor::new(left, right, sample_rate, onset_seconds)?;
    loop {
        cursor.allocate_next(cursor.next_allocation_bytes());
        if cursor.advance_admitted(MAX_CORRELATION_WORK_PER_ADVANCE)? { break; }
    }
    let result = cursor.result().expect("completed correlation");
    Ok(BinauralCorrelation {
        sample_rate: result.sample_rate,
        onset_seconds: result.onset_seconds,
        duration_seconds: result.duration_seconds,
        bands: result.bands.to_vec(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancellation_during_scanning_retires_each_live_page() {
        let signal = [0.5; 1000];
        let mut cursor = CorrelationCursor::new(&signal, &signal, 24_000.0, 0.0).unwrap();
        let mut admitted = 0;
        while cursor.progress().0 <= 2100 {
            admitted += cursor.allocate_next(cursor.next_allocation_bytes());
            assert!(!cursor.advance_admitted(127).unwrap());
        }
        let progress = cursor.progress();
        assert!(cursor.next_release_bytes() > 0);
        assert_eq!(cursor.release_next(cursor.next_release_bytes()), 0);
        cursor.begin_retirement();
        assert_eq!(cursor.next_allocation_bytes(), 0);
        assert!(cursor.advance_admitted(1).is_err());
        assert_eq!(cursor.progress(), progress);
        assert!(cursor.result().is_none());
        let mut released = 0;
        while cursor.next_release_bytes() > 0 {
            let quote = cursor.next_release_bytes();
            assert_eq!(cursor.release_next(quote - 1), 0);
            released += cursor.release_next(quote);
        }
        assert_eq!(admitted, released);
        assert_eq!(cursor.into_channels(), (&signal, &signal));
    }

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
