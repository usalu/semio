//! 🧪️ Exact original mutation and diff lexeme comparison under bounded Work.

#[path = "🦀️.rs"]
mod journal;

use journal::{source_bank::Bank, turn};
use semio_framework_value::{RetainedCloneProgress, native_decoding::{NativeDecodeControl, NativeDecodeRetirementRecipient}};
use semio_framework_value_clone_source_testing::FixtureSource;
use semio_s_artifact_stdio_xlsx_base_numeric_batch::lexeme::{NumericLexemeMatch, NumericLexemeProof, NumericLexemeSource};

#[derive(Clone, semio_framework_value::RetireOwned)]
struct Source { value: String }
unsafe impl NumericLexemeSource for Source {
    fn numeric_lexeme(&self, index: usize) -> Option<&str> { (index == 0).then_some(self.value.as_str()) }
}

#[test]
fn original_mutation_diff_lexemes_compare_exactly_in_bounded_cuts() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("lexeme.json")).unwrap();
    let stock = serde_json::json!({"items": 1000000, "copyBytes": 1 << 26, "capacityBytes": 1 << 26, "releaseBytes": 1 << 26, "depth": 128, "fuel": 1 << 24});
    let mut bank = Bank::from_stock(&stock, false);
    let mut foreign = Bank::from_stock(&stock, false);
    let mut observer = |_| true;
    let mut recipient = NativeDecodeRetirementRecipient::new();
    let mut native = NativeDecodeControl::new(1 << 24, &mut observer);
    native.install_retirement_recipient(&mut recipient).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mutation = FixtureSource::from_owner(Source { value: case["mutation"].as_str().unwrap().into() });
        let diff = FixtureSource::from_owner(Source { value: case["diff"].as_str().unwrap().into() });
        let replacement = FixtureSource::from_owner(Source { value: case["diff"].as_str().unwrap().into() });
        let mut matcher = None;
        let short = turn(&mut bank, &mut native, NumericLexemeMatch::receive_demand(), 1, |effect| NumericLexemeMatch::receive(mutation.borrow(), 0, diff.borrow(), 0, &mut matcher, effect).result.map(Option::unwrap_or_default));
        assert_eq!(short, RetainedCloneProgress::default());
        assert!(matcher.is_none());
        turn(&mut bank, &mut native, NumericLexemeMatch::receive_demand(), 2, |effect| NumericLexemeMatch::receive(mutation.borrow(), 0, diff.borrow(), 0, &mut matcher, effect).result.map(Option::unwrap_or_default));
        let mut refused = false;
        turn(&mut foreign, &mut native, NumericLexemeMatch::advance_demand(), 3, |effect| {
            refused = matcher.as_mut().unwrap().advance(mutation.borrow(), diff.borrow(), 2, effect).result.is_err();
            Ok(RetainedCloneProgress::default())
        });
        assert!(refused);
        let mut replaced = false;
        turn(&mut bank, &mut native, NumericLexemeMatch::advance_demand(), 3, |effect| {
            replaced = matcher.as_mut().unwrap().advance(mutation.borrow(), replacement.borrow(), 2, effect).result.is_err();
            Ok(RetainedCloneProgress::default())
        });
        assert!(replaced);
        for _ in 0..400 {
            if matcher.as_ref().unwrap().is_complete() { break; }
            turn(&mut bank, &mut native, NumericLexemeMatch::advance_demand(), 3, |effect| matcher.as_mut().unwrap().advance(mutation.borrow(), diff.borrow(), 2, effect).result.map(Option::unwrap_or_default));
        }
        let mut result = None;
        let mut refused_result = false;
        turn(&mut bank, &mut native, NumericLexemeMatch::result_demand(), 1, |effect| {
            refused_result = matcher.as_ref().unwrap().transfer_result(mutation.borrow(), replacement.borrow(), &mut result, effect).result.is_err();
            Ok(RetainedCloneProgress::default())
        });
        assert!(refused_result && result.is_none());
        turn(&mut bank, &mut native, NumericLexemeMatch::result_demand(), 1, |effect| matcher.as_ref().unwrap().transfer_result(mutation.borrow(), diff.borrow(), &mut result, effect).result.map(Option::unwrap_or_default));
        let proof = result.as_ref().unwrap();
        let mut matched = None;
        let mut wrong_proof = false;
        turn(&mut bank, &mut native, NumericLexemeProof::check_demand(), 1, |effect| {
            wrong_proof = proof.check(mutation.borrow(), 0, replacement.borrow(), 0, &mut matched, effect).result.is_err();
            Ok(RetainedCloneProgress::default())
        });
        assert!(wrong_proof && matched.is_none());
        turn(&mut bank, &mut native, NumericLexemeProof::check_demand(), 1, |effect| proof.check(mutation.borrow(), 0, diff.borrow(), 0, &mut matched, effect).result.map(Option::unwrap_or_default));
        assert_eq!(matched, case["match"].as_bool());
    }
}
