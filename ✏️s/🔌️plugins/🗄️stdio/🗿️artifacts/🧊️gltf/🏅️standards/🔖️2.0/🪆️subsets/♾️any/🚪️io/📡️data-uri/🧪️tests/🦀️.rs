//! 🧪️ URI layout is invariant under turn boundaries and reads only the original header.
use semio_s_artifact_stdio_gltf_model_snapshot::standards::v2_0::subsets::any::io::data_uri::*;

#[test]
fn uri_header_scan_matches_the_neutral_corpus() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("header.json")).unwrap();
    for row in corpus.as_array().unwrap() {
        let wire = format!("{}{}{}", row["header"].as_str().unwrap(),
            row["repeat"].as_str().unwrap_or("").repeat(row["count"].as_u64().unwrap_or(0) as usize),
            row["tail"].as_str().unwrap());
        if let Some(hex) = row["decodedHex"].as_str() {
            let bytes: Vec<_> = (0..hex.len()).step_by(2)
                .map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap()).collect();
            assert!(is_valid_data_uri(&wire));
            let limit = bytes.len();
            assert_eq!(decode_data_uri_at_most(&wire, limit), Ok(Some(bytes)));
            if let Some(short) = limit.checked_sub(1) {
                assert_eq!(decode_data_uri_at_most(&wire, short), Err(DataUriLimitError::ExceedsLimit));
            }
        }
        for budget in [1, 2, 7, 17, 4096] {
            let state = DataUriHeader::start(&wire);
            if row["error"] == "wrongScheme" {
                assert!(matches!(state, Err(DataUriError::WrongScheme)));
                continue;
            }
            let mut cursor = state.unwrap();
            let foreign = wire.clone();
            assert!(matches!(cursor.advance(&foreign, budget).result, Err(DataUriError::SourceChanged)));
            let mut turns = 0;
            let layout = loop {
                turns += 1;
                assert!(turns <= wire.len() + 1, "glTF URI header did not settle");
                let step = cursor.advance(&wire, budget);
                assert!(step.scanned <= budget);
                match step.result {
                    Ok(Some(layout)) => break Some(layout),
                    Ok(None) => {}
                    Err(DataUriError::MissingSeparator) => break None,
                    Err(error) => panic!("unexpected URI error {error:?}"),
                }
            };
            if row["error"] == "missingSeparator" {
                assert!(layout.is_none());
            } else {
                let layout = layout.unwrap();
                assert_eq!(&wire[layout.payload_start..], row["payload"].as_str().unwrap());
                assert_eq!(layout.encoding, if row["encoding"] == "base64" { DataUriEncoding::Base64 } else { DataUriEncoding::Percent });
            }
        }
    }
}
