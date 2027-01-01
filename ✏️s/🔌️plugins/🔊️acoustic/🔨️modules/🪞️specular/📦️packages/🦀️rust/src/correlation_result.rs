//! 🎧️ Canonical binary correlation report for the native Listening window.
use semio_acoustic_simulation::{binaural_correlation::{BinauralCorrelation, BinauralCorrelationView, CorrelationBand, CorrelationPeak}, OCTAVE_BANDS};

const MAGIC: &[u8; 8] = b"ACIACC01";
const HEADER_BYTES: usize = 32;
const BAND_BYTES: usize = 49;
/// 📏️ Bounds the header and broadband and octave results.
pub const CORRELATION_BYTES: usize = HEADER_BYTES + BAND_BYTES * (1 + OCTAVE_BANDS.len());

fn frequencies(sample_rate: f64) -> impl Iterator<Item = Option<u32>> {
    std::iter::once(None).chain(OCTAVE_BANDS.into_iter()
        .take_while(move |&frequency| f64::from(frequency) * std::f64::consts::SQRT_2 < sample_rate / 2.0)
        .map(Some))
}

/// 📦️ Encodes the fixed report with a mask and two numbers for each available window.
pub fn encode(response: BinauralCorrelationView<'_>) -> Result<[u8; CORRELATION_BYTES], &'static str> {
    let sample_rate = response.sample_rate;
    if !(8000.0..=192000.0).contains(&sample_rate)
        || !response.onset_seconds.is_finite() || response.onset_seconds < 0.0
        || !response.duration_seconds.is_finite() || response.duration_seconds <= 0.0
        || (response.duration_seconds + response.onset_seconds) * sample_rate > 524288.01
        || !frequencies(sample_rate).eq(response.bands.iter().map(|band| band.frequency_hz)) { return Err("invalid correlation response"); }
    let mut bytes = [0; CORRELATION_BYTES];
    bytes[..8].copy_from_slice(MAGIC);
    bytes[8..16].copy_from_slice(&sample_rate.to_le_bytes());
    bytes[16..24].copy_from_slice(&response.onset_seconds.to_le_bytes());
    bytes[24..32].copy_from_slice(&response.duration_seconds.to_le_bytes());
    for (record, band) in bytes[HEADER_BYTES..].chunks_exact_mut(BAND_BYTES).zip(response.bands) {
        for (index, peak) in [band.early, band.late, band.full].into_iter().enumerate() {
            if let Some(peak) = peak {
                if !(0.0..=1.0).contains(&peak.coefficient) || !(-0.001..=0.001).contains(&peak.lag_seconds) {
                    return Err("invalid correlation peak");
                }
                record[0] |= 1 << index;
                let start = 1 + index * 16;
                record[start..start + 8].copy_from_slice(&peak.coefficient.to_le_bytes());
                record[start + 8..start + 16].copy_from_slice(&peak.lag_seconds.to_le_bytes());
            }
        }
    }
    Ok(bytes)
}

/// 📖️ Decodes the bounded report and rejects invalid values or padding.
pub fn decode(bytes: &[u8]) -> Result<BinauralCorrelation, &'static str> {
    if bytes.len() != CORRELATION_BYTES || &bytes[..8] != MAGIC { return Err("invalid correlation payload"); }
    let number = |bytes: &[u8], start: usize| f64::from_le_bytes(bytes[start..start + 8].try_into().unwrap());
    let sample_rate = number(bytes, 8);
    let mut bands = Vec::new();
    for (frequency_hz, record) in frequencies(sample_rate).zip(bytes[HEADER_BYTES..].chunks_exact(BAND_BYTES)) {
        let peak = |index: usize| (record[0] & (1 << index) != 0).then(|| CorrelationPeak {
            coefficient: number(record, 1 + index * 16),
            lag_seconds: number(record, 9 + index * 16),
        });
        bands.push(CorrelationBand { frequency_hz, early: peak(0), late: peak(1), full: peak(2) });
    }
    let response = BinauralCorrelation { sample_rate, onset_seconds: number(bytes, 16), duration_seconds: number(bytes, 24), bands };
    if encode(response.view())?.as_slice() != bytes { return Err("noncanonical correlation payload"); }
    Ok(response)
}

/// 📊️ Formats the Studio correlation columns as bounded UTF-8 CSV with CRLF rows.
pub fn csv(response: BinauralCorrelationView<'_>) -> Result<String, &'static str> {
    use super::csv_number::csv_number;
    use std::fmt::Write;
    encode(response)?;
    let mut text = String::new();
    text.push_str("band,frequency_hz,early_iacc,early_lag_ms,late_iacc,late_lag_ms,full_iacc,full_lag_ms,sample_rate_hz,onset_s,duration_s\r\n");
    for band in response.bands {
        if let Some(hz) = band.frequency_hz {
            write!(text, "octave,{hz}").expect("writing to a String");
        } else {
            text.push_str("broadband,");
        }
        for peak in [band.early, band.late, band.full] {
            text.push(',');
            if let Some(peak) = peak {
                csv_number(&mut text, peak.coefficient);
                text.push(',');
                csv_number(&mut text, peak.lag_seconds * 1000.0);
            } else {
                text.push(',');
            }
        }
        for number in [response.sample_rate, response.onset_seconds, response.duration_seconds] {
            text.push(',');
            csv_number(&mut text, number);
        }
        text.push_str("\r\n");
    }
    Ok(text)
}
