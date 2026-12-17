//! 🎬️ `setActiveExample` — loads one of this subset's committed examples into the open document.
//! The shell's navbar example picker and its automatic boot announcement both dispatch this verb, so
//! without it every bitmap playground boot dropped the action on the undeclared-action gate and the
//! picker was inert.
//!
//! 🔀️ An example switch over an authored document is ONE undoable batch of ordinary mutations that turns the open
//! document into the example, so no authored work is ever lost: undo restores it. Only a pristine placeholder
//! document (`BitmapSnapshot::default()`) is replaced by a whole-document LOAD (`Effect::LoadDocument`), which
//! carries no history row because there is nothing to lose. A document that already IS the requested example
//! answers nothing at all, so the boot announcement and a re-selection write no edit (`canUndo=false`).

use crate::schema::snapshot::{BitmapSnapshot};
use crate::BitmapMutation;
use semio_plugin::{ArtifactView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️Payload
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "set-active-example")]
pub struct SetActiveExample {
    pub example_id: String,
}
//#endregion 🔖️Payload

//#region 🔖️Registry
/// 🚪️ The example the editor boots on — the id an empty `exampleId` argument means.
pub const BITMAP_EXAMPLE_BOOT_ID: &str = crate::examples::rooms_16::ID;

/// 📚️ The committed snapshot behind one example id. An unknown id answers `None`, which the handler
/// turns into a no-op rather than a fault: the picker is a navigation affordance, not a destructive
/// verb.
pub fn example_snapshot(example_id: &str) -> Option<BitmapSnapshot> {
    match example_id {
        crate::examples::rooms_16::ID => Some(crate::examples::rooms_16::snapshot()),
        crate::examples::flowers_24::ID => Some(crate::examples::flowers_24::snapshot()),
        _ => None,
    }
}
//#endregion 🔖️Registry

//#region 🔖️Handler
/// 🗃️ The whole-document load a pristine placeholder answers with: a freshly packed snapshot and an edit-free op log. It is NOT an
/// edit, so no mutation row, no diff and no history row exists for it.
pub fn load_document_effect(document: &BitmapSnapshot) -> semio_framework::kernel::Effect {
    let pack = <BitmapSnapshot as pack::snapshot::ArtifactPack>::encode_pack(document);
    let spr = ::semio_framework_async::poll::resolve_ready(store::os_store::text_format::empty_document_spr("wfc-bitmap", crate::WFC_BITMAP_DOCUMENT_SCHEMA));
    semio_framework::kernel::Effect::LoadDocument { pack, spr }
}

/// 🔀️ The ordered mutations that turn `current` into `target` without any destructive step: pins are released first,
/// palette colours are recoloured and appended before pixels are written, surplus colours leave after their pixels
/// did, and the target pins arrive last, once output and palette fit.
pub fn transition_operations(current: &BitmapSnapshot, target: &BitmapSnapshot) -> Vec<BitmapMutation> {
    use crate::mutations::{add_palette_color, change_model, change_palette_color, change_seed, change_solver, remove_palette_color, resize_input, resize_output, restore_pins, set_input_pixels};
    let mut operations = Vec::new();
    if !current.pinned.is_empty() {
        operations.push(restore_pins(Vec::new()));
    }
    let (held, wanted) = (current.input.palette.len(), target.input.palette.len());
    for index in 0..held.min(wanted) {
        if current.input.palette[index] != target.input.palette[index] {
            operations.push(change_palette_color(index, target.input.palette[index]));
        }
    }
    for index in held..wanted {
        operations.push(add_palette_color(index, target.input.palette[index]));
    }
    if (current.input.width, current.input.height) != (target.input.width, target.input.height) {
        operations.push(resize_input(target.input.width, target.input.height));
    }
    let resized = crate::schema::snapshot::resized_buffer(&current.input.pixels, current.input.width, current.input.height, target.input.width, target.input.height);
    if resized != target.input.pixels {
        operations.push(set_input_pixels(0, 0, target.input.width, target.input.height, target.input.pixels.clone()));
    }
    for index in (wanted..held).rev() {
        operations.push(remove_palette_color(index));
    }
    if current.output != target.output {
        operations.push(resize_output(target.output.width, target.output.height, target.output.periodic));
    }
    if current.model != target.model {
        operations.push(change_model(target.model.pattern_size, target.model.symmetry, target.model.periodic_input, target.model.ground));
    }
    if current.seed != target.seed {
        operations.push(change_seed(target.seed));
    }
    if current.solver != target.solver {
        operations.push(change_solver(target.solver.clone()));
    }
    if !target.pinned.is_empty() {
        operations.push(restore_pins(target.pinned.clone()));
    }
    operations
}

/// 🎬️ Opens the named example: an unknown id or the already-open example answers nothing; a pristine placeholder is
/// replaced by a load; any other document is carried to the example by one undoable batch.
pub fn handle(payload: &SetActiveExample, doc: &ArtifactView<'_, BitmapSnapshot>) -> Result<Emit<BitmapMutation>, Fault> {
    let example_id = match payload.example_id.trim() {
        "" => BITMAP_EXAMPLE_BOOT_ID,
        id => id,
    };
    Ok(match example_snapshot(example_id) {
        Some(next) if &next == doc.snapshot => Emit::default(),
        Some(next) if doc.snapshot == &BitmapSnapshot::default() => Emit::effect(load_document_effect(&next)),
        Some(next) => Emit::mutations(transition_operations(doc.snapshot, &next)),
        None => Emit::default(),
    })
}
//#endregion 🔖️Handler

//#region 🧪️Tests

//#endregion 🧪️Tests
