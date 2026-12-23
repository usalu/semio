use super::*;

#[test]
fn every_fault_has_a_distinct_code_and_both_languages() {
    let notices = lowpoly_fault_notices();
    assert_eq!(notices.len(), LowpolyFaultKind::ALL.len());
    let mut codes: Vec<_> = notices.iter().map(|(code, _)| *code).collect();
    codes.sort_unstable();
    codes.dedup();
    assert_eq!(codes.len(), notices.len());
    for kind in LowpolyFaultKind::ALL {
        let (en, de) = kind.text();
        assert!(kind.code().starts_with("lowpoly.") && kind.code().split('.').count() == 3, "{}", kind.code());
        assert!(!en.is_empty() && !de.is_empty() && en != de, "{}", kind.code());
        assert_eq!(kind.fault("detail").code.as_str(), kind.code());
    }
}
