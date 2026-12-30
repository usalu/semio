//! ↩️ Inverse for `change-fire-enclosing-area`.
use crate::change_fire_enclosing_area::ChangeFireEnclosingArea;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;
pub fn inverse<Op>(_payload: &ChangeFireEnclosingArea, base: &En1991Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<ChangeFireEnclosingArea> {
    Ok((|| {
    vec![Op::from(ChangeFireEnclosingArea { new_fire_enclosing_area: base.fire_enclosing_area })]

    })())
}
