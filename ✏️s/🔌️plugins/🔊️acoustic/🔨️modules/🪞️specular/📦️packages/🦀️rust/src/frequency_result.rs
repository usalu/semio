//! 📈️ Canonical fixed-size native frequency response publication.
use semio_acoustic_simulation::binaural_correlation::{BinauralCorrelation, BinauralCorrelationView};
use semio_acoustic_simulation::frequency_response::{FrequencyBand, FrequencyResponse, FrequencyResponseView};
use super::{correlation_result, csv_number::csv_number};
/// 📏️ Header and 55 records of frequency, mask and two values.
pub const RESULT_BYTES: usize = 32 + 55 * 25;
const MAGIC: &[u8; 8] = b"ACFREQ01";
/// 📦️ Encodes zero-based pair ordinals and a finite ascending response.
pub fn encode(source: u8, receiver: u8, response: &FrequencyResponse) -> Result<[u8; RESULT_BYTES], &'static str> {
    encode_view(source, receiver, response.view())
}
/// 🧮️ Encodes a borrowed response without cloning its band storage.
pub fn encode_view(source: u8, receiver: u8, response: FrequencyResponseView<'_>) -> Result<[u8; RESULT_BYTES], &'static str> {
    if source >= 8 || receiver >= 8 || !(8000.0..=192000.0).contains(&response.sample_rate)
        || !response.resolution_hz.is_finite() || response.resolution_hz <= 0.0
        || response.resolution_hz > response.sample_rate / 2.0 || response.bands.len() > 55 { return Err("invalid frequency response"); }
    let mut previous = 0.0;
    for band in response.bands {
        if !band.frequency_hz.is_finite() || band.frequency_hz <= previous
            || band.left_db.is_some_and(|v| !v.is_finite()) || band.right_db.is_some_and(|v| !v.is_finite()) { return Err("invalid frequency band"); }
        previous = band.frequency_hz;
    }
    let mut bytes = [0; RESULT_BYTES];
    bytes[..8].copy_from_slice(MAGIC);
    bytes[8] = source; bytes[9] = receiver; bytes[10] = response.bands.len() as u8;
    bytes[16..24].copy_from_slice(&response.sample_rate.to_le_bytes());
    bytes[24..32].copy_from_slice(&response.resolution_hz.to_le_bytes());
    for (index, band) in response.bands.iter().enumerate() {
        let offset = 32 + index * 25;
        bytes[offset..offset+8].copy_from_slice(&band.frequency_hz.to_le_bytes());
        for (field, value) in [band.left_db, band.right_db].into_iter().enumerate() {
            if let Some(value) = value {
                bytes[offset+8] |= 1 << field;
                bytes[offset+9+field*8..offset+17+field*8].copy_from_slice(&value.to_le_bytes());
            }
        }
    }
    Ok(bytes)
}
/// 📖️ Decodes a canonical record, rejecting nonzero padding and invalid values.
pub fn decode(bytes: &[u8]) -> Result<(u8, u8, FrequencyResponse), &'static str> {
    if bytes.len() != RESULT_BYTES || &bytes[..8] != MAGIC || bytes[10] > 55 { return Err("invalid frequency payload"); }
    let number = |start: usize| f64::from_le_bytes(bytes[start..start+8].try_into().unwrap());
    let mut bands = Vec::with_capacity(bytes[10] as usize);
    for index in 0..bytes[10] as usize {
        let offset = 32 + index * 25;
        let mask = bytes[offset+8];
        if mask & !3 != 0 { return Err("invalid frequency mask"); }
        bands.push(FrequencyBand { frequency_hz: number(offset),
            left_db: (mask & 1 != 0).then(|| number(offset+9)),
            right_db: (mask & 2 != 0).then(|| number(offset+17)) });
    }
    let response = FrequencyResponse { sample_rate: number(16), resolution_hz: number(24), bands };
    if encode(bytes[8], bytes[9], &response)?.as_slice() != bytes { return Err("noncanonical frequency payload"); }
    Ok((bytes[8], bytes[9], response))
}
/// 📏️ Fixed size of the selected pair's combined listening analysis.
pub const LISTENING_BYTES: usize = RESULT_BYTES + correlation_result::CORRELATION_BYTES;

/// 🎧️ Encodes frequency response and correlation for the same selected pair.
pub fn encode_listening(source: u8, receiver: u8, spectrum: FrequencyResponseView<'_>, correlation: BinauralCorrelationView<'_>) -> Result<[u8; LISTENING_BYTES], &'static str> {
    if spectrum.sample_rate != correlation.sample_rate { return Err("listening sample rates differ"); }
    let mut bytes = [0; LISTENING_BYTES];
    bytes[..RESULT_BYTES].copy_from_slice(&encode_view(source, receiver, spectrum)?);
    bytes[RESULT_BYTES..].copy_from_slice(&correlation_result::encode(correlation)?);
    Ok(bytes)
}

/// 🧾️ Decodes the selected pair and both sections of its listening report.
pub fn decode_listening(bytes: &[u8]) -> Result<(u8, u8, FrequencyResponse, BinauralCorrelation), &'static str> {
    if bytes.len() != LISTENING_BYTES { return Err("invalid listening report"); }
    let (source, receiver, spectrum) = decode(&bytes[..RESULT_BYTES])?;
    let correlation = correlation_result::decode(&bytes[RESULT_BYTES..])?;
    if spectrum.sample_rate != correlation.sample_rate { return Err("listening sample rates differ"); }
    Ok((source, receiver, spectrum, correlation))
}

/// 📏️ Bounds the serialized 55 rows and their five numeric cells.
pub const MAXIMUM_CSV_BYTES: usize = 8192;

/// 📊️ Formats the Studio five-column response as bounded UTF-8 CSV with CRLF rows.
pub fn csv(response: FrequencyResponseView<'_>) -> Result<String, &'static str> {
    encode_view(0, 0, response)?;
    let mut text = String::new();
    text.push_str("frequency_hz,left_db_re_unity,right_db_re_unity,sample_rate_hz,fft_resolution_hz\r\n");
    for band in response.bands {
        csv_number(&mut text, band.frequency_hz);
        text.push(',');
        if let Some(value) = band.left_db { csv_number(&mut text, value); }
        text.push(',');
        if let Some(value) = band.right_db { csv_number(&mut text, value); }
        text.push(',');
        csv_number(&mut text, response.sample_rate);
        text.push(',');
        csv_number(&mut text, response.resolution_hz);
        text.push_str("\r\n");
    }
    if text.len() > MAXIMUM_CSV_BYTES { return Err("frequency CSV exceeds its publication bound"); }
    Ok(text)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn csv_matches_studio_rows_and_refuses_invalid_numbers() {
        let fixture: semio_framework_value::DslValue = semio_framework_pack_json::from_json_str(
            include_str!("../../../../../🎛️apps/acoustic/frequency-response-export.fixture.json"),
            semio_framework_pack_json::JsonMemberPolicy::Reject,
        ).unwrap();
        let result = fixture.get("result").unwrap();
        let response = FrequencyResponse {
            sample_rate: result.get("sampleRate").and_then(|value| value.as_f64()).unwrap(),
            resolution_hz: result.get("resolutionHz").and_then(|value| value.as_f64()).unwrap(),
            bands: result.get("bands").and_then(|value| value.as_array()).unwrap().iter().map(|band| FrequencyBand {
                frequency_hz: band.get("frequencyHz").and_then(|value| value.as_f64()).unwrap(),
                left_db: band.get("leftDb").and_then(|value| value.as_f64()),
                right_db: band.get("rightDb").and_then(|value| value.as_f64()),
            }).collect(),
        };
        assert_eq!(csv(response.view()).unwrap(), fixture.get("csv").and_then(|value| value.as_str()).unwrap());
        let signed_zero = FrequencyResponse { bands: vec![FrequencyBand { right_db: Some(-0.0), ..response.bands[1] }], ..response.clone() };
        assert!(csv(signed_zero.view()).unwrap().ends_with("2000,,0,8000,1000\r\n"));
        let mut bad = response; bad.bands[0].frequency_hz = f64::NAN;
        assert!(csv(bad.view()).is_err());
    }
    #[test]
    fn extreme_finite_levels_stay_bounded_and_round_trip() {
        let bands = (0..55).map(|index| FrequencyBand {
            frequency_hz: 32.0 + f64::from(index), left_db: Some(-f64::MAX), right_db: Some(f64::from_bits(1)),
        }).collect();
        let response = FrequencyResponse { sample_rate: 8000.0, resolution_hz: 1000.0, bands };
        let csv = csv(response.view()).unwrap();
        assert!(csv.len() <= MAXIMUM_CSV_BYTES);
        for row in csv.lines().skip(1) {
            let columns = row.split(',').collect::<Vec<_>>();
            assert_eq!(columns[1].parse::<f64>().unwrap(), -f64::MAX);
            assert_eq!(columns[2].parse::<f64>().unwrap().to_bits(), 1);
        }
    }

    #[test]
    fn canonical_response_round_trip_and_refusal() {
        let response = semio_acoustic_simulation::frequency_response::analyze(&[1.0, 0.0], &[0.5, 0.0], 8000.0).unwrap();
        let bytes = encode(0, 7, &response).unwrap();
        assert_eq!(encode_view(0, 7, response.view()).unwrap(), bytes);
        assert_eq!(decode(&bytes).unwrap(), (0, 7, response.clone()));
        let mut bad = bytes; bad[11] = 1; assert!(decode(&bad).is_err());
        let mut bad = bytes; bad[40] |= 4; assert!(decode(&bad).is_err());
        let mut bad = bytes; bad[RESULT_BYTES-1] = 1; assert!(decode(&bad).is_err());
        assert!(encode(8, 0, &response).is_err());
        let mut bad = response.clone(); bad.bands[0].frequency_hz = f64::NAN; assert!(encode(0, 0, &bad).is_err());
        let mut bad = response; bad.bands[0].left_db = Some(f64::INFINITY); assert!(encode(0, 0, &bad).is_err());
    }
}
