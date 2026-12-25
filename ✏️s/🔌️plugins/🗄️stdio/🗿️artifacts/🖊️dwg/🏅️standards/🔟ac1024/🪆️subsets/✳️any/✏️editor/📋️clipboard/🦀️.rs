//! 📋️ Copy, cut and paste of drawing objects through the framework clipboard.

use crate::viewer::dwg_ac1024::canvas;
use semio_plugin::kernel::{ClipboardError, ClipboardFragment, PasteAnchor, PastePlacement};
use semio_plugin::{MediaClass, MediaForm, MediaType};
use semio_s_artifact_stdio_dwg_edits::{copy_to_clipboard, erase_entities, paste_clipboard, DwgEditSpace};
use semio_s_artifact_stdio_dwg_mutations::standards::v_ac1024::subsets::any::schema::mutations::DwgMutation;
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::schema::snapshot::DwgSnapshot;
use semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObjectBody;
use semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgTableRecordBody;
use std::collections::HashSet;

const SCHEMA: &str = "stdio.dwg.clipboard.objects";

/// 🏷️ The clipboard media type of drawing objects.
pub fn media_type() -> MediaType {
    MediaType { class: MediaClass::Text, form: MediaForm::Document }
}

fn refused(reason: impl std::fmt::Display) -> ClipboardError {
    ClipboardError::ParseFailed(reason.to_string())
}

fn handles(snapshot: &DwgSnapshot, ids: &[String]) -> Result<Vec<u64>, ClipboardError> {
    let named: Vec<u64> = ids.iter().filter_map(|id| id.parse().ok()).collect();
    let mut wanted: HashSet<u64> = named.iter().copied().collect();
    let held: HashSet<u64> = snapshot.drawing.objects.iter().filter_map(|object| wanted.take(&object.handle)).collect();
    let handles: Vec<u64> = named.into_iter().filter(|handle| held.contains(handle)).collect();
    if handles.is_empty() { Err(ClipboardError::EmptySelection) } else { Ok(handles) }
}

/// 📤️ The selection as a fragment whose base is the lower left corner of what it draws.
pub fn copy(snapshot: &DwgSnapshot, ids: &[String], source: &str) -> Result<ClipboardFragment, ClipboardError> {
    let handles = handles(snapshot, ids)?;
    let owner = snapshot.drawing.objects.iter().find(|object| handles.contains(&object.handle)).and_then(|object| object.owner_handle).unwrap_or(0);
    let base = canvas::scene(snapshot, owner).bounds_of(&handles).map_or([0.0, 0.0], |bounds| [bounds[0], bounds[1]]);
    let text = copy_to_clipboard(&snapshot.drawing, &snapshot.header, &handles, base).map_err(refused)?;
    Ok(ClipboardFragment { schema: SCHEMA.into(), media_type: media_type(), pack_bytes: Some(text.clone().into_bytes()), dsl_text: text, source_app: source.into(), label: "DWG".into() })
}

/// ✂️ The mutations removing the cut selection; objects on locked layers stay.
pub fn cut(snapshot: &DwgSnapshot, ids: &[String]) -> Result<Vec<DwgMutation>, ClipboardError> {
    let locked: HashSet<u64> = snapshot.drawing.objects.iter().filter(|object| matches!(object.body.as_ref(), Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::Layer(layer))) if layer.locked)).map(|object| object.handle).collect();
    let mut handles = handles(snapshot, ids)?;
    let held: HashSet<u64> = snapshot.drawing.objects.iter().filter_map(|object| match object.body.as_ref()? {
        DwgLogicalObjectBody::Entity(body) if locked.contains(&body.common().layer_handle) => Some(object.handle),
        _ => None,
    }).collect();
    if handles.iter().any(|handle| !held.contains(handle)) { handles.retain(|handle| !held.contains(handle)); }
    erase_entities(&snapshot.drawing, &snapshot.header, &handles).map(|edit| edit.mutations).map_err(refused)
}

/// 🎯️ Carries the space to [`paste`] into as the third coordinate of the placement, the owning block record; `0` is model space.
/// The `shown` space decides (`0` model, else a layout handle); before any space was ever chosen, the selection's owner. A
/// placement without a position pastes to the original coordinates.
pub fn place(snapshot: &DwgSnapshot, ids: &[String], shown: Option<u64>, placement: PastePlacement) -> PastePlacement {
    let object = |handle: u64| snapshot.drawing.objects.iter().find(|object| object.handle == handle);
    let owner = match shown {
        Some(layout) => object(layout).and_then(|object| match object.body.as_ref() {
            Some(DwgLogicalObjectBody::Layout(layout)) => Some(layout.block_header_handle),
            _ => None,
        }),
        None => ids.iter().find_map(|id| id.parse::<u64>().ok()).and_then(object).and_then(|object| object.owner_handle),
    };
    let anchor = match (placement.position, placement.anchor) {
        (None, _) => PasteAnchor::Original,
        (Some(_), PasteAnchor::Original) => PasteAnchor::BottomLeft,
        (Some(_), anchor) => anchor,
    };
    let [x, y, _] = placement.position.unwrap_or_default();
    PastePlacement { anchor, position: Some([x, y, owner.map_or(0.0, |owner| owner as f64)]) }
}

/// 📍️ The base point a fragment was copied with.
fn base_of(text: &str) -> Option<[f64; 2]> {
    let parsed = semio_framework_pack_json::parse(text, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()?;
    let value = semio_framework_pack_json::to_dsl_value(&parsed);
    let base = value.get("base")?.as_array()?;
    Some([base.first()?.as_f64()?, base.get(1)?.as_f64()?])
}

/// 📥️ The mutations adding a fragment into the space [`place`] chose: at its original coordinates, or with its base on the
/// canvas point the placement names (where a fragment was dropped).
pub fn paste(snapshot: &DwgSnapshot, fragment: &ClipboardFragment, placement: &PastePlacement) -> Result<Vec<DwgMutation>, ClipboardError> {
    if fragment.schema != SCHEMA { return Err(ClipboardError::IncompatibleMediaType(fragment.media_type)); }
    let [x, y, owner] = placement.position.unwrap_or_default();
    let space = if owner > 0.0 { DwgEditSpace::Block(owner as u64) } else { DwgEditSpace::Model };
    let at = if matches!(placement.anchor, PasteAnchor::Original) {
        base_of(&fragment.dsl_text).ok_or_else(|| refused("the fragment has no base point"))?
    } else {
        canvas::to_world(canvas::scene(snapshot, owner as u64).origin(), [x, y])
    };
    paste_clipboard(&snapshot.drawing, &snapshot.header, &fragment.dsl_text, space, at).map(|edit| edit.mutations).map_err(refused)
}
