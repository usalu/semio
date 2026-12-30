#[test]
fn find_and_replace_default_full_case_fold() {
    let offsets = |text, query, sensitive| page_hits(0, [("object", text)], query, sensitive).into_iter().map(|hit| hit.offset).collect::<Vec<_>>();
    assert_eq!(offsets("ss ß ẞ", "ß", false), [0, 3, 6]);
    assert_eq!(offsets("ß s S", "s", false), [3, 5]);
    assert_eq!(offsets("ςΣσ", "σ", false), [0, 1, 2]);
    assert_eq!(offsets("oﬃce office", "ffi", false), [1, 8]);
    assert_eq!(offsets("ß SS ẞ", "ß", true), [0]);
    let mut pattern = FindPattern::new("x", false).unwrap();
    assert_eq!(pattern.range_at("ßx", 2), Some(2..3));
    assert_eq!(pattern.replaced_text("ßx", "Q", Some(2), usize::MAX).unwrap().as_deref(), Some("ßQ"));
    assert_eq!(replace_run("ss ß ẞ", "ß", "Q", false, None).as_deref(), Some("Q Q Q"));
    assert_eq!(replace_run("ss ß ẞ", "ß", "Q", false, Some(3)).as_deref(), Some("ss Q ẞ"));
    assert_eq!(replace_run("ß s", "s", "Q", false, None).as_deref(), Some("ß Q"));
}
