use super::*;

#[test]
fn original_formula_storage_moves_after_incremental_prefix_removal() {
    let cases = include_str!("../../../🧪️tests/🧫️fixtures/🧮️array-field-validation/🧾️.tsv");
    for line in cases.lines() {
        let fields: Vec<_> = line.split('\t').collect();
        if matches!(fields[2], "RANGE" | "FORMULA") { continue; }
        let original = fields[1].to_owned();
        let pointer = original.as_ptr();
        let capacity = original.capacity();
        let mut formula = FormulaBytes::from_validated(original);
        while formula.remaining() != 0 {
            let prior = formula.shifted;
            formula.shift(0);
            assert_eq!(formula.shifted, prior);
            formula.shift(1);
            assert_eq!(formula.shifted, prior + 1);
        }
        let normalized = formula.take_complete().unwrap();
        assert_eq!(normalized, fields[3]);
        assert_eq!(normalized.as_ptr(), pointer);
        assert_eq!(normalized.capacity(), capacity);
        assert!(formula.take_complete().is_none());
    }
}

#[test]
fn incomplete_multibyte_formula_keeps_the_original_retirement_allocation() {
    let text = "=😀hello".to_owned();
    let pointer = text.as_ptr();
    let mut formula = FormulaBytes::from_validated(text);
    formula.shift(2);
    assert!(formula.take_complete().is_none());
    assert_eq!(formula.bytes.as_ref().unwrap().as_ptr(), pointer);
    assert_eq!(formula.remaining(), 7);
}

#[test]
#[should_panic(expected = "compaction requires an ASCII prefix")]
fn non_ascii_prefix_is_rejected_before_taking_storage() {
    FormulaBytes::from_validated("😀".to_owned());
}
