//! 📄️ Paper layouts: each is a layout object, its `*Paper_Space` block record and an entry of the layout dictionary.

use super::blocks::{drop_block, new_block};
use super::*;
use semio_s_artifact_stdio_dwg_snapshot_objects::DwgLayout;
use semio_s_artifact_stdio_dwg_snapshot_objects_tables::{DwgTableControlEntry, DwgTableRecordCommon};
use semio_s_artifact_stdio_dwg_snapshot_objects_xrecord::{DwgDictionaryBody, DwgNamedReference};

fn layout<'d>(draft: &'d Draft, handle: u64) -> Result<&'d DwgLayout, DwgEditFault> {
    match draft.require(handle)?.body.as_ref() {
        Some(DwgLogicalObjectBody::Layout(value)) => Ok(value),
        _ => Err(DwgEditFault::MissingObject),
    }
}

fn layout_dictionary(draft: &Draft) -> Result<(u64, Vec<DwgNamedReference>), DwgEditFault> {
    let handle = draft.header.relations.layout_dictionary;
    let handle = if draft.get(handle).is_some() { handle } else { new_document_handles::LAYOUT_DICTIONARY };
    match draft.get(handle).and_then(|object| object.body.as_ref()) {
        Some(DwgLogicalObjectBody::Dictionary(value)) => Ok((handle, value.entries.clone())),
        _ => Err(DwgEditFault::BrokenDocument),
    }
}

fn change_entries(draft: &mut Draft, edit: impl FnOnce(&mut Vec<DwgNamedReference>)) -> Result<(), DwgEditFault> {
    let (handle, _) = layout_dictionary(draft)?;
    draft.change(handle, |object| {
        if let Some(DwgLogicalObjectBody::Dictionary(value)) = object.body.as_mut() {
            edit(&mut value.entries);
        }
        Ok(())
    })
}

fn change_layout(draft: &mut Draft, handle: u64, edit: impl FnOnce(&mut DwgLayout)) -> Result<(), DwgEditFault> {
    draft.change(handle, |object| match object.body.as_mut() {
        Some(DwgLogicalObjectBody::Layout(value)) => {
            edit(value);
            Ok(())
        }
        _ => Err(DwgEditFault::MissingObject),
    })
}

fn free_name<'n>(draft: &Draft, name: &'n str, except: Option<u64>) -> Result<&'n str, DwgEditFault> {
    let name = valid_name(name)?;
    let (_, entries) = layout_dictionary(draft)?;
    let taken = same_name(name, "Model") || entries.iter().any(|entry| same_name(&entry.name, name) && Some(entry.handle) != except);
    (!taken).then_some(name).ok_or(DwgEditFault::DuplicateName)
}

/// 📄️ The paper layouts, ordered by tab.
fn paper_layouts(draft: &Draft) -> Result<Vec<u64>, DwgEditFault> {
    let (_, entries) = layout_dictionary(draft)?;
    let mut layouts: Vec<(u16, u64)> = entries.iter().filter_map(|entry| layout(draft, entry.handle).ok().filter(|value| !value.plot_options.model_type && !same_name(&value.name, "Model")).map(|value| (value.tab_order, entry.handle))).collect();
    layouts.sort_unstable();
    Ok(layouts.into_iter().map(|entry| entry.1).collect())
}

pub fn add_layout(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, name: &str) -> DwgEditResult {
    let mut draft = Draft::new(drawing, header);
    let name = free_name(&draft, name, None)?;
    let layouts = paper_layouts(&draft)?;
    let template_handle = *layouts.first().ok_or(DwgEditFault::BrokenDocument)?;
    let template = draft.require(template_handle)?.clone();
    let tab = layouts.iter().filter_map(|handle| layout(&draft, *handle).ok().map(|value| value.tab_order)).max().unwrap_or_default().saturating_add(1);
    let taken: HashSet<String> = draft.drawing.objects.iter().filter_map(block_record).map(|record| record.common.name.to_lowercase()).collect();
    let block_name = (0..=taken.len()).map(|index| format!("*Paper_Space{index}")).find(|candidate| !taken.contains(&candidate.to_lowercase())).ok_or(DwgEditFault::BrokenDocument)?;
    let handle = draft.allocate();
    let block = new_block(&mut draft, DwgBlockHeaderTableRecord { common: DwgTableRecordCommon { name: block_name, ..Default::default() }, explodable: true, layout_handle: Some(handle), ..Default::default() })?;
    let control = draft.control(|body| matches!(body, DwgTableControlBody::Block(_)), header.relations.block_control, new_document_handles::BLOCK_CONTROL).ok_or(DwgEditFault::BrokenDocument)?;
    draft.change(control, |object| {
        if let Some(DwgLogicalObjectBody::TableControl(DwgTableControlBody::Block(value))) = object.body.as_mut() {
            value.entry_handles.push(DwgTableControlEntry { handle: Some(block) });
        }
        Ok(())
    })?;
    let dictionary = draft.allocate();
    let (owner, _) = layout_dictionary(&draft)?;
    let mut object = template;
    object.handle = handle;
    object.owner_handle = Some(owner);
    object.reactor_handles = vec![owner];
    object.extension_dictionary_handle = Some(dictionary);
    if let Some(DwgLogicalObjectBody::Layout(value)) = object.body.as_mut() {
        value.name = name.into();
        value.block_header_handle = block;
        value.tab_order = tab;
        value.active_viewport_handle = None;
        value.viewport_handles = Vec::new();
    }
    draft.put(object);
    draft.put(DwgLogicalObject { handle: dictionary, type_code: 42, class_name: "DICTIONARY".into(), category: DwgObjectCategory::Dictionary, owner_handle: Some(handle), reactor_handles: vec![handle], body: Some(DwgLogicalObjectBody::Dictionary(DwgDictionaryBody { entries: Vec::new(), cloning_flag: 1, hard_owner: false, default_entry_handle: None })), ..Default::default() });
    change_entries(&mut draft, |entries| entries.push(DwgNamedReference { name: name.into(), handle }))?;
    draft.selection = vec![handle];
    draft.finish()
}

pub fn rename_layout(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, handle: u64, name: &str) -> DwgEditResult {
    let mut draft = Draft::new(drawing, header);
    if layout(&draft, handle)?.plot_options.model_type {
        return Err(DwgEditFault::Unsupported);
    }
    let name = free_name(&draft, name, Some(handle))?;
    change_layout(&mut draft, handle, |value| value.name = name.into())?;
    change_entries(&mut draft, |entries| {
        for entry in entries.iter_mut().filter(|entry| entry.handle == handle) {
            entry.name = name.into();
        }
    })?;
    draft.selection = vec![handle];
    draft.finish()
}

/// 🗑️ Deletes a paper layout that is neither the active paper space nor the only one.
pub fn delete_layout(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, handle: u64) -> DwgEditResult {
    let mut draft = Draft::new(drawing, header);
    let value = layout(&draft, handle)?;
    if value.plot_options.model_type {
        return Err(DwgEditFault::Unsupported);
    }
    let block = value.block_header_handle;
    if paper_layouts(&draft)?.len() < 2 || draft.paper_record() == Ok(block) {
        return Err(DwgEditFault::InUse);
    }
    if let Some(dictionary) = draft.require(handle)?.extension_dictionary_handle {
        draft.erase_tree(dictionary);
    }
    drop_block(&mut draft, block)?;
    change_entries(&mut draft, |entries| entries.retain(|entry| entry.handle != handle))?;
    draft.remove(handle);
    draft.finish()
}

pub fn reorder_layouts(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, order: &[u64]) -> DwgEditResult {
    let mut draft = Draft::new(drawing, header);
    let layouts = paper_layouts(&draft)?;
    if order.len() != layouts.len() || order.iter().collect::<HashSet<_>>() != layouts.iter().collect::<HashSet<_>>() {
        return Err(DwgEditFault::OutOfRange);
    }
    for (tab, handle) in order.iter().enumerate() {
        let tab = u16::try_from(tab + 1).map_err(|_| DwgEditFault::OutOfRange)?;
        if layout(&draft, *handle)?.tab_order != tab {
            change_layout(&mut draft, *handle, |value| value.tab_order = tab)?;
        }
    }
    draft.selection = order.to_vec();
    draft.finish()
}
