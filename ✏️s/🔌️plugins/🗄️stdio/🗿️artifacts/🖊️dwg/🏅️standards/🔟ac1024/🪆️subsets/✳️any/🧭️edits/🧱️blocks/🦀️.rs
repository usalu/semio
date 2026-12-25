//! 🧱️ Block definitions: creation from a selection, renaming, deletion and purging of unused table entries.

use super::create::insert_reference;
use super::layers::drop_layer;
use super::modify::{dimension_common_of, duplicate};
use super::*;
use semio_s_artifact_stdio_dwg_snapshot_objects_entities::{DwgBlockBeginEntity, DwgBlockEndEntity};
use semio_s_artifact_stdio_dwg_snapshot_objects_tables::{DwgTableControlEntry, DwgTableRecordCommon};

/// 🔎️ The block definition an entity draws from.
pub(crate) fn referenced_block(body: &DwgEntityBody) -> Option<u64> {
    match body {
        DwgEntityBody::Insert(value) => Some(value.block_header_handle),
        DwgEntityBody::MInsert(value) => Some(value.insert.block_header_handle),
        other => dimension_common_of(other)?.dimension_block_handle,
    }
}

/// ♻️ Whether `block` is, or transitively inserts, `record`.
pub(crate) fn references(draft: &Draft, block: u64, record: u64) -> bool {
    let mut seen = HashSet::new();
    let mut pending = vec![block];
    while let Some(current) = pending.pop() {
        if current == record {
            return true;
        }
        if !seen.insert(current) {
            continue;
        }
        for member in draft.members(current).unwrap_or_default() {
            pending.extend(draft.get(member).and_then(entity_body).and_then(referenced_block));
        }
    }
    false
}

fn block_control(draft: &Draft) -> Result<u64, DwgEditFault> {
    draft.control(|body| matches!(body, DwgTableControlBody::Block(_)), draft.header.relations.block_control, new_document_handles::BLOCK_CONTROL).ok_or(DwgEditFault::BrokenDocument)
}

fn block_entries(draft: &mut Draft, edit: impl FnOnce(&mut Vec<DwgTableControlEntry>)) -> Result<(), DwgEditFault> {
    let control = block_control(draft)?;
    draft.change(control, |object| {
        if let Some(DwgLogicalObjectBody::TableControl(DwgTableControlBody::Block(value))) = object.body.as_mut() {
            edit(&mut value.entry_handles);
        }
        Ok(())
    })
}

fn block_named(draft: &Draft, name: &str) -> Option<u64> {
    draft.table_entries(|body| matches!(body, DwgTableControlBody::Block(_)), draft.header.relations.block_control, new_document_handles::BLOCK_CONTROL).into_iter().find(|handle| draft.get(*handle).and_then(block_record).is_some_and(|record| same_name(&record.common.name, name)))
}

/// 🆕️ A block record with its BLOCK and ENDBLK entities, listed in the block table; model and paper space records are not listed.
pub(crate) fn new_block(draft: &mut Draft, mut record: DwgBlockHeaderTableRecord) -> Result<u64, DwgEditFault> {
    let control = block_control(draft)?;
    let layer = draft.layer_zero()?;
    let handle = draft.allocate();
    let begin = draft.allocate();
    let end = draft.allocate();
    record.block_entity_handle = begin;
    record.end_block_entity_handle = end;
    record.owned_entity_handles = Vec::new();
    record.insert_backreference_handles = Vec::new();
    draft.put(DwgLogicalObject { handle, type_code: 49, class_name: "BLOCK_HEADER".into(), category: DwgObjectCategory::TableRecord, owner_handle: Some(control), body: Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::BlockHeader(record))), ..Default::default() });
    let common = DwgEntityCommon { mode: DwgEntityMode::ExplicitOwner, color: DwgEntityColor { kind: DwgEntityColorKind::ByLayer, index: 256, ..Default::default() }, linetype_scale: 1.0, lineweight: 29, layer_handle: layer, ..Default::default() };
    for (entity, type_code, class_name, body) in [(begin, 4, "BLOCK", DwgEntityBody::BlockBegin(DwgBlockBeginEntity { common: common.clone() })), (end, 5, "ENDBLK", DwgEntityBody::BlockEnd(DwgBlockEndEntity { common }))] {
        let mut object = entity_object(type_code, class_name, body);
        object.handle = entity;
        object.owner_handle = Some(handle);
        draft.put(object);
    }
    Ok(handle)
}

/// ✂️ Whether the selection stays, is replaced by an insert of the new block, or is erased.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DwgBlockSource {
    Keep,
    #[default]
    Convert,
    Delete,
}

/// 🧱️ A block definition from the selected entities with `base` as its insertion point; the selection holds the new insert, or else the block record.
pub fn create_block(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, name: &str, handles: &[u64], base: [f64; 2], source: DwgBlockSource) -> DwgEditResult {
    finite(&base)?;
    let mut draft = Draft::new(drawing, header);
    let name = valid_name(name)?;
    if block_named(&draft, name).is_some() {
        return Err(DwgEditFault::DuplicateName);
    }
    let selected = draft.selected(handles)?;
    let owner = draft.owner_of(selected[0])?;
    let chosen: HashSet<u64> = selected.iter().copied().collect();
    let ordered: Vec<u64> = draft.members(owner)?.into_iter().filter(|handle| chosen.contains(handle)).collect();
    if ordered.len() != selected.len() {
        return Err(DwgEditFault::Unsupported);
    }
    let block = new_block(&mut draft, DwgBlockHeaderTableRecord { common: DwgTableRecordCommon { name: name.into(), ..Default::default() }, explodable: true, base_point: [base[0], base[1], 0.0], ..Default::default() })?;
    block_entries(&mut draft, |entries| entries.push(DwgTableControlEntry { handle: Some(block) }))?;
    for handle in &ordered {
        duplicate(&mut draft, *handle, block)?;
    }
    draft.selection = vec![block];
    if source != DwgBlockSource::Keep {
        for handle in &ordered {
            draft.erase(*handle)?;
        }
    }
    if source == DwgBlockSource::Convert {
        let common = draft.current_common()?;
        draft.selection = vec![insert_reference(&mut draft, owner, common, block, base, [1.0, 1.0], 0.0)?];
    }
    draft.finish()
}

/// 🔒️ A user block: neither a space nor an anonymous one.
fn user_block<'d>(draft: &'d Draft, block: u64) -> Result<&'d DwgBlockHeaderTableRecord, DwgEditFault> {
    let record = block_record(draft.require(block)?).ok_or(DwgEditFault::MissingObject)?;
    (!record.common.name.starts_with('*')).then_some(record).ok_or(DwgEditFault::Unsupported)
}

pub fn rename_block(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, block: u64, name: &str) -> DwgEditResult {
    let mut draft = Draft::new(drawing, header);
    user_block(&draft, block)?;
    let name = valid_name(name)?;
    if block_named(&draft, name).is_some_and(|found| found != block) {
        return Err(DwgEditFault::DuplicateName);
    }
    draft.change(block, |object| {
        if let Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::BlockHeader(record))) = object.body.as_mut() {
            record.common.name = name.into();
        }
        Ok(())
    })?;
    draft.selection = vec![block];
    draft.finish()
}

/// 🗑️ Removes a block record with its entities, BLOCK pair and table entry.
pub(crate) fn drop_block(draft: &mut Draft, block: u64) -> Result<(), DwgEditFault> {
    let object = draft.require(block)?;
    let record = block_record(object).ok_or(DwgEditFault::MissingObject)?;
    let (begin, end, dictionary) = (record.block_entity_handle, record.end_block_entity_handle, object.extension_dictionary_handle);
    for member in draft.members(block)? {
        if draft.get(member).is_some() {
            let body = draft.entity(member)?;
            for child in sub_entities(body) {
                draft.remove(child);
            }
            if let Some(dictionary) = draft.require(member)?.extension_dictionary_handle {
                draft.erase_tree(dictionary);
            }
            draft.remove(member);
        }
    }
    draft.remove(begin);
    draft.remove(end);
    if let Some(dictionary) = dictionary {
        draft.erase_tree(dictionary);
    }
    block_entries(draft, |entries| entries.retain(|entry| entry.handle != Some(block)))?;
    draft.remove(block);
    Ok(())
}

/// 📊️ Every block, layer, linetype and text style an object still uses, ignoring the removed ones.
fn usage(draft: &Draft) -> HashSet<u64> {
    let mut used = HashSet::new();
    for object in &draft.drawing.objects {
        let Some(object) = draft.get(object.handle) else { continue };
        match object.body.as_ref() {
            Some(DwgLogicalObjectBody::Entity(body)) => {
                let common = body.common();
                used.insert(common.layer_handle);
                used.extend(common.linetype_handle);
                used.extend(referenced_block(body));
                match body {
                    DwgEntityBody::Text(value) => {
                        used.insert(value.style_handle);
                    }
                    DwgEntityBody::Attribute(value) | DwgEntityBody::AttributeDefinition(value) => {
                        used.insert(value.style_handle);
                    }
                    DwgEntityBody::MText(value) => {
                        used.insert(value.style_handle);
                    }
                    _ => {}
                }
            }
            Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::Layer(value))) => used.extend(value.linetype_handle),
            _ => {}
        }
    }
    used
}

pub fn delete_block(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, block: u64) -> DwgEditResult {
    let mut draft = Draft::new(drawing, header);
    user_block(&draft, block)?;
    if usage(&draft).contains(&block) {
        return Err(DwgEditFault::InUse);
    }
    drop_block(&mut draft, block)?;
    draft.finish()
}

/// 🧹️ Deletes every unused block definition and every unused layer except `0`, `Defpoints` and the current one.
pub fn purge_unused(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables) -> DwgEditResult {
    let mut draft = Draft::new(drawing, header);
    loop {
        let used = usage(&draft);
        let unused: Vec<u64> = draft
            .table_entries(|body| matches!(body, DwgTableControlBody::Block(_)), header.relations.block_control, new_document_handles::BLOCK_CONTROL)
            .into_iter()
            .filter(|block| !used.contains(block))
            .filter(|block| draft.get(*block).and_then(block_record).is_some_and(|record| !record.is_xref && record.layout_handle.is_none() && (!record.common.name.starts_with('*') || record.common.name.starts_with("*D") || record.common.name.starts_with("*U"))))
            .collect();
        if unused.is_empty() {
            break;
        }
        for block in unused {
            drop_block(&mut draft, block)?;
        }
    }
    let used = usage(&draft);
    let layers: Vec<u64> = draft
        .layer_handles()
        .into_iter()
        .filter(|layer| !used.contains(layer) && *layer != header.relations.current_layer)
        .filter(|layer| draft.get(*layer).and_then(layer_record).is_some_and(|record| record.common.name != "0" && !same_name(&record.common.name, "Defpoints")))
        .collect();
    for layer in layers {
        drop_layer(&mut draft, layer)?;
    }
    draft.finish()
}
