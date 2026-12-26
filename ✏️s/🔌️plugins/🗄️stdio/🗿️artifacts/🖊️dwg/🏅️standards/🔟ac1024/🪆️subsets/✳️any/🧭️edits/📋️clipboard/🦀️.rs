//! 📋️ Copying entities with the layers, linetypes, styles and blocks they use, and pasting them into any drawing under fresh handles.

use super::blocks::{new_block, referenced_block};
use super::layers::insert_layer;
use super::modify::{dimension_common_mut, relink, transform_entity};
use super::*;
use semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgTableControlEntry;

const FORMAT: &str = "semio.dwg.clipboard/1";

#[derive(Default, value_derive::ToValue, value_derive::FromValue)]
struct Clipboard {
    format: String,
    base: Vec<f64>,
    entities: Vec<u64>,
    objects: Vec<DwgLogicalObject>,
}

fn style_of(body: &DwgEntityBody) -> Option<u64> {
    match body {
        DwgEntityBody::Text(value) => Some(value.style_handle),
        DwgEntityBody::Attribute(value) | DwgEntityBody::AttributeDefinition(value) => Some(value.style_handle),
        DwgEntityBody::MText(value) => Some(value.style_handle),
        DwgEntityBody::Leader(value) => Some(value.dimension_style_handle),
        other => super::modify::dimension_common_of(other).map(|dimension| dimension.dimension_style_handle),
    }
}

fn collect(draft: &Draft, handle: u64, seen: &mut HashSet<u64>, objects: &mut Vec<DwgLogicalObject>) -> Result<(), DwgEditFault> {
    if !seen.insert(handle) {
        return Ok(());
    }
    let Some(object) = draft.get(handle) else { return Ok(()) };
    objects.push(object.clone());
    let mut uses = Vec::new();
    match object.body.as_ref() {
        Some(DwgLogicalObjectBody::Entity(body)) => {
            if matches!(body, DwgEntityBody::Opaque(_)) {
                return Err(DwgEditFault::Unsupported);
            }
            uses.push(body.common().layer_handle);
            uses.extend(body.common().linetype_handle);
            uses.extend(style_of(body));
            uses.extend(sub_entities(body));
            uses.extend(match body {
                DwgEntityBody::Insert(value) => Some(value.block_header_handle),
                DwgEntityBody::MInsert(value) => Some(value.insert.block_header_handle),
                _ => None,
            });
        }
        Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::Layer(record))) => uses.extend(record.linetype_handle),
        Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::BlockHeader(_))) => uses.extend(draft.members(handle)?),
        _ => {}
    }
    uses.into_iter().try_for_each(|used| collect(draft, used, seen, objects))
}

/// 📋️ The selection with everything it needs, as text.
pub fn copy_to_clipboard(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, handles: &[u64], base: [f64; 2]) -> Result<String, DwgEditFault> {
    finite(&base)?;
    let draft = Draft::new(drawing, header);
    let mut seen = HashSet::new();
    let entities: Vec<u64> = handles.iter().copied().filter(|handle| seen.insert(*handle)).collect();
    if entities.is_empty() {
        return Err(DwgEditFault::EmptySelection);
    }
    let mut seen = HashSet::new();
    let mut objects = Vec::new();
    for handle in &entities {
        draft.entity(*handle)?;
        collect(&draft, *handle, &mut seen, &mut objects)?;
    }
    let clipboard = Clipboard { format: FORMAT.into(), base: base.to_vec(), entities, objects };
    Ok(semio_framework_pack_json::to_string(&semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(&clipboard))))
}

struct Paste<'c> {
    source: HashMap<u64, &'c DwgLogicalObject>,
    mapped: HashMap<u64, u64>,
    active: HashSet<u64>,
}

impl Paste<'_> {
    /// 🔤️ The target record of the same name, or a new one listed in its table.
    fn record(&mut self, draft: &mut Draft, handle: u64) -> Result<Option<u64>, DwgEditFault> {
        if let Some(found) = self.mapped.get(&handle) {
            return Ok(Some(*found));
        }
        let Some(object) = self.source.get(&handle).copied() else { return Ok(None) };
        let Some(DwgLogicalObjectBody::TableRecord(body)) = object.body.as_ref() else { return Ok(None) };
        let found = match body {
            DwgTableRecordBody::Layer(value) => match draft.layer_named(&value.common.name) {
                Some(found) => found,
                None => {
                    let mut record = value.clone();
                    record.common.name = valid_name(&record.common.name)?.into();
                    record.linetype_handle = match value.linetype_handle {
                        Some(linetype) => self.record(draft, linetype)?,
                        None => None,
                    };
                    let shown = match record.color.value {
                        semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgComplexColorValue::ByAci { index } => u8::try_from(index).unwrap_or(7),
                        _ => 7,
                    };
                    insert_layer(draft, record, shown)?
                }
            },
            DwgTableRecordBody::Linetype(value) => {
                let relations = &draft.header.relations;
                let standard = [("ByLayer", relations.by_layer_linetype), ("ByBlock", relations.by_block_linetype), ("Continuous", relations.continuous_linetype)].into_iter().find(|(name, _)| same_name(name, &value.common.name)).map(|entry| entry.1);
                let is = |body: &DwgTableControlBody| matches!(body, DwgTableControlBody::Linetype(_));
                match standard.filter(|found| draft.get(*found).is_some()) {
                    Some(found) => found,
                    None => self.named_entry(draft, object, &value.common.name, is, new_document_handles::LINETYPE_CONTROL)?,
                }
            }
            DwgTableRecordBody::TextStyle(value) => self.named_entry(draft, object, &value.common.name, |body| matches!(body, DwgTableControlBody::TextStyle(_)), new_document_handles::STYLE_CONTROL)?,
            DwgTableRecordBody::DimensionStyle(value) => self.named_entry(draft, object, &value.common.name, |body| matches!(body, DwgTableControlBody::DimensionStyle(_)), new_document_handles::DIMSTYLE_CONTROL)?,
            DwgTableRecordBody::BlockHeader(_) => self.block(draft, handle)?,
            _ => return Ok(None),
        };
        self.mapped.insert(handle, found);
        Ok(Some(found))
    }

    fn named_entry(&mut self, draft: &mut Draft, object: &DwgLogicalObject, name: &str, is: impl Fn(&DwgTableControlBody) -> bool + Copy, fallback: u64) -> Result<u64, DwgEditFault> {
        let found = draft.table_entries(is, 0, fallback).into_iter().find(|handle| {
            matches!(draft.get(*handle).and_then(|object| object.body.as_ref()), Some(DwgLogicalObjectBody::TableRecord(record)) if same_name(record_name(record), name))
        });
        if let Some(found) = found {
            return Ok(found);
        }
        let control = draft.control(is, 0, fallback).ok_or(DwgEditFault::BrokenDocument)?;
        let mut copy = object.clone();
        copy.handle = draft.allocate();
        copy.owner_handle = Some(control);
        copy.reactor_handles.clear();
        copy.extension_dictionary_handle = None;
        copy.extended_data.clear();
        copy.referenced_handles.clear();
        if let Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::DimensionStyle(record))) = copy.body.as_mut() {
            record.text_style_handle = Some(draft.header.relations.text_style).filter(|style| draft.get(*style).is_some());
        }
        if let Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::Linetype(record))) = copy.body.as_mut() {
            record.dashes.iter_mut().for_each(|dash| dash.style_handle = dash.style_handle.map(|_| draft.header.relations.text_style));
        }
        let handle = copy.handle;
        draft.put(copy);
        draft.change(control, |object| {
            let entry = DwgTableControlEntry { handle: Some(handle) };
            match object.body.as_mut() {
                Some(DwgLogicalObjectBody::TableControl(DwgTableControlBody::TextStyle(value))) => value.entry_handles.push(entry),
                Some(DwgLogicalObjectBody::TableControl(DwgTableControlBody::Linetype(value))) => value.entry_handles.push(entry),
                Some(DwgLogicalObjectBody::TableControl(DwgTableControlBody::DimensionStyle(value))) => value.entry_handles.push(entry),
                _ => return Err(DwgEditFault::BrokenDocument),
            }
            Ok(())
        })?;
        Ok(handle)
    }

    fn block(&mut self, draft: &mut Draft, handle: u64) -> Result<u64, DwgEditFault> {
        let object = self.source.get(&handle).copied().ok_or(DwgEditFault::InvalidClipboard)?;
        let record = block_record(object).ok_or(DwgEditFault::InvalidClipboard)?;
        let is = |body: &DwgTableControlBody| matches!(body, DwgTableControlBody::Block(_));
        let found = draft.table_entries(is, draft.header.relations.block_control, new_document_handles::BLOCK_CONTROL).into_iter().find(|block| draft.get(*block).and_then(block_record).is_some_and(|value| same_name(&value.common.name, &record.common.name)));
        if let Some(found) = found {
            return Ok(found);
        }
        if !self.active.insert(handle) {
            return Err(DwgEditFault::InvalidClipboard);
        }
        let mut fresh = record.clone();
        fresh.common.name = valid_name(&record.common.name)?.into();
        fresh.layout_handle = None;
        let block = new_block(draft, fresh)?;
        let control = draft.control(is, draft.header.relations.block_control, new_document_handles::BLOCK_CONTROL).ok_or(DwgEditFault::BrokenDocument)?;
        draft.change(control, |object| {
            if let Some(DwgLogicalObjectBody::TableControl(DwgTableControlBody::Block(value))) = object.body.as_mut() {
                value.entry_handles.push(DwgTableControlEntry { handle: Some(block) });
            }
            Ok(())
        })?;
        for member in &record.owned_entity_handles {
            self.entity(draft, *member, block)?;
        }
        Ok(block)
    }

    fn entity(&mut self, draft: &mut Draft, handle: u64, owner: u64) -> Result<u64, DwgEditFault> {
        let mut object = self.source.get(&handle).copied().ok_or(DwgEditFault::InvalidClipboard)?.clone();
        let body = entity_body(&object).ok_or(DwgEditFault::InvalidClipboard)?.clone();
        object.handle = draft.allocate();
        let mut map = HashMap::new();
        let mut children = Vec::new();
        for child in sub_entities(&body) {
            let mut copy = self.source.get(&child).copied().ok_or(DwgEditFault::InvalidClipboard)?.clone();
            copy.handle = draft.allocate();
            map.insert(child, copy.handle);
            children.push(copy);
        }
        let zero = draft.layer_zero()?;
        for target in std::iter::once(&mut object).chain(children.iter_mut()) {
            target.reactor_handles.clear();
            target.extension_dictionary_handle = None;
            target.extended_data.clear();
            target.referenced_handles.clear();
            let Some(body) = entity_body_mut(target) else { return Err(DwgEditFault::InvalidClipboard) };
            let layer = self.record(draft, body.common().layer_handle)?.unwrap_or(zero);
            draft.unlocked(layer)?;
            let linetype = match body.common().linetype_handle {
                Some(linetype) => self.record(draft, linetype)?,
                None => None,
            };
            let style = match style_of(body) {
                Some(style) => self.record(draft, style)?,
                None => None,
            };
            let block = match referenced_block(body).filter(|_| super::modify::dimension_common_of(body).is_none()) {
                Some(block) => Some(self.record(draft, block)?.ok_or(DwgEditFault::InvalidClipboard)?),
                None => None,
            };
            let common = body.common_mut();
            common.layer_handle = layer;
            common.linetype_handle = linetype;
            if linetype.is_none() && common.linetype == DwgEntityReferenceMode::Explicit {
                common.linetype = DwgEntityReferenceMode::ByLayer;
            }
            common.color.color_handle = None;
            common.material_handle = None;
            common.shadow_handle = None;
            common.plot_style_handle = None;
            common.full_visual_style_handle = None;
            common.face_visual_style_handle = None;
            common.edge_visual_style_handle = None;
            common.material = DwgEntityReferenceMode::ByLayer;
            common.plot_style = DwgEntityReferenceMode::ByLayer;
            let text_style = style.or(Some(new_document_handles::STANDARD_TEXT_STYLE)).unwrap_or_default();
            match &mut *body {
                DwgEntityBody::Text(value) => value.style_handle = text_style,
                DwgEntityBody::Attribute(value) | DwgEntityBody::AttributeDefinition(value) => value.style_handle = text_style,
                DwgEntityBody::MText(value) => value.style_handle = text_style,
                DwgEntityBody::Leader(value) => {
                    value.dimension_style_handle = style.unwrap_or(draft.header.relations.dimension_style);
                    value.annotation_handle = None;
                }
                DwgEntityBody::Insert(value) => value.block_header_handle = block.ok_or(DwgEditFault::InvalidClipboard)?,
                DwgEntityBody::MInsert(value) => value.insert.block_header_handle = block.ok_or(DwgEditFault::InvalidClipboard)?,
                DwgEntityBody::Hatch(value) => {
                    value.associative = false;
                    value.paths.iter_mut().for_each(|path| path.boundary_handles.clear());
                }
                other => {
                    if let Some(dimension) = dimension_common_mut(other) {
                        dimension.dimension_style_handle = style.unwrap_or(draft.header.relations.dimension_style);
                        dimension.dimension_block_handle = None;
                    }
                }
            }
            relink(body, &map);
        }
        let fresh = object.handle;
        for child in children {
            draft.attach(fresh, child);
        }
        draft.adopt(owner, object);
        Ok(fresh)
    }
}

fn record_name(record: &DwgTableRecordBody) -> &str {
    match record {
        DwgTableRecordBody::Linetype(value) => &value.common.name,
        DwgTableRecordBody::TextStyle(value) => &value.common.name,
        DwgTableRecordBody::DimensionStyle(value) => &value.common.name,
        _ => "",
    }
}

/// 📌️ Inserts clipboard content so that its base point lands on `at`; the selection holds the new entities.
pub fn paste_clipboard(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, clipboard: &str, space: DwgEditSpace, at: [f64; 2]) -> DwgEditResult {
    finite(&at)?;
    let parsed = semio_framework_pack_json::parse(clipboard, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|_| DwgEditFault::InvalidClipboard)?;
    let content: Clipboard = semio_framework_value::FromValue::from_value(semio_framework_pack_json::to_dsl_value(&parsed)).map_err(|_| DwgEditFault::InvalidClipboard)?;
    let [x, y] = <[f64; 2]>::try_from(content.base.as_slice()).map_err(|_| DwgEditFault::InvalidClipboard)?;
    if content.format != FORMAT || content.entities.is_empty() {
        return Err(DwgEditFault::InvalidClipboard);
    }
    let mut draft = Draft::new(drawing, header);
    let record = draft.space_record(space)?;
    let mut paste = Paste { source: content.objects.iter().map(|object| (object.handle, object)).collect(), mapped: HashMap::new(), active: HashSet::new() };
    let map = geometry::Affine::translation([at[0] - x, at[1] - y]);
    for handle in &content.entities {
        let fresh = paste.entity(&mut draft, *handle, record)?;
        transform_entity(&mut draft, fresh, &map)?;
        draft.selection.push(fresh);
    }
    draft.finish()
}
