use super::{read_request, Refusal};
use serde_json::Value;

#[test]
fn shared_cargo_launcher_requests() {
    let corpus: Value = serde_json::from_str(include_str!("../../🧪️tests/🔣️.json")).unwrap();
    for row in corpus["arguments"].as_array().unwrap() {
        let args = row["argv"].as_array().unwrap().iter().map(|word| word.as_str().unwrap()).collect::<Vec<_>>();
        let admission = read_request(&args, row["environment"]["SEMIO_BUILD_MODE"].as_str());
        if row["request"].is_null() {
            assert!(admission.is_err(), "{}", row["name"]);
        } else {
            assert_eq!(admission.unwrap().json(), row["request"], "{}", row["name"]);
        }
    }
}

#[test]
fn preserves_the_literal_cargo_tail_and_transport_bounds() {
    let mut args = vec!["--store=shared", "--configuration=prototype", "--", "run", "--", "--lang=de", "mit Leerzeichen", "🔧"];
    let result = read_request(&args, None).unwrap();
    assert_eq!(result.cargo, &args[3..]);
    let unicode = "🔧".repeat(2049);
    args.push(&unicode);
    assert_eq!(read_request(&args, None), Err(Refusal::ArgumentBounds));
    args.pop();
    args.push("");
    assert_eq!(read_request(&args, None), Err(Refusal::InvalidRequest));
}
