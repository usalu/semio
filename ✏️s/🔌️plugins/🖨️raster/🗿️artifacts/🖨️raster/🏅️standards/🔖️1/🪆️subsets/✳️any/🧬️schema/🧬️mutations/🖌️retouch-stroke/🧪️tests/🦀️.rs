//! 🖌️ `retouch-stroke` laws: clone, heal, smudge, dodge and burn paint the bytes `sharp` judged, undo, and a locked layer refuses.

#[test]
fn the_committed_retouch_cases_apply_undo_and_refuse() {
    crate::run_pixel_cases(include_str!("🔣️.json"));
}
