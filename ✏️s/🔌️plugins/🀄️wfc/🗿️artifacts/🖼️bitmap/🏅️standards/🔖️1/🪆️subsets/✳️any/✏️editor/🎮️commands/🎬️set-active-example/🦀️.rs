//! 🎬️ `setActiveExample` — loads one of this subset's committed examples into the open document.
//! The shell's navbar example picker and its automatic boot announcement both dispatch this verb, so
//! without it every bitmap playground boot dropped the action on the undeclared-action gate and the
//! picker was inert.
//!
//! 🔀️ An example switch is ONE undoable batch of ordinary mutations that turns the open document, whatever it holds, into
//! the example: one undo step brings it back, the untouched default document included. A document that already IS the
//! requested example answers nothing at all, so the boot announcement and a re-selection write no edit (`canUndo=false`).

use crate::schema::snapshot::{BitmapPixel, BitmapSnapshot};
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
/// 🔀️ The ordered mutations that turn `current` into `target` without any destructive step: pins are released first,
/// palette colours are recoloured and appended before pixels are written, surplus colours leave after their pixels
/// did, and the target pins arrive last, once output and palette fit.
pub fn transition_operations(current: &BitmapSnapshot, target: &BitmapSnapshot) -> Vec<BitmapMutation> {
    use crate::mutations::restore_pins::RestorePins;
    use crate::mutations::restrict_pixels::RestrictPixels;
    use crate::schema::snapshot::restricted_colors;
    use crate::mutations::{add_palette_color, change_model, change_palette_color, change_seed, change_solver, remove_palette_color, resize_input, resize_output, restore_pins, restrict_pixels, set_input_pixels};
    let mut operations = Vec::new();
    let restricted_cells = |document: &BitmapSnapshot| document.restricted.iter().map(|row| (row.y, row.x)).collect::<std::collections::BTreeSet<_>>().into_iter().map(|(y, x)| BitmapPixel { x, y }).collect::<Vec<_>>();
    if !current.restricted.is_empty() {
        operations.extend(RestrictPixels::of(restricted_cells(current).iter().map(|cell| (cell.x, cell.y, &[][..]))).map(restrict_pixels));
    }
    if !current.pinned.is_empty() {
        operations.extend(RestorePins::of(&current.pinned.iter().map(|pin| (pin.x, pin.y, None)).collect::<Vec<_>>()).map(restore_pins));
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
        operations.extend(RestorePins::of(&target.pinned.iter().map(|pin| (pin.x, pin.y, Some(pin.color))).collect::<Vec<_>>()).map(restore_pins));
    }
    if !target.restricted.is_empty() {
        let held: Vec<(BitmapPixel, Vec<u32>)> = restricted_cells(target).into_iter().map(|cell| (cell, restricted_colors(&target.restricted, cell.x, cell.y).collect())).collect();
        operations.extend(RestrictPixels::of(held.iter().map(|(cell, colors)| (cell.x, cell.y, colors.as_slice()))).map(restrict_pixels));
    }
    operations
}

/// 🎬️ Opens the named example: an unknown id or the already-open example answers nothing; any other document is carried
/// to the example by one undoable batch.
pub fn handle(payload: &SetActiveExample, doc: &ArtifactView<'_, BitmapSnapshot>) -> Result<Emit<BitmapMutation>, Fault> {
    let example_id = match payload.example_id.trim() {
        "" => BITMAP_EXAMPLE_BOOT_ID,
        id => id,
    };
    Ok(match example_snapshot(example_id) {
        Some(next) if &next == doc.snapshot => Emit::default(),
        Some(next) => Emit::mutations(transition_operations(doc.snapshot, &next)),
        None => Emit::default(),
    })
}
//#endregion 🔖️Handler

//#region 🧪️Tests

//#endregion 🧪️Tests
