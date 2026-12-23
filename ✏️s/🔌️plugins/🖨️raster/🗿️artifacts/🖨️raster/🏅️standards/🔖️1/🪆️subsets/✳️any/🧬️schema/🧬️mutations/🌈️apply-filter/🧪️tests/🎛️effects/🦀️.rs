//! 🎛️ Destructive effect filter laws: every adjustment filter writes the bytes `sharp` judged within its selection and undoes.

#[test]
fn the_committed_effect_filter_cases_apply_undo_and_refuse() {
    crate::run_pixel_cases(include_str!("🔣️.json"));
}
