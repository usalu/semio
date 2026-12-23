//! ↩️ `reorder-step` — undo reorders back in front of the BASE-state neighbour; missing id ⇒ `Vec::new()`.

use crate::standards::v1::subsets::any::schema::mutations::reorder_step::mutation::ReorderStep;
use crate::{forms_steps, FormsSnapshot};

//#region 🔖️Inverse
pub fn inverse_reorder_step<Op>(payload: &ReorderStep, base: &FormsSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::reorder_step::mutation::ReorderStep>,
{
    Ok((|| {
    let steps = forms_steps(base);
    match steps.iter().position(|step| step.id == payload.id) {
        Some(index) => vec![Op::from(ReorderStep { id: payload.id.clone(), before_id: steps.get(index + 1).map(|step| step.id.clone()) })],
        None => Vec::new(),
    }

    })())
}
//#endregion 🔖️Inverse
