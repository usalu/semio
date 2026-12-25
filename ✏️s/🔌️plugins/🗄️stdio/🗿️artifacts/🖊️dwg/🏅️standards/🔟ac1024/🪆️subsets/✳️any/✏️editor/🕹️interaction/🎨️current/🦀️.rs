//! 🎨️ The current colour, linetype, lineweight and dimension properties new objects get, and the text override of dimensions.

use crate::editor::dwg_ac1024::interaction::{parse_color, parse_linetype, parse_lineweight, DwgEditorFault};
use crate::editor::dwg_ac1024::session::DwgSession;
use semio_s_artifact_stdio_dwg_edits::{set_visibility, DwgEdit, DwgEditColor, DwgEditFault, DwgEditLinetype, DwgEditLineweight};
use semio_s_artifact_stdio_dwg_mutations::standards::v_ac1024::subsets::any::schema::mutations::DwgMutation;
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::schema::snapshot::DwgSnapshot;
use semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObjectBody;
use semio_s_artifact_stdio_dwg_snapshot_objects_entities::{DwgDimensionEntityCommon, DwgEntityBody, DwgEntityColor, DwgEntityColorKind, DwgEntityReferenceMode};

/// ▬️ Millimetres of the lineweight codes below `29`.
pub const LINEWEIGHTS: [f64; 24] = [0.0, 0.05, 0.09, 0.13, 0.15, 0.18, 0.2, 0.25, 0.3, 0.35, 0.4, 0.5, 0.53, 0.6, 0.7, 0.8, 0.9, 1.0, 1.06, 1.2, 1.4, 1.58, 2.0, 2.11];

/// 📏️ The dimension data of a dimension body.
pub fn dimension(body: &DwgEntityBody) -> Option<&DwgDimensionEntityCommon> {
    Some(match body {
        DwgEntityBody::DimensionLinear(value) => &value.dimension,
        DwgEntityBody::DimensionAligned(value) => &value.dimension,
        DwgEntityBody::DimensionAngular3Point(value) => &value.dimension,
        DwgEntityBody::DimensionAngular2Line(value) => &value.dimension,
        DwgEntityBody::DimensionRadius(value) | DwgEntityBody::DimensionDiameter(value) => &value.dimension,
        DwgEntityBody::DimensionOrdinate(value) => &value.dimension,
        _ => return None,
    })
}

fn dimension_mut(body: &mut DwgEntityBody) -> Option<&mut DwgDimensionEntityCommon> {
    Some(match body {
        DwgEntityBody::DimensionLinear(value) => &mut value.dimension,
        DwgEntityBody::DimensionAligned(value) => &mut value.dimension,
        DwgEntityBody::DimensionAngular3Point(value) => &mut value.dimension,
        DwgEntityBody::DimensionAngular2Line(value) => &mut value.dimension,
        DwgEntityBody::DimensionRadius(value) | DwgEntityBody::DimensionDiameter(value) => &mut value.dimension,
        DwgEntityBody::DimensionOrdinate(value) => &mut value.dimension,
        _ => return None,
    })
}

fn color(color: DwgEditColor) -> DwgEntityColor {
    match color {
        DwgEditColor::ByLayer => DwgEntityColor { kind: DwgEntityColorKind::ByLayer, index: 256, ..Default::default() },
        DwgEditColor::ByBlock => DwgEntityColor { kind: DwgEntityColorKind::ByBlock, index: 0, ..Default::default() },
        DwgEditColor::Aci(index) => DwgEntityColor { kind: DwgEntityColorKind::Index, index: u16::from(index), ..Default::default() },
        DwgEditColor::True(rgb) => DwgEntityColor { kind: DwgEntityColorKind::TrueColor, rgb: 0xc200_0000 | rgb, ..Default::default() },
    }
}

fn lineweight(weight: DwgEditLineweight) -> u8 {
    match weight {
        DwgEditLineweight::ByLayer => 29,
        DwgEditLineweight::ByBlock => 30,
        DwgEditLineweight::Default => 31,
        DwgEditLineweight::Millimetres(value) => (0..LINEWEIGHTS.len()).min_by(|&a, &b| (LINEWEIGHTS[a] - value).abs().total_cmp(&(LINEWEIGHTS[b] - value).abs())).unwrap_or(0) as u8,
    }
}

/// 🖌️ Gives every object `edit` creates the current properties of the session.
pub fn apply(snapshot: &DwgSnapshot, session: &DwgSession, edit: &mut DwgEdit) -> Result<(), DwgEditorFault> {
    let chosen_color = (!session.current_color.is_empty()).then(|| parse_color(&session.current_color)).transpose()?;
    let linetype = (!session.current_linetype.is_empty()).then(|| parse_linetype(&session.current_linetype)).transpose()?;
    let weight = (!session.current_lineweight.is_empty()).then(|| parse_lineweight(&session.current_lineweight)).transpose()?;
    if chosen_color.is_none() && linetype.is_none() && weight.is_none() && session.dimension_style == 0 && session.dimension_text.is_empty() { return Ok(()); }
    let floor = snapshot.header.relations.handle_seed.max(snapshot.drawing.handle_seed());
    for mutation in &mut edit.mutations {
        let DwgMutation::EditObjects(change) = mutation else { continue };
        for put in change.put.iter_mut().filter(|put| put.object.handle >= floor) {
            let Some(DwgLogicalObjectBody::Entity(body)) = put.object.body.as_mut() else { continue };
            let common = body.common_mut();
            if let Some(chosen) = chosen_color { common.color = color(chosen); }
            if let Some(chosen) = linetype {
                (common.linetype, common.linetype_handle) = match chosen {
                    DwgEditLinetype::ByLayer => (DwgEntityReferenceMode::ByLayer, None),
                    DwgEditLinetype::ByBlock => (DwgEntityReferenceMode::ByBlock, None),
                    DwgEditLinetype::Continuous => (DwgEntityReferenceMode::Continuous, None),
                    DwgEditLinetype::Named(handle) => (DwgEntityReferenceMode::Explicit, Some(handle)),
                };
            }
            if let Some(chosen) = weight { common.lineweight = lineweight(chosen); }
            if let Some(dimension) = dimension_mut(body) {
                if session.dimension_style != 0 { dimension.dimension_style_handle = session.dimension_style; }
                if !session.dimension_text.is_empty() { dimension.user_text.clone_from(&session.dimension_text); }
            }
        }
    }
    Ok(())
}

/// ✍️ Sets the text a dimension shows instead of its measurement; empty shows the measurement again.
pub fn override_dimension(snapshot: &DwgSnapshot, handle: u64, text: &str) -> Result<DwgEdit, DwgEditorFault> {
    let mut edit = set_visibility(&snapshot.drawing, &snapshot.header, &[handle], true)?;
    let mut found = false;
    for mutation in &mut edit.mutations {
        let DwgMutation::EditObjects(change) = mutation else { continue };
        for put in change.put.iter_mut().filter(|put| put.object.handle == handle) {
            let Some(DwgLogicalObjectBody::Entity(body)) = put.object.body.as_mut() else { continue };
            let Some(dimension) = dimension_mut(body) else { continue };
            dimension.user_text = text.into();
            dimension.dimension_block_handle = None;
            found = true;
        }
    }
    if found { Ok(edit) } else { Err(DwgEditFault::Unsupported.into()) }
}
