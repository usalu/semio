//! 🧪️ `setActiveExample` — an example switch is one undoable mutation batch (a load only for a pristine placeholder), and nothing at all
//! when the document already IS the requested example.

use crate::schema::snapshot::BitmapSnapshot;
use crate::mutations::inverse_bitmap_mutation;
use crate::BitmapMutation;
use semio_plugin::{ArtifactView, Emit};
use crate::editor::bitmap::commands::set_active_example::*;
use semio_plugin::HistoryView;

fn answer(current: &BitmapSnapshot, example_id: &str) -> Emit<BitmapMutation> {
    handle(&SetActiveExample { example_id: example_id.into() }, &ArtifactView::new(current, &HistoryView::empty())).expect("the handler never faults")
}

#[test]
fn re_selecting_the_document_s_own_example_answers_nothing() {
    let rooms = crate::examples::rooms_16::snapshot();
    let emit = answer(&rooms, crate::examples::rooms_16::ID);
    assert!(emit.artifact_mutations.is_empty() && emit.effects.is_empty(), "the boot announcement must not journal a phantom edit");
    let flowers = crate::examples::flowers_24::snapshot();
    let emit = answer(&flowers, crate::examples::flowers_24::ID);
    assert!(emit.artifact_mutations.is_empty() && emit.effects.is_empty());
}

#[test]
fn switching_between_the_two_examples_is_one_undoable_mutation_batch_and_never_a_load() {
    let rooms = crate::examples::rooms_16::snapshot();
    let flowers = crate::examples::flowers_24::snapshot();
    for (current, target, id) in [(&rooms, &flowers, crate::examples::flowers_24::ID), (&flowers, &rooms, crate::examples::rooms_16::ID)] {
        let emit = answer(current, id);
        assert!(emit.effects.is_empty(), "{id}: an authored document is never swapped by a load");
        assert!(!emit.artifact_mutations.is_empty(), "{id}: the switch is an edit with a history row");
        let mut state = current.clone();
        for mutation in &emit.artifact_mutations {
            state = vcs::apply_mutation(&state, mutation).unwrap_or_else(|error| panic!("{id}: the switch applies: {error}")).0;
        }
        assert_eq!(&state, target, "{id}: the batch reproduces the example exactly");
    }
}

#[test]
fn a_switch_keeps_authored_pins_and_pixels_recoverable_through_the_inverse() {
    let mut authored = crate::examples::rooms_16::snapshot();
    authored.pinned = vec![crate::schema::snapshot::BitmapPinnedPixel { x: 1, y: 1, color: 0 }];
    authored.input.pixels[0] = ((usize::from(authored.input.pixels[0]) + 1) % authored.input.palette.len()) as u8;
    let emit = answer(&authored, crate::examples::flowers_24::ID);
    let mut state = authored.clone();
    let mut inverses = Vec::new();
    for mutation in &emit.artifact_mutations {
        inverses.push(inverse_bitmap_mutation(&state, mutation).expect("every step has an inverse"));
        state = vcs::apply_mutation(&state, mutation).expect("the step applies").0;
    }
    assert_eq!(state, crate::examples::flowers_24::snapshot());
    for step in inverses.into_iter().rev() {
        for mutation in step {
            state = vcs::apply_mutation(&state, &mutation).expect("the inverse applies").0;
        }
    }
    assert_eq!(state, authored, "undo restores the authored document byte for byte");
}

#[test]
fn a_pristine_placeholder_is_replaced_by_one_load_document_effect() {
    let emit = answer(&BitmapSnapshot::default(), crate::examples::rooms_16::ID);
    assert!(emit.artifact_mutations.is_empty());
    assert!(matches!(emit.effects.as_slice(), [semio_framework::kernel::Effect::LoadDocument { .. }]));
}

#[test]
fn an_unknown_example_id_is_a_no_op_rather_than_a_fault() {
    assert!(example_snapshot("no-such-example").is_none());
    assert_eq!(BITMAP_EXAMPLE_BOOT_ID, crate::examples::rooms_16::ID);
    let emit = answer(&crate::examples::rooms_16::snapshot(), "no-such-example");
    assert!(emit.artifact_mutations.is_empty() && emit.effects.is_empty());
}
