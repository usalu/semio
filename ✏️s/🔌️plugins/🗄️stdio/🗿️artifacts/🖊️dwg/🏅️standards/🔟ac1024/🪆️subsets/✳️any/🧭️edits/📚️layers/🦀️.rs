//! 📚️ Layer table edits; the layer view, the layer records and the layer control stay consistent.

use super::properties::{entity_color, linetype_exists};
use super::*;
use semio_s_artifact_stdio_dwg_snapshot_objects_tables::{DwgComplexColor, DwgComplexColorValue, DwgTableControlEntry, DwgTableRecordCommon};

fn record<'d>(draft: &'d Draft, layer: u64) -> Result<&'d DwgLayerTableRecord, DwgEditFault> {
    layer_record(draft.require(layer)?).ok_or(DwgEditFault::MissingObject)
}

fn change_record(draft: &mut Draft, layer: u64, edit: impl FnOnce(&mut DwgLayerTableRecord)) -> Result<(), DwgEditFault> {
    draft.change(layer, |object| match object.body.as_mut() {
        Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::Layer(record))) => {
            edit(record);
            Ok(())
        }
        _ => Err(DwgEditFault::MissingObject),
    })
}

/// 🎨️ The stored colour of a layer and the colour index its view shows.
fn layer_color(color: DwgEditColor, shown: u8) -> Result<(DwgComplexColor, u8), DwgEditFault> {
    entity_color(color)?;
    let (value, aci) = match color {
        DwgEditColor::Aci(index) => (DwgComplexColorValue::ByAci { index: u16::from(index) }, index),
        DwgEditColor::True(rgb) => (DwgComplexColorValue::ByColor { red: (rgb >> 16) as u8, green: (rgb >> 8) as u8, blue: rgb as u8 }, shown),
        _ => return Err(DwgEditFault::OutOfRange),
    };
    Ok((DwgComplexColor { index: 0, value, ..Default::default() }, aci))
}

fn view(draft: &mut Draft, name: &str, edit: impl FnOnce(&mut Vec<DwgLogicalLayer>, Option<usize>)) {
    let mut layers = draft.layers.take().unwrap_or_else(|| draft.drawing.layers.clone());
    let row = layers.iter().position(|layer| layer.name == name);
    edit(&mut layers, row);
    draft.layers = Some(layers);
}

fn free_name(draft: &Draft, name: &str, except: Option<u64>) -> Result<String, DwgEditFault> {
    let name = valid_name(name)?;
    match draft.layer_named(name) {
        Some(found) if Some(found) != except => Err(DwgEditFault::DuplicateName),
        _ => Ok(name.into()),
    }
}

/// ➕️ Lists a new layer record modelled on layer `0` under the layer control.
pub(crate) fn insert_layer(draft: &mut Draft, mut body: DwgLayerTableRecord, shown: u8) -> Result<u64, DwgEditFault> {
    let zero = record(draft, draft.layer_zero()?)?.clone();
    body.plot_style_handle = zero.plot_style_handle;
    body.material_handle = zero.material_handle;
    body.linetype_handle = body.linetype_handle.or(zero.linetype_handle);
    let control = draft.control(|body| matches!(body, DwgTableControlBody::Layer(_)), draft.header.relations.layer_control, new_document_handles::LAYER_CONTROL).ok_or(DwgEditFault::BrokenDocument)?;
    let name = body.common.name.clone();
    let handle = draft.allocate();
    draft.put(DwgLogicalObject { handle, type_code: 51, class_name: "LAYER".into(), category: DwgObjectCategory::TableRecord, owner_handle: Some(control), body: Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::Layer(body))), ..Default::default() });
    draft.change(control, |object| {
        if let Some(DwgLogicalObjectBody::TableControl(DwgTableControlBody::Layer(entries))) = object.body.as_mut() {
            entries.entry_handles.push(DwgTableControlEntry { handle: Some(handle) });
        }
        Ok(())
    })?;
    view(draft, &name, |layers, row| match row {
        Some(row) => layers[row].color = shown,
        None => layers.push(DwgLogicalLayer { name: name.clone(), color: shown }),
    });
    Ok(handle)
}

/// ➕️ A new layer; the selection holds its record handle.
pub fn add_layer(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, name: &str, color: DwgEditColor) -> DwgEditResult {
    let mut draft = Draft::new(drawing, header);
    let name = free_name(&draft, name, None)?;
    let (stored, shown) = layer_color(color, 7)?;
    let zero = record(&draft, draft.layer_zero()?)?.clone();
    let body = DwgLayerTableRecord { common: DwgTableRecordCommon { name, ..Default::default() }, frozen: false, off: false, locked: false, plottable: true, color: stored, linetype_handle: None, ..zero };
    let handle = insert_layer(&mut draft, body, shown)?;
    draft.selection = vec![handle];
    draft.finish()
}

pub fn rename_layer(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, layer: u64, name: &str) -> DwgEditResult {
    let mut draft = Draft::new(drawing, header);
    let old = record(&draft, layer)?.common.name.clone();
    if old == "0" {
        return Err(DwgEditFault::LayerZero);
    }
    let name = free_name(&draft, name, Some(layer))?;
    change_record(&mut draft, layer, |record| record.common.name.clone_from(&name))?;
    view(&mut draft, &old, |layers, row| {
        if let Some(row) = row {
            layers[row].name = name.clone();
        }
    });
    draft.selection = vec![layer];
    draft.finish()
}

/// 🗑️ Moves the layer's entities to `move_to`, then drops the record from the table and the view.
pub(crate) fn drop_layer(draft: &mut Draft, layer: u64) -> Result<(), DwgEditFault> {
    let name = record(draft, layer)?.common.name.clone();
    let control = draft.control(|body| matches!(body, DwgTableControlBody::Layer(_)), draft.header.relations.layer_control, new_document_handles::LAYER_CONTROL).ok_or(DwgEditFault::BrokenDocument)?;
    draft.change(control, |object| {
        if let Some(DwgLogicalObjectBody::TableControl(DwgTableControlBody::Layer(entries))) = object.body.as_mut() {
            entries.entry_handles.retain(|entry| entry.handle != Some(layer));
        }
        Ok(())
    })?;
    draft.remove(layer);
    view(draft, &name, |layers, row| {
        if let Some(row) = row {
            layers.remove(row);
        }
    });
    Ok(())
}

pub fn delete_layer(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, layer: u64, move_to: u64) -> DwgEditResult {
    let mut draft = Draft::new(drawing, header);
    if record(&draft, layer)?.common.name == "0" {
        return Err(DwgEditFault::LayerZero);
    }
    if layer == header.relations.current_layer {
        return Err(DwgEditFault::CurrentLayer);
    }
    record(&draft, move_to)?;
    if layer == move_to {
        return Err(DwgEditFault::InUse);
    }
    draft.unlocked(layer)?;
    draft.unlocked(move_to)?;
    for object in &drawing.objects {
        let Some(body) = entity_body(object) else { continue };
        let frozen = matches!(body, DwgEntityBody::Viewport(viewport) if viewport.frozen_layer_handles.contains(&layer));
        if body.common().layer_handle != layer && !frozen {
            continue;
        }
        draft.change_entity(object.handle, |body| {
            if let DwgEntityBody::Viewport(viewport) = body {
                viewport.frozen_layer_handles.retain(|handle| *handle != layer);
            }
            if body.common().layer_handle == layer {
                body.common_mut().layer_handle = move_to;
            }
            Ok(())
        })?;
    }
    drop_layer(&mut draft, layer)?;
    draft.selection = vec![move_to];
    draft.finish()
}

fn layer_change(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, layer: u64, edit: impl FnOnce(&mut DwgLayerTableRecord)) -> DwgEditResult {
    let mut draft = Draft::new(drawing, header);
    record(&draft, layer)?;
    change_record(&mut draft, layer, edit)?;
    draft.selection = vec![layer];
    draft.finish()
}

pub fn set_current_layer(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, layer: u64) -> DwgEditResult {
    let mut draft = Draft::new(drawing, header);
    if record(&draft, layer)?.frozen {
        return Err(DwgEditFault::InUse);
    }
    draft.current_layer = Some(layer);
    draft.selection = vec![layer];
    draft.finish()
}

pub fn set_layer_color(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, layer: u64, color: DwgEditColor) -> DwgEditResult {
    let mut draft = Draft::new(drawing, header);
    let name = record(&draft, layer)?.common.name.clone();
    let shown = drawing.layers.iter().find(|entry| entry.name == name).map_or(7, |entry| entry.color);
    let (stored, shown) = layer_color(color, shown)?;
    change_record(&mut draft, layer, |record| record.color = stored)?;
    view(&mut draft, &name, |layers, row| {
        if let Some(row) = row {
            layers[row].color = shown;
        }
    });
    draft.selection = vec![layer];
    draft.finish()
}

pub fn set_layer_linetype(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, layer: u64, linetype: u64) -> DwgEditResult {
    linetype_exists(&Draft::new(drawing, header), linetype)?;
    layer_change(drawing, header, layer, |record| record.linetype_handle = Some(linetype))
}

pub fn set_layer_lineweight(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, layer: u64, weight: DwgEditLineweight) -> DwgEditResult {
    if matches!(weight, DwgEditLineweight::ByLayer | DwgEditLineweight::ByBlock) {
        return Err(DwgEditFault::OutOfRange);
    }
    let code = lineweight_code(weight)?;
    layer_change(drawing, header, layer, |record| record.lineweight = code)
}

pub fn set_layer_on(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, layer: u64, on: bool) -> DwgEditResult {
    layer_change(drawing, header, layer, |record| record.off = !on)
}

pub fn set_layer_frozen(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, layer: u64, frozen: bool) -> DwgEditResult {
    if frozen && layer == header.relations.current_layer {
        return Err(DwgEditFault::CurrentLayer);
    }
    layer_change(drawing, header, layer, |record| record.frozen = frozen)
}

pub fn set_layer_locked(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, layer: u64, locked: bool) -> DwgEditResult {
    layer_change(drawing, header, layer, |record| record.locked = locked)
}

pub fn set_layer_plottable(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, layer: u64, plottable: bool) -> DwgEditResult {
    layer_change(drawing, header, layer, |record| record.plottable = plottable)
}
