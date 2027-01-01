//! 🧪️ Original recipient output survives a short close turn and returns through its own cursor.
use super::*;
use semio_plugin::artifact_app_laws::OriginalWorkFixture;

#[test]
fn short_grant_keeps_packet_and_text_until_original_retirement() {
    let mut caller = OriginalWorkFixture::new();
    let grant = OriginalWorkFixture::stock();
    let short = semio_framework_value::RetainedCloneGrant { maximum_copy_bytes: 0, ..grant };
    let (mut work, mut validator, mut candidate, mut read, mut owner) = (None, None, None, None, None);
    let mut text = UiText::try_from_str("private thumbnail");
    let mut effects = Some(vec![Effect::CancelJob { job: 17 }]);
    let mut retirement = RecipientRetirement::default();
    let mut slots = RecipientRetirementSlots {
        work: &mut work, validator: &mut validator, candidate: &mut candidate, text: &mut text,
        effects: &mut effects, read: &mut read, owner: &mut owner,
    };

    assert!(!caller.turn(short, |cx| retirement.step(&mut slots, cx)).unwrap());
    assert!(slots.text.is_some() && slots.effects.is_some());
    for _ in 0..10_000 {
        if caller.turn(grant, |cx| retirement.step(&mut slots, cx)).unwrap() { break; }
    }
    assert!(retirement.terminal_is_empty(&slots));
    caller.finish();
}
