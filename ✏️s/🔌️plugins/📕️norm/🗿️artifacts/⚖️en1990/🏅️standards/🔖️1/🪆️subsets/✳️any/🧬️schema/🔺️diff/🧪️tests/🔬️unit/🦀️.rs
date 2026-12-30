//! 🧮️ En1990 diff algebra: `inverse` and `absorb` hold their laws over scalars, keyed rows and ordered effect rows, and a row edit always states its value.

use crate::*;
use protocol::os_spr::protocol_laws::{assert_diff_algebra_inverse_law, assert_mutation_diff_absorb_law};
use semio_framework_value::{DslValue, FromValue, ToValue};

fn base() -> En1990Snapshot {
    En1990Snapshot::example(AnnexChoice::De)
}

fn scaled(base: &En1990Snapshot, index: usize) -> MemberEffect {
    MemberEffect { influence: base.effects[index].influence + 1.0, ..base.effects[index].clone() }
}

fn first(base: &En1990Snapshot) -> En1990Diff {
    En1990Diff {
        annex: Some(AnnexChoice::En),
        consequence_class: Some(3),
        permanents: En1990PermanentDelta::removal(&base.permanents, 0),
        effects: vec![En1990EffectEdit::remove(4, String::new()), En1990EffectEdit::replace(0, String::new(), scaled(base, 0)), En1990EffectEdit::insert(1, scaled(base, 1))],
        ..Default::default()
    }
}

fn second(base: &En1990Snapshot) -> En1990Diff {
    En1990Diff {
        consequence_class: Some(1),
        variables: En1990VariableDelta::removal(&base.variables, 0),
        effects: vec![En1990EffectEdit::remove(1, String::new()), En1990EffectEdit::replace(0, String::new(), scaled(base, 2))],
        ..Default::default()
    }
}

#[semio_framework_async_macros::async_test]
async fn the_inverse_of_a_diff_restores_the_base() {
    let base = base();
    for diff in [first(&base), second(&base)] {
        assert_diff_algebra_inverse_law(&base, &diff).await;
    }
}

#[semio_framework_async_macros::async_test]
async fn absorbing_two_diffs_equals_applying_them_in_sequence() {
    let base = base();
    assert_mutation_diff_absorb_law(&base, first(&base), second(&base)).await;
}

#[test]
fn an_effect_edit_without_its_value_is_refused_and_null_removes_the_row() {
    let member = |value: Option<DslValue>| {
        let entries = [("op", En1990RowOp::Remove.to_value()), ("index", 0u32.to_value()), ("id", String::new().to_value())];
        DslValue::object(entries.into_iter().chain(value.map(|value| ("value", value))).map(|(key, value)| (key.to_string(), value)))
    };
    let error = En1990EffectEdit::from_value(member(None)).expect_err("the schema requires the value").to_string();
    assert!(error.contains("value"), "{error}");
    assert_eq!(En1990EffectEdit::from_value(member(Some(DslValue::Null))).expect("null is a value"), En1990EffectEdit::remove(0, String::new()));
}
