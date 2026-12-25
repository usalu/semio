//! 🧭️ Validated CAD operations on a logical DWG drawing. Every operation is pure: it reads the drawing and the header and returns the granular mutations to apply, or a typed fault.

use semio_s_artifact_stdio_dwg_diff::standards::v_ac1024::subsets::any::schema::diff::{DwgObjectPut, DwgObjectsDiff, DwgOwnedSplice};
use semio_s_artifact_stdio_dwg_mutations::standards::v_ac1024::subsets::any::schema::mutations::{edit_objects::EditObjects, DwgMutation};
use semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::header::DwgHeaderVariables;
use semio_s_artifact_stdio_dwg_snapshot_drawing::standards::v_ac1024::subsets::any::schema::snapshot::drawing::geometry::DwgLogicalLayer;
use semio_s_artifact_stdio_dwg_snapshot_drawing::standards::v_ac1024::subsets::any::schema::snapshot::drawing::{new_document_handles, DwgLogicalDrawing};
use semio_s_artifact_stdio_dwg_snapshot_objects::{DwgLogicalObject, DwgLogicalObjectBody};
use semio_s_artifact_stdio_dwg_snapshot_objects_entities::{DwgEntityBody, DwgEntityColor, DwgEntityColorKind, DwgEntityCommon, DwgEntityMode, DwgEntityReferenceMode};
use semio_s_artifact_stdio_dwg_snapshot_objects_tables::{DwgBlockHeaderTableRecord, DwgLayerTableRecord, DwgTableControlBody, DwgTableRecordBody};
use semio_s_artifact_stdio_dwg_snapshot_objects_xrecord::DwgObjectCategory;
use semio_ui_locale::LocalizedLabel;
use std::cell::OnceCell;
use std::collections::{HashMap, HashSet};

#[path = "📐️geometry/🦀️.rs"]
pub mod geometry;
#[path = "🖋️create/🦀️.rs"]
mod create;
#[path = "🔧️modify/🦀️.rs"]
mod modify;
#[path = "✂️shape/🦀️.rs"]
mod shape;
#[path = "🎨️properties/🦀️.rs"]
mod properties;
#[path = "📚️layers/🦀️.rs"]
mod layers;
#[path = "🧱️blocks/🦀️.rs"]
mod blocks;
#[path = "📄️layouts/🦀️.rs"]
mod layouts;
#[path = "📋️clipboard/🦀️.rs"]
mod clipboard;

pub use blocks::*;
pub use clipboard::*;
pub use create::*;
pub use layers::*;
pub use layouts::*;
pub use modify::*;
pub use properties::*;
pub use shape::*;

use geometry::Point;

//#region 🔖️Outcome
/// ✅️ The mutations an operation raises and the handles to select afterwards.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DwgEdit {
    pub mutations: Vec<DwgMutation>,
    pub selection: Vec<u64>,
}

impl DwgEdit {
    /// 🕳️ Whether nothing changes.
    pub fn is_empty(&self) -> bool {
        self.mutations.is_empty()
    }

    /// 🔔️ Every put and removed handle, and every block record whose owned entities changed.
    pub fn changed_handles(&self) -> Vec<u64> {
        let mut handles = Vec::new();
        for mutation in &self.mutations {
            if let DwgMutation::EditObjects(edit) = mutation {
                handles.extend(edit.put.iter().map(|put| put.object.handle));
                handles.extend(edit.removed.iter().copied());
                handles.extend(edit.owned.iter().map(|splice| splice.owner));
            }
        }
        handles.sort_unstable();
        handles.dedup();
        handles
    }
}

/// 🚫️ Why an operation is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DwgEditFault {
    NonFinite,
    Degenerate,
    OutOfRange,
    EmptySelection,
    MissingObject,
    NotAnEntity,
    Unsupported,
    LockedLayer,
    NoIntersection,
    InvalidName,
    DuplicateName,
    LayerZero,
    CurrentLayer,
    InUse,
    BrokenDocument,
    InvalidClipboard,
}

impl DwgEditFault {
    /// 🏷️ The stable code.
    pub fn code(&self) -> &'static str {
        match self {
            Self::NonFinite => "non-finite",
            Self::Degenerate => "degenerate",
            Self::OutOfRange => "out-of-range",
            Self::EmptySelection => "empty-selection",
            Self::MissingObject => "missing-object",
            Self::NotAnEntity => "not-an-entity",
            Self::Unsupported => "unsupported",
            Self::LockedLayer => "locked-layer",
            Self::NoIntersection => "no-intersection",
            Self::InvalidName => "invalid-name",
            Self::DuplicateName => "duplicate-name",
            Self::LayerZero => "layer-zero",
            Self::CurrentLayer => "current-layer",
            Self::InUse => "in-use",
            Self::BrokenDocument => "broken-document",
            Self::InvalidClipboard => "invalid-clipboard",
        }
    }

    /// 🌐️ The message in every supported language.
    pub fn label(&self) -> LocalizedLabel {
        let (en, de) = match self {
            Self::NonFinite => ("Enter finite numbers.", "Bitte endliche Zahlen eingeben."),
            Self::Degenerate => ("The result would have no size.", "Das Ergebnis hätte keine Ausdehnung."),
            Self::OutOfRange => ("The value is out of range.", "Der Wert liegt ausserhalb des zulässigen Bereichs."),
            Self::EmptySelection => ("Select at least one object.", "Mindestens ein Objekt auswählen."),
            Self::MissingObject => ("The object no longer exists.", "Das Objekt ist nicht mehr vorhanden."),
            Self::NotAnEntity => ("The object is not a drawing entity.", "Das Objekt ist kein Zeichnungselement."),
            Self::Unsupported => ("This operation does not support this kind of object.", "Dieser Befehl unterstützt diese Objektart nicht."),
            Self::LockedLayer => ("The layer is locked.", "Der Layer ist gesperrt."),
            Self::NoIntersection => ("The objects do not meet there.", "Die Objekte schneiden sich dort nicht."),
            Self::InvalidName => ("The name is empty or contains characters that are not allowed.", "Der Name ist leer oder enthält unzulässige Zeichen."),
            Self::DuplicateName => ("The name is already in use.", "Der Name ist bereits vergeben."),
            Self::LayerZero => ("Layer 0 cannot be renamed or deleted.", "Layer 0 kann nicht umbenannt oder gelöscht werden."),
            Self::CurrentLayer => ("This is not possible for the current layer.", "Für den aktuellen Layer ist das nicht möglich."),
            Self::InUse => ("It is still in use.", "Wird noch verwendet."),
            Self::BrokenDocument => ("The drawing lacks a standard object needed for this.", "Der Zeichnung fehlt ein dafür nötiges Standardobjekt."),
            Self::InvalidClipboard => ("The clipboard holds no drawing content.", "Die Zwischenablage enthält keinen Zeichnungsinhalt."),
        };
        LocalizedLabel::native(en, de)
    }
}

impl std::fmt::Display for DwgEditFault {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for DwgEditFault {}

pub type DwgEditResult = Result<DwgEdit, DwgEditFault>;
//#endregion 🔖️Outcome

//#region 🔖️Arguments
/// 🗺️ Where new entities go: model space, a layout (its layout object or block record handle) or a block.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DwgEditSpace {
    #[default]
    Model,
    Layout(u64),
    Block(u64),
}

/// 🎨️ An entity or layer colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DwgEditColor {
    ByLayer,
    ByBlock,
    Aci(u8),
    True(u32),
}

/// ┈️ An entity linetype.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DwgEditLinetype {
    ByLayer,
    ByBlock,
    Continuous,
    Named(u64),
}

/// ▬️ An entity or layer lineweight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DwgEditLineweight {
    ByLayer,
    ByBlock,
    Default,
    Millimetres(f64),
}

/// 📍️ One polyline vertex with the bulge of the segment that leaves it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DwgEditVertex {
    pub point: [f64; 2],
    pub bulge: f64,
}

const LINEWEIGHTS: [f64; 24] = [0.0, 0.05, 0.09, 0.13, 0.15, 0.18, 0.2, 0.25, 0.3, 0.35, 0.4, 0.5, 0.53, 0.6, 0.7, 0.8, 0.9, 1.0, 1.06, 1.2, 1.4, 1.58, 2.0, 2.11];

/// ▬️ The DWG lineweight code of a choice; millimetres snap to the nearest standard width.
pub(crate) fn lineweight_code(weight: DwgEditLineweight) -> Result<u8, DwgEditFault> {
    Ok(match weight {
        DwgEditLineweight::ByLayer => 29,
        DwgEditLineweight::ByBlock => 30,
        DwgEditLineweight::Default => 31,
        DwgEditLineweight::Millimetres(value) => {
            finite(&[value])?;
            if !(0.0..=2.11).contains(&value) {
                return Err(DwgEditFault::OutOfRange);
            }
            LINEWEIGHTS.iter().enumerate().min_by(|a, b| (a.1 - value).abs().total_cmp(&(b.1 - value).abs())).map_or(31, |(code, _)| code as u8)
        }
    })
}

pub(crate) fn finite(values: &[f64]) -> Result<(), DwgEditFault> {
    values.iter().all(|value| value.is_finite()).then_some(()).ok_or(DwgEditFault::NonFinite)
}

pub(crate) fn finite_points(points: &[Point]) -> Result<(), DwgEditFault> {
    points.iter().try_for_each(|point| finite(point))
}

pub(crate) fn positive(value: f64) -> Result<f64, DwgEditFault> {
    finite(&[value])?;
    (value > geometry::EPSILON).then_some(value).ok_or(DwgEditFault::Degenerate)
}

pub(crate) fn valid_name(name: &str) -> Result<&str, DwgEditFault> {
    let trimmed = name.trim();
    (!trimmed.is_empty() && trimmed.chars().count() <= 255 && !trimmed.chars().any(|c| c.is_control() || "<>/\\\":;?*|,=`".contains(c))).then_some(trimmed).ok_or(DwgEditFault::InvalidName)
}

pub(crate) fn same_name(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}
//#endregion 🔖️Arguments

//#region 🔖️Objects
pub(crate) fn entity_body(object: &DwgLogicalObject) -> Option<&DwgEntityBody> {
    match object.body.as_ref()? {
        DwgLogicalObjectBody::Entity(body) => Some(body),
        _ => None,
    }
}

pub(crate) fn entity_body_mut(object: &mut DwgLogicalObject) -> Option<&mut DwgEntityBody> {
    match object.body.as_mut()? {
        DwgLogicalObjectBody::Entity(body) => Some(body),
        _ => None,
    }
}

pub(crate) fn layer_record(object: &DwgLogicalObject) -> Option<&DwgLayerTableRecord> {
    match object.body.as_ref()? {
        DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::Layer(record)) => Some(record),
        _ => None,
    }
}

pub(crate) fn block_record(object: &DwgLogicalObject) -> Option<&DwgBlockHeaderTableRecord> {
    match object.body.as_ref()? {
        DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::BlockHeader(record)) => Some(record),
        _ => None,
    }
}

/// 🔗️ The vertices, attributes and sequence end an entity owns.
pub(crate) fn sub_entities(body: &DwgEntityBody) -> Vec<u64> {
    let insert = |value: &semio_s_artifact_stdio_dwg_snapshot_objects_entities::DwgInsertEntity| value.attribute_handles.iter().copied().chain(value.sequence_end_handle).collect();
    match body {
        DwgEntityBody::Insert(value) => insert(value),
        DwgEntityBody::MInsert(value) => insert(&value.insert),
        DwgEntityBody::Polyline2d(value) => value.vertex_handles.iter().copied().chain([value.sequence_end_handle]).collect(),
        DwgEntityBody::Polyline3d(value) => value.vertex_handles.iter().copied().chain([value.sequence_end_handle]).collect(),
        DwgEntityBody::PolyfaceMesh(value) => value.vertex_handles.iter().copied().chain([value.sequence_end_handle]).collect(),
        _ => Vec::new(),
    }
}

/// 🏗️ A new entity object; its space is set when it is adopted.
pub(crate) fn entity_object(type_code: u16, class_name: &str, body: DwgEntityBody) -> DwgLogicalObject {
    DwgLogicalObject { type_code, class_name: class_name.into(), category: DwgObjectCategory::Entity, body: Some(DwgLogicalObjectBody::Entity(body)), ..Default::default() }
}
//#endregion 🔖️Objects

//#region 🔖️Draft
/// 📝️ The changes one operation collects over the untouched drawing.
pub(crate) struct Draft<'a> {
    pub drawing: &'a DwgLogicalDrawing,
    pub header: &'a DwgHeaderVariables,
    rows: OnceCell<HashMap<u64, usize>>,
    puts: Vec<DwgLogicalObject>,
    put_rows: HashMap<u64, usize>,
    removed: Vec<u64>,
    gone: HashSet<u64>,
    disowned: HashMap<u64, HashSet<u64>>,
    adopted: HashMap<u64, Vec<u64>>,
    reordered: HashMap<u64, Vec<u64>>,
    pub layers: Option<Vec<DwgLogicalLayer>>,
    pub current_layer: Option<u64>,
    first_free: u64,
    next: u64,
    pub selection: Vec<u64>,
}

impl<'a> Draft<'a> {
    pub fn new(drawing: &'a DwgLogicalDrawing, header: &'a DwgHeaderVariables) -> Self {
        let next = header.relations.handle_seed.max(drawing.handle_seed());
        Self { drawing, header, rows: OnceCell::new(), puts: Vec::new(), put_rows: HashMap::new(), removed: Vec::new(), gone: HashSet::new(), disowned: HashMap::new(), adopted: HashMap::new(), reordered: HashMap::new(), layers: None, current_layer: None, first_free: next, next, selection: Vec::new() }
    }

    fn base(&self, handle: u64) -> Option<&'a DwgLogicalObject> {
        let objects = &self.drawing.objects;
        let row = objects.binary_search_by_key(&handle, |object| object.handle).ok().or_else(|| self.rows.get_or_init(|| objects.iter().enumerate().map(|(row, object)| (object.handle, row)).collect()).get(&handle).copied())?;
        objects.get(row)
    }

    pub fn get(&self, handle: u64) -> Option<&DwgLogicalObject> {
        if let Some(&row) = self.put_rows.get(&handle) {
            return (!self.gone.contains(&handle)).then(|| &self.puts[row]);
        }
        if self.gone.contains(&handle) {
            return None;
        }
        self.base(handle)
    }

    pub fn require(&self, handle: u64) -> Result<&DwgLogicalObject, DwgEditFault> {
        self.get(handle).ok_or(DwgEditFault::MissingObject)
    }

    pub fn entity(&self, handle: u64) -> Result<&DwgEntityBody, DwgEditFault> {
        entity_body(self.require(handle)?).ok_or(DwgEditFault::NotAnEntity)
    }

    /// 🔒️ Refuses entities on locked layers.
    pub fn editable(&self, handle: u64) -> Result<&DwgEntityBody, DwgEditFault> {
        let body = self.entity(handle)?;
        self.unlocked(body.common().layer_handle)?;
        Ok(body)
    }

    pub fn unlocked(&self, layer: u64) -> Result<(), DwgEditFault> {
        match self.get(layer).and_then(layer_record) {
            Some(record) if record.locked => Err(DwgEditFault::LockedLayer),
            _ => Ok(()),
        }
    }

    /// ✅️ The selected entities without duplicates, all editable.
    pub fn selected(&self, handles: &[u64]) -> Result<Vec<u64>, DwgEditFault> {
        let mut seen = HashSet::new();
        let selected: Vec<u64> = handles.iter().copied().filter(|handle| seen.insert(*handle)).collect();
        if selected.is_empty() {
            return Err(DwgEditFault::EmptySelection);
        }
        selected.iter().try_for_each(|handle| self.editable(*handle).map(|_| ()))?;
        Ok(selected)
    }

    pub fn put(&mut self, object: DwgLogicalObject) {
        self.gone.remove(&object.handle);
        match self.put_rows.get(&object.handle) {
            Some(&row) => self.puts[row] = object,
            None => {
                self.put_rows.insert(object.handle, self.puts.len());
                self.puts.push(object);
            }
        }
    }

    /// ✏️ Rewrites a copy of the object and puts it.
    pub fn change<T>(&mut self, handle: u64, edit: impl FnOnce(&mut DwgLogicalObject) -> Result<T, DwgEditFault>) -> Result<T, DwgEditFault> {
        let mut object = self.require(handle)?.clone();
        let result = edit(&mut object)?;
        self.put(object);
        Ok(result)
    }

    pub fn change_entity<T>(&mut self, handle: u64, edit: impl FnOnce(&mut DwgEntityBody) -> Result<T, DwgEditFault>) -> Result<T, DwgEditFault> {
        self.change(handle, |object| edit(entity_body_mut(object).ok_or(DwgEditFault::NotAnEntity)?))
    }

    pub fn allocate(&mut self) -> u64 {
        let handle = self.next;
        self.next += 1;
        handle
    }

    pub fn remove(&mut self, handle: u64) {
        if self.gone.insert(handle) && self.base(handle).is_some() {
            self.removed.push(handle);
        }
    }

    pub fn model_record(&self) -> Result<u64, DwgEditFault> {
        self.space_named(self.header.relations.model_space_block_record, "*Model_Space")
    }

    pub fn paper_record(&self) -> Result<u64, DwgEditFault> {
        self.space_named(self.header.relations.paper_space_block_record, "*Paper_Space")
    }

    fn space_named(&self, handle: u64, name: &str) -> Result<u64, DwgEditFault> {
        if self.get(handle).and_then(block_record).is_some() {
            return Ok(handle);
        }
        self.drawing.objects.iter().find(|object| block_record(object).is_some_and(|record| same_name(&record.common.name, name))).map(|object| object.handle).ok_or(DwgEditFault::BrokenDocument)
    }

    pub fn space_record(&self, space: DwgEditSpace) -> Result<u64, DwgEditFault> {
        match space {
            DwgEditSpace::Model => self.model_record(),
            DwgEditSpace::Block(handle) => self.require(handle).and_then(|object| block_record(object).map(|_| handle).ok_or(DwgEditFault::MissingObject)),
            DwgEditSpace::Layout(handle) => match self.require(handle)?.body.as_ref() {
                Some(DwgLogicalObjectBody::Layout(layout)) => Ok(layout.block_header_handle),
                _ => block_record(self.require(handle)?).map(|_| handle).ok_or(DwgEditFault::MissingObject),
            },
        }
    }

    /// 🏠️ The block record that owns a top-level entity.
    pub fn owner_of(&self, handle: u64) -> Result<u64, DwgEditFault> {
        let object = self.require(handle)?;
        if let Some(owner) = object.owner_handle {
            return Ok(owner);
        }
        match entity_body(object).map(|body| body.common().mode) {
            Some(DwgEntityMode::PaperSpace) => self.paper_record(),
            Some(_) => self.model_record(),
            None => Err(DwgEditFault::NotAnEntity),
        }
    }

    /// 🏠️ Sets the entity mode and owner that place it in `record`.
    fn place(&self, object: &mut DwgLogicalObject, record: u64) {
        let mode = if Ok(record) == self.model_record() {
            DwgEntityMode::ModelSpace
        } else if Ok(record) == self.paper_record() {
            DwgEntityMode::PaperSpace
        } else {
            DwgEntityMode::ExplicitOwner
        };
        object.owner_handle = (mode == DwgEntityMode::ExplicitOwner).then_some(record);
        if let Some(body) = entity_body_mut(object) {
            body.common_mut().mode = mode;
        }
    }

    /// 🆕️ Adds a new top-level entity to the block record `record` under a fresh handle.
    pub fn adopt(&mut self, record: u64, mut object: DwgLogicalObject) -> u64 {
        if object.handle == 0 {
            object.handle = self.allocate();
        }
        let handle = object.handle;
        self.place(&mut object, record);
        self.put(object);
        self.adopted.entry(record).or_default().push(handle);
        handle
    }

    /// 🆕️ Adds a sub-entity (vertex, attribute, sequence end) of the entity `owner`.
    pub fn attach(&mut self, owner: u64, mut object: DwgLogicalObject) -> u64 {
        if object.handle == 0 {
            object.handle = self.allocate();
        }
        let handle = object.handle;
        object.owner_handle = Some(owner);
        if let Some(body) = entity_body_mut(&mut object) {
            body.common_mut().mode = DwgEntityMode::ExplicitOwner;
        }
        self.put(object);
        handle
    }

    /// 🗑️ Removes a top-level entity with its sub-entities, extension dictionary, draw-order entry and block back-reference.
    pub fn erase(&mut self, handle: u64) -> Result<(), DwgEditFault> {
        let owner = self.owner_of(handle)?;
        let object = self.require(handle)?;
        let body = entity_body(object).ok_or(DwgEditFault::NotAnEntity)?;
        let inserted = match body {
            DwgEntityBody::Insert(value) => Some(value.block_header_handle),
            DwgEntityBody::MInsert(value) => Some(value.insert.block_header_handle),
            _ => None,
        };
        let children = sub_entities(body);
        let dictionary = object.extension_dictionary_handle;
        self.disowned.entry(owner).or_default().insert(handle);
        self.remove(handle);
        for child in children {
            self.remove(child);
        }
        if let Some(dictionary) = dictionary {
            self.erase_tree(dictionary);
        }
        if let Some(block) = inserted {
            if self.get(block).and_then(block_record).is_some_and(|record| record.insert_backreference_handles.contains(&handle)) {
                self.change(block, |object| {
                    if let Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::BlockHeader(record))) = object.body.as_mut() {
                        record.insert_backreference_handles.retain(|entry| *entry != handle);
                    }
                    Ok(())
                })?;
            }
        }
        if let Some(table) = self.sort_table(owner) {
            let listed = matches!(self.get(table).and_then(|object| object.body.as_ref()), Some(DwgLogicalObjectBody::SortEntitiesTable(value)) if value.entries.iter().any(|entry| entry.entity_handle == handle));
            if listed {
                self.change(table, |object| {
                    if let Some(DwgLogicalObjectBody::SortEntitiesTable(value)) = object.body.as_mut() {
                        value.entries.retain(|entry| entry.entity_handle != handle);
                    }
                    Ok(())
                })?;
            }
        }
        Ok(())
    }

    /// 🌳️ Removes an owned object with everything its dictionaries list.
    pub fn erase_tree(&mut self, root: u64) {
        let mut pending = vec![root];
        while let Some(handle) = pending.pop() {
            let Some(object) = self.get(handle) else { continue };
            if let Some(DwgLogicalObjectBody::Dictionary(dictionary)) = object.body.as_ref() {
                pending.extend(dictionary.entries.iter().map(|entry| entry.handle).filter(|child| self.get(*child).is_some_and(|child| child.owner_handle == Some(handle))));
            }
            pending.extend(object.extension_dictionary_handle);
            self.remove(handle);
        }
    }

    /// 🗂️ The draw-order table of a block record.
    pub fn sort_table(&self, record: u64) -> Option<u64> {
        let dictionary = self.get(record)?.extension_dictionary_handle?;
        match self.get(dictionary)?.body.as_ref()? {
            DwgLogicalObjectBody::Dictionary(value) => value.entries.iter().find(|entry| entry.name == "ACAD_SORTENTS").map(|entry| entry.handle),
            _ => None,
        }
    }

    /// 📚️ The entities a block record owns, as this draft leaves them.
    pub fn members(&self, record: u64) -> Result<Vec<u64>, DwgEditFault> {
        if let Some(order) = self.reordered.get(&record) {
            return Ok(order.clone());
        }
        let owned = &block_record(self.require(record)?).ok_or(DwgEditFault::MissingObject)?.owned_entity_handles;
        let disowned = self.disowned.get(&record);
        Ok(owned.iter().copied().filter(|handle| disowned.is_none_or(|set| !set.contains(handle))).chain(self.adopted.get(&record).into_iter().flatten().copied()).collect())
    }

    pub fn reorder(&mut self, record: u64, order: Vec<u64>) {
        self.disowned.remove(&record);
        self.adopted.remove(&record);
        self.reordered.insert(record, order);
    }

    /// 🎨️ The common data of a new entity: current layer, colour, linetype, linetype scale and lineweight.
    pub fn current_common(&self) -> Result<DwgEntityCommon, DwgEditFault> {
        let relations = &self.header.relations;
        let layer = match self.get(relations.current_layer).and_then(layer_record) {
            Some(_) => relations.current_layer,
            None => self.layer_zero()?,
        };
        self.unlocked(layer)?;
        let index = if relations.handle_seed == 0 && relations.current_layer == 0 { 256 } else { self.header.scalars.current_entity_color_index };
        let color = DwgEntityColor {
            kind: match index {
                256 => DwgEntityColorKind::ByLayer,
                0 => DwgEntityColorKind::ByBlock,
                _ => DwgEntityColorKind::Index,
            },
            index: index.min(256),
            ..Default::default()
        };
        let current = relations.current_linetype;
        let (linetype, linetype_handle) = if current == 0 || current == relations.by_layer_linetype {
            (DwgEntityReferenceMode::ByLayer, None)
        } else if current == relations.by_block_linetype {
            (DwgEntityReferenceMode::ByBlock, None)
        } else if current == relations.continuous_linetype {
            (DwgEntityReferenceMode::Continuous, None)
        } else {
            (DwgEntityReferenceMode::Explicit, Some(current))
        };
        let scale = self.header.scalars.current_entity_linetype_scale;
        let lineweight = match self.header.policy.current_entity_lineweight {
            -1 => 29,
            -2 => 30,
            -3 => 31,
            value @ 0..=211 => lineweight_code(DwgEditLineweight::Millimetres(f64::from(value) / 100.0))?,
            _ => 29,
        };
        Ok(DwgEntityCommon { color, linetype, linetype_handle, linetype_scale: if scale > 0.0 { scale } else { 1.0 }, lineweight, layer_handle: layer, ..Default::default() })
    }

    pub fn layer_named(&self, name: &str) -> Option<u64> {
        self.layer_handles().into_iter().find(|handle| self.get(*handle).and_then(layer_record).is_some_and(|record| same_name(&record.common.name, name)))
    }

    pub fn layer_zero(&self) -> Result<u64, DwgEditFault> {
        self.layer_named("0").ok_or(DwgEditFault::BrokenDocument)
    }

    pub fn layer_handles(&self) -> Vec<u64> {
        self.table_entries(|body| matches!(body, DwgTableControlBody::Layer(_)), self.header.relations.layer_control, new_document_handles::LAYER_CONTROL)
    }

    pub fn control(&self, is: impl Fn(&DwgTableControlBody) -> bool, hinted: u64, fallback: u64) -> Option<u64> {
        let matches = |handle: u64| matches!(self.get(handle).and_then(|object| object.body.as_ref()), Some(DwgLogicalObjectBody::TableControl(body)) if is(body));
        [hinted, fallback].into_iter().find(|handle| matches(*handle)).or_else(|| self.drawing.objects.iter().find(|object| matches!(object.body.as_ref(), Some(DwgLogicalObjectBody::TableControl(body)) if is(body))).map(|object| object.handle))
    }

    pub fn table_entries(&self, is: impl Fn(&DwgTableControlBody) -> bool, hinted: u64, fallback: u64) -> Vec<u64> {
        match self.control(is, hinted, fallback).and_then(|handle| self.get(handle)).and_then(|object| object.body.as_ref()) {
            Some(DwgLogicalObjectBody::TableControl(body)) => body.entry_handles().iter().filter_map(|entry| entry.handle).filter(|handle| self.get(*handle).is_some()).collect(),
            _ => Vec::new(),
        }
    }

    /// 📦️ Packs the collected changes into the granular mutation.
    pub fn finish(mut self) -> DwgEditResult {
        let mut owned = Vec::new();
        let records: HashSet<u64> = self.disowned.keys().chain(self.adopted.keys()).chain(self.reordered.keys()).copied().collect();
        let mut records: Vec<u64> = records.into_iter().filter(|record| !self.gone.contains(record)).collect();
        records.sort_unstable();
        for record in records {
            let Some(base) = self.base(record).and_then(block_record).map(|value| &value.owned_entity_handles).filter(|_| !self.put_rows.contains_key(&record)) else {
                let members = self.members(record)?;
                self.change(record, |object| {
                    if let Some(list) = semio_s_artifact_stdio_dwg_diff::standards::v_ac1024::subsets::any::schema::diff::owned_handles_mut(object) {
                        *list = members;
                    }
                    Ok(())
                })?;
                continue;
            };
            owned.extend(splices(record, base, &self.members(record)?, self.disowned.get(&record), self.adopted.get(&record)));
        }
        let handle_seed = (self.next > self.first_free).then_some(self.next);
        let change = DwgObjectsDiff {
            put: self.puts.into_iter().filter(|object| !self.gone.contains(&object.handle)).map(|object| DwgObjectPut { at: None, object }).collect(),
            removed: self.removed.into_iter().filter(|handle| self.gone.contains(handle)).collect(),
            owned,
            layers: self.layers.filter(|layers| *layers != self.drawing.layers),
            handle_seed,
            current_layer: self.current_layer.filter(|layer| *layer != self.header.relations.current_layer),
        };
        let mutations = if change.is_empty() { Vec::new() } else { vec![DwgMutation::EditObjects(EditObjects::from(change))] };
        Ok(DwgEdit { mutations, selection: self.selection })
    }
}

/// ✂️ The splices turning `base` into `members`: removed runs from the back and appended handles, or one range when the order changed.
fn splices(owner: u64, base: &[u64], members: &[u64], disowned: Option<&HashSet<u64>>, adopted: Option<&Vec<u64>>) -> Vec<DwgOwnedSplice> {
    if disowned.is_none() && adopted.is_none() {
        let head = base.iter().zip(members).take_while(|(a, b)| a == b).count();
        let tail = base[head..].iter().rev().zip(members[head..].iter().rev()).take_while(|(a, b)| a == b).count();
        if head + tail == base.len() && base.len() == members.len() {
            return Vec::new();
        }
        return vec![DwgOwnedSplice { owner, at: head as u32, remove: (base.len() - head - tail) as u32, insert: members[head..members.len() - tail].to_vec() }];
    }
    let mut runs: Vec<DwgOwnedSplice> = Vec::new();
    let mut kept = base.len();
    if let Some(disowned) = disowned {
        for (row, handle) in base.iter().enumerate() {
            if !disowned.contains(handle) {
                continue;
            }
            kept -= 1;
            match runs.last_mut() {
                Some(run) if run.at as usize + run.remove as usize == row => run.remove += 1,
                _ => runs.push(DwgOwnedSplice { owner, at: row as u32, remove: 1, insert: Vec::new() }),
            }
        }
    }
    runs.reverse();
    if let Some(adopted) = adopted {
        runs.push(DwgOwnedSplice { owner, at: kept as u32, remove: 0, insert: adopted.clone() });
    }
    runs
}
//#endregion 🔖️Draft

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
