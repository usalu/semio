const B64_TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/📡️data-uri/🦀️.rs"]
mod data_uri;

fn main() {
    let mut args = std::env::args().skip(1);
    let mut verified = 0;
    while let Some(uri) = args.next() {
        let cap = args.next().unwrap().parse().unwrap();
        let wanted = args.next().unwrap();
        assert_eq!(data_uri::is_valid_data_uri(&uri), wanted != "invalid", "{}", uri);
        let outcome = data_uri::decode_data_uri_at_most(&uri, cap);
        let got = match outcome {
            Ok(Some(bytes)) => bytes.iter().map(|byte| format!("{byte:02x}")).collect::<String>(),
            Ok(None) => "invalid".into(),
            Err(data_uri::DataUriLimitError::ExceedsLimit) => "over".into(),
            Err(error) => panic!("{error:?}"),
        };
        assert_eq!(got, wanted, "{}", uri);
        verified += 1;
    }
    assert!(verified > 0);
    println!("Actual Rust decoder matched {verified} inline resource budgets");
}
