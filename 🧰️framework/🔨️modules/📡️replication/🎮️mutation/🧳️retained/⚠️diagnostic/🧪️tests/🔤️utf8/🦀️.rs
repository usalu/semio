use super::utf8::Utf8Check;
use semio_framework_test_fixtures::fixture_text;

#[test]
fn admitted_octets_match_the_neutral_utf8_corpus(){
 let law:serde_json::Value=serde_json::from_str(fixture_text!("../../⚠️diagnostic/🧪️tests/🔤️utf8/🧫️fixtures/🔣️.json")).unwrap();
 for case in law["cases"].as_array().unwrap(){let hex=case["hex"].as_str().unwrap();let mut check=Utf8Check::default();for pair in hex.as_bytes().chunks_exact(2){let digit=|b:u8|match b{b'0'..=b'9'=>b-b'0',b'a'..=b'f'=>b-b'a'+10,_=>panic!("fixture hex")};check.push(digit(pair[0])*16+digit(pair[1]));}assert_eq!(check.complete(),case["valid"].as_bool().unwrap(),"{hex}");}
}
