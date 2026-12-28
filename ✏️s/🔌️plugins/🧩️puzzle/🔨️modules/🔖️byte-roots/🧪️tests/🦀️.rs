//! 🧪️ Canonical root fixture and budget checks.

use super::collect;

#[test]
fn canonical_byte_roots_match_shared_cases() {
    let fixture = semio_framework_pack_json::parse(include_str!("../🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let urls = case["urls"].as_array().unwrap().iter().map(|value| value.as_str().unwrap());
        let empty = semio_os_kernel::ByteReference { root: [0; 32], byte_size: 0 };
        let mut output = [empty; 8];
        let actual = collect(urls, &mut output, &mut |_| true);
        if case["roots"].is_null() { assert!(actual.is_none()); continue; }
        let expected = case["roots"].as_array().unwrap();
        assert_eq!(actual, Some(expected.len()));
        for (reference, row) in output.iter().zip(expected) {
            let line = semio_os_kernel::StoredReference::line(&[(*reference).into()]).unwrap();
            assert_eq!(line, format!("{}:{}b", row[0].as_str().unwrap(), row[1].as_u64().unwrap()));
        }
    }
}

#[test]
fn unfunded_and_unbounded_enumerations_refuse() {
    let empty = semio_os_kernel::ByteReference { root: [0; 32], byte_size: 0 };
    let mut output = [empty; 1];
    assert!(collect([""], &mut output, &mut |_| false).is_none());
    assert!(collect(std::iter::repeat_n("", 1025), &mut output, &mut |_| true).is_none());
    let url = format!("semio-blob:{}:1b", "a".repeat(64));
    assert!(collect([url.as_str(), url.as_str()], &mut output, &mut |_| true).is_none());
}
