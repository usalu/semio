//! ✏️ Pencil laws: a hardness 1 stroke writes the hard edged bytes `sharp` judged, undoes, and a locked layer refuses.

#[test]
fn the_committed_pencil_cases_apply_undo_and_refuse() {
    crate::run_pixel_cases(include_str!("🔣️.json"));
}
