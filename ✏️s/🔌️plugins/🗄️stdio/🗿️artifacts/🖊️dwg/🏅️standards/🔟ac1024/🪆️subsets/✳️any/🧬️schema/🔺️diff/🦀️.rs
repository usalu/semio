//! 🔺️ Sparse field-by-field diff for logical DWG document state.

use semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgApplicationHistory;
use semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgApplicationInfo;
use semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgAuxiliaryHeader;
use semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgClass;
use semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgDependency;
use semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgIndexedPreview;
use semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgRevisionHistory;
use semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgSummaryInfo;
use semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::DwgTemplate;
use semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::header::DwgHeaderVariables;
use semio_s_artifact_stdio_dwg_snapshot_drawing::standards::v_ac1024::subsets::any::schema::snapshot::drawing::DwgLogicalDrawing;
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::schema::snapshot::DwgSnapshot;
use semio_s_artifact_stdio_dwg_snapshot_drawing::standards::v_ac1024::subsets::any::schema::snapshot::drawing::geometry::DwgLogicalLayer;
use semio_s_artifact_stdio_dwg_snapshot_objects::{DwgLogicalObject, DwgLogicalObjectBody};
use semio_s_artifact_stdio_dwg_snapshot_objects_tables::DwgTableRecordBody;
use framework_schema::ArtifactSchema;
use protocol::command::DiffAlgebra;
use protocol::{MutationApplyResult, MutationDiff};

//#region 🔖️Objects
/// 📌️ One object a change writes: replaced in place when its handle exists, else inserted at `at`, or at the position its handle orders it to.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct DwgObjectPut {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<u32>,
    pub object: DwgLogicalObject,
}

/// ✂️ A splice of the entity handles one block record owns, so drawing or erasing an entity never carries the whole list.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct DwgOwnedSplice {
    pub owner: u64,
    pub at: u32,
    pub remove: u32,
    pub insert: Vec<u64>,
}

impl DwgOwnedSplice {
    /// ✂️ Splices `handles`, clamped to its bounds.
    pub fn apply(&self, handles: &mut Vec<u64>) {
        let start = (self.at as usize).min(handles.len());
        let end = start.saturating_add(self.remove as usize).min(handles.len());
        handles.splice(start..end, self.insert.iter().copied());
    }

    /// ↩️ Splices `handles` and returns the splice that restores it.
    pub fn apply_reversibly(&self, handles: &mut Vec<u64>) -> Self {
        let start = (self.at as usize).min(handles.len());
        let end = start.saturating_add(self.remove as usize).min(handles.len());
        let removed = handles.splice(start..end, self.insert.iter().copied()).collect();
        Self { owner: self.owner, at: start as u32, remove: self.insert.len() as u32, insert: removed }
    }
}

/// 🧾️ The sparse change of the object graph: handles removed, objects put, owned-handle splices (applied in that order), the layer view and the header's handle seed and current layer.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct DwgObjectsDiff {
    #[value(default)]
    pub put: Vec<DwgObjectPut>,
    #[value(default)]
    pub removed: Vec<u64>,
    #[value(default)]
    pub owned: Vec<DwgOwnedSplice>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub layers: Option<Vec<DwgLogicalLayer>>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub handle_seed: Option<u64>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub current_layer: Option<u64>,
}

/// 🔎️ The row of `handle`: a binary search on the canonical handle order, a scan when the graph is not ordered.
pub fn object_position(objects: &[DwgLogicalObject], handle: u64) -> Option<usize> {
    objects.binary_search_by_key(&handle, |object| object.handle).ok().or_else(|| objects.iter().position(|object| object.handle == handle))
}

/// 📚️ The entity handles a block record owns.
pub fn owned_handles(object: &DwgLogicalObject) -> Option<&Vec<u64>> {
    match object.body.as_ref()? {
        DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::BlockHeader(record)) => Some(&record.owned_entity_handles),
        _ => None,
    }
}

/// 📝️ Mutable access to the entity handles a block record owns.
pub fn owned_handles_mut(object: &mut DwgLogicalObject) -> Option<&mut Vec<u64>> {
    match object.body.as_mut()? {
        DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::BlockHeader(record)) => Some(&mut record.owned_entity_handles),
        _ => None,
    }
}

impl DwgObjectsDiff {
    /// 🕳️ Whether nothing changes.
    pub fn is_empty(&self) -> bool {
        self.put.is_empty() && self.removed.is_empty() && self.owned.is_empty() && self.layers.is_none() && self.handle_seed.is_none() && self.current_layer.is_none()
    }

    /// 🔧️ Applies the graph part in place at the cost of the touched objects.
    pub fn apply_to_drawing(&self, drawing: &mut DwgLogicalDrawing) {
        let objects = &mut drawing.objects;
        if !self.removed.is_empty() {
            let mut rows: Vec<usize> = self.removed.iter().filter_map(|handle| object_position(objects, *handle)).collect();
            rows.sort_unstable();
            rows.dedup();
            if let [row] = rows[..] {
                objects.remove(row);
            } else if let Some(&first) = rows.first() {
                let mut pending = rows.iter().copied().peekable();
                let mut keep = first;
                for row in first..objects.len() {
                    if pending.peek() == Some(&row) {
                        pending.next();
                    } else {
                        objects.swap(keep, row);
                        keep += 1;
                    }
                }
                objects.truncate(keep);
            }
        }
        let mut inserted: Vec<&DwgObjectPut> = Vec::new();
        for put in &self.put {
            match object_position(objects, put.object.handle) {
                Some(row) => objects[row] = put.object.clone(),
                None => inserted.push(put),
            }
        }
        inserted.sort_by_key(|put| (put.at.is_none(), put.at, put.object.handle));
        for put in inserted {
            let row = match put.at {
                Some(at) => (at as usize).min(objects.len()),
                None if objects.last().is_none_or(|last| last.handle < put.object.handle) => objects.len(),
                None => objects.partition_point(|object| object.handle < put.object.handle),
            };
            objects.insert(row, put.object.clone());
        }
        for splice in &self.owned {
            if let Some(handles) = object_position(objects, splice.owner).and_then(|row| owned_handles_mut(&mut objects[row])) {
                splice.apply(handles);
            }
        }
        if let Some(layers) = &self.layers {
            drawing.layers.clone_from(layers);
        }
    }

    /// 🔧️ Applies the header part.
    pub fn apply_to_header(&self, header: &mut DwgHeaderVariables) {
        if let Some(seed) = self.handle_seed {
            header.relations.handle_seed = seed;
        }
        if let Some(layer) = self.current_layer {
            header.relations.current_layer = layer;
        }
    }

    /// ➕️ Composes `other` after `self`.
    pub fn absorb(&mut self, other: Self) {
        for handle in other.removed {
            self.put.retain(|put| put.object.handle != handle);
            self.owned.retain(|splice| splice.owner != handle);
            if !self.removed.contains(&handle) {
                self.removed.push(handle);
            }
        }
        if !other.put.is_empty() {
            let mut rows: std::collections::HashMap<u64, usize> = self.put.iter().enumerate().map(|(row, put)| (put.object.handle, row)).collect();
            let written: std::collections::HashSet<u64> = other.put.iter().map(|put| put.object.handle).collect();
            self.owned.retain(|splice| !written.contains(&splice.owner));
            for put in other.put {
                match rows.get(&put.object.handle) {
                    Some(&row) => self.put[row].object = put.object,
                    None => {
                        rows.insert(put.object.handle, self.put.len());
                        self.put.push(put);
                    }
                }
            }
        }
        for splice in other.owned {
            match self.put.iter_mut().find(|put| put.object.handle == splice.owner) {
                Some(put) => {
                    if let Some(handles) = owned_handles_mut(&mut put.object) {
                        splice.apply(handles);
                    }
                }
                None => self.owned.push(splice),
            }
        }
        if other.layers.is_some() {
            self.layers = other.layers;
        }
        if other.handle_seed.is_some() {
            self.handle_seed = other.handle_seed;
        }
        if other.current_layer.is_some() {
            self.current_layer = other.current_layer;
        }
    }

    /// 🔁️ The change that restores `drawing` and `header` after `self` was applied to them.
    pub fn inverse(&self, drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables) -> Self {
        let objects = &drawing.objects;
        let mut inverse = Self::default();
        let mut ordered = None;
        let mut touched = std::collections::HashSet::new();
        for handle in self.removed.iter().copied() {
            let Some(row) = object_position(objects, handle) else { continue };
            if !touched.insert(handle) {
                continue;
            }
            let ordered = *ordered.get_or_insert_with(|| objects.is_sorted_by_key(|object| object.handle));
            inverse.put.push(DwgObjectPut { at: (!ordered).then_some(row as u32), object: objects[row].clone() });
        }
        for put in &self.put {
            let handle = put.object.handle;
            match object_position(objects, handle) {
                Some(row) => {
                    if objects[row] != put.object && touched.insert(handle) {
                        inverse.put.push(DwgObjectPut { at: None, object: objects[row].clone() });
                    }
                }
                None => inverse.removed.push(handle),
            }
        }
        let mut lists: std::collections::HashMap<u64, Vec<u64>> = std::collections::HashMap::new();
        for splice in &self.owned {
            if touched.contains(&splice.owner) || inverse.removed.contains(&splice.owner) {
                continue;
            }
            let Some(base) = object_position(objects, splice.owner).and_then(|row| owned_handles(&objects[row])) else { continue };
            inverse.owned.push(splice.apply_reversibly(lists.entry(splice.owner).or_insert_with(|| base.clone())));
        }
        inverse.owned.reverse();
        inverse.layers = self.layers.as_ref().filter(|layers| **layers != drawing.layers).map(|_| drawing.layers.clone());
        inverse.handle_seed = self.handle_seed.filter(|seed| *seed != header.relations.handle_seed).map(|_| header.relations.handle_seed);
        inverse.current_layer = self.current_layer.filter(|layer| *layer != header.relations.current_layer).map(|_| header.relations.current_layer);
        inverse
    }
}
//#endregion 🔖️Objects

//#region 🔖️Diff
/// 🔺️ Diff for `stdio.dwg`; schema identity is intentionally immutable.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, ArtifactSchema, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
#[artifact_schema(id = "s.stdio.dwg.diff")]
pub struct DwgDiff {
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub maintenance_version: Option<u8>,
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub codepage: Option<u16>,
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub drawing: Option<DwgLogicalDrawing>,
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub header: Option<DwgHeaderVariables>,
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub classes: Option<Vec<DwgClass>>,
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub dependencies: Option<Vec<DwgDependency>>,
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<DwgSummaryInfo>,
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub application: Option<DwgApplicationInfo>,
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<DwgTemplate>,
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub auxiliary_header: Option<DwgAuxiliaryHeader>,
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub revision_history: Option<DwgRevisionHistory>,
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub preview: Option<DwgIndexedPreview>,
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub application_history: Option<DwgApplicationHistory>,
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub objects: Option<DwgObjectsDiff>,
}

impl MutationDiff<DwgSnapshot> for DwgDiff {}

impl protocol::ColdMutationDiff<DwgSnapshot> for DwgDiff {
    /// ➕️ Coalesces sequential field replacements with last-write-wins semantics.
    fn absorb(&mut self, other: Self) {
        if other.version.is_some() {
            self.version = other.version;
        }
        if other.maintenance_version.is_some() {
            self.maintenance_version = other.maintenance_version;
        }
        if other.codepage.is_some() {
            self.codepage = other.codepage;
        }
        if let Some(drawing) = other.drawing {
            self.drawing = Some(drawing);
            if let Some(objects) = self.objects.as_mut() {
                *objects = DwgObjectsDiff { handle_seed: objects.handle_seed, current_layer: objects.current_layer, ..Default::default() };
            }
        }
        if let Some(header) = other.header {
            self.header = Some(header);
            if let Some(objects) = self.objects.as_mut() {
                objects.handle_seed = None;
                objects.current_layer = None;
            }
        }
        if let Some(mut objects) = other.objects {
            if let Some(drawing) = self.drawing.as_mut() {
                objects.apply_to_drawing(drawing);
                objects = DwgObjectsDiff { handle_seed: objects.handle_seed, current_layer: objects.current_layer, ..Default::default() };
            }
            if let Some(header) = self.header.as_mut() {
                objects.apply_to_header(header);
                objects.handle_seed = None;
                objects.current_layer = None;
            }
            self.objects.get_or_insert_with(Default::default).absorb(objects);
        }
        self.objects = self.objects.take().filter(|objects| !objects.is_empty());
        if other.classes.is_some() {
            self.classes = other.classes;
        }
        if other.dependencies.is_some() {
            self.dependencies = other.dependencies;
        }
        if other.summary.is_some() {
            self.summary = other.summary;
        }
        if other.application.is_some() {
            self.application = other.application;
        }
        if other.template.is_some() {
            self.template = other.template;
        }
        if other.auxiliary_header.is_some() {
            self.auxiliary_header = other.auxiliary_header;
        }
        if other.revision_history.is_some() {
            self.revision_history = other.revision_history;
        }
        if other.preview.is_some() {
            self.preview = other.preview;
        }
        if other.application_history.is_some() {
            self.application_history = other.application_history;
        }
    }

    fn apply(&self, unpublished: &mut DwgSnapshot, _capability: protocol::ApplyCapability) -> MutationApplyResult<()> {
        if let Some(value) = &self.version {
            unpublished.version.clone_from(value);
        }
        if let Some(value) = self.maintenance_version {
            unpublished.maintenance_version = value;
        }
        if let Some(value) = self.codepage {
            unpublished.codepage = value;
        }
        if let Some(value) = &self.drawing {
            unpublished.drawing.clone_from(value);
        }
        if let Some(value) = &self.header {
            unpublished.header.clone_from(value);
        }
        if let Some(value) = &self.classes {
            unpublished.classes.clone_from(value);
        }
        if let Some(value) = &self.dependencies {
            unpublished.dependencies.clone_from(value);
        }
        if let Some(value) = &self.summary {
            unpublished.summary.clone_from(value);
        }
        if let Some(value) = &self.application {
            unpublished.application.clone_from(value);
        }
        if let Some(value) = &self.template {
            unpublished.template.clone_from(value);
        }
        if let Some(value) = &self.auxiliary_header {
            unpublished.auxiliary_header.clone_from(value);
        }
        if let Some(value) = &self.revision_history {
            unpublished.revision_history.clone_from(value);
        }
        if let Some(value) = &self.preview {
            unpublished.preview.clone_from(value);
        }
        if let Some(value) = &self.application_history {
            unpublished.application_history.clone_from(value);
        }
        if let Some(objects) = &self.objects {
            objects.apply_to_drawing(&mut unpublished.drawing);
            objects.apply_to_header(&mut unpublished.header);
        }
        Ok(())
    }
}

impl DiffAlgebra<DwgSnapshot> for DwgDiff {
    fn is_empty(&self) -> bool {
        self.version.is_none()
            && self.maintenance_version.is_none()
            && self.codepage.is_none()
            && self.drawing.is_none()
            && self.header.is_none()
            && self.classes.is_none()
            && self.dependencies.is_none()
            && self.summary.is_none()
            && self.application.is_none()
            && self.template.is_none()
            && self.auxiliary_header.is_none()
            && self.revision_history.is_none()
            && self.preview.is_none()
            && self.application_history.is_none()
            && self.objects.as_ref().is_none_or(DwgObjectsDiff::is_empty)
    }
}

impl protocol::ColdDiffAlgebra<DwgSnapshot> for DwgDiff {
    /// 🔁️ Concrete diff-level undo: every field this diff replaces is replaced back by the value `base` carries, and a field it leaves alone stays untouched.
    fn inverse(&self, base: &DwgSnapshot) -> Self {
        DwgDiff {
            version: restore(&self.version, &base.version),
            maintenance_version: restore(&self.maintenance_version, &base.maintenance_version),
            codepage: restore(&self.codepage, &base.codepage),
            drawing: restore(&self.drawing, &base.drawing),
            header: restore(&self.header, &base.header),
            classes: restore(&self.classes, &base.classes),
            dependencies: restore(&self.dependencies, &base.dependencies),
            summary: restore(&self.summary, &base.summary),
            application: restore(&self.application, &base.application),
            template: restore(&self.template, &base.template),
            auxiliary_header: restore(&self.auxiliary_header, &base.auxiliary_header),
            revision_history: restore(&self.revision_history, &base.revision_history),
            preview: restore(&self.preview, &base.preview),
            application_history: restore(&self.application_history, &base.application_history),
            objects: self.objects.as_ref().map(|objects| objects.inverse(&base.drawing, &base.header)).filter(|objects| !objects.is_empty()),
        }
    }
}
//#endregion 🔖️Diff

/// 🏷️ `SetVersionInfo`'s next state: `base` with the preamble triple replaced and every other field untouched.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn version_info_next(base: &DwgSnapshot, version: &str, maintenance_version: u8, codepage: u16) -> DwgSnapshot {
    DwgSnapshot { version: version.to_string(), maintenance_version, codepage, ..base.clone() }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn diff_set_version_info(base: &DwgSnapshot, version: &str, maintenance_version: u8, codepage: u16) -> DwgDiff {
    DwgDiff {
        version: (base.version != version).then(|| version.to_string()),
        maintenance_version: (base.maintenance_version != maintenance_version).then_some(maintenance_version),
        codepage: (base.codepage != codepage).then_some(codepage),
        ..DwgDiff::default()
    }
}

/// ↩️ The field value that undoes a replacement: `base`'s own value when the diff really changes it.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn restore<T: Clone + PartialEq>(change: &Option<T>, base: &T) -> Option<T> {
    change.as_ref().filter(|value| *value != base).map(|_| base.clone())
}

//#endregion 🔖️MutationDiffBuilders

//#region 🔖️DemoCases
/// 🎬️ Representative empty, full logical, and version-info diffs.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn demo_diff_cases() -> Vec<DwgDiff> {
    vec![
        DwgDiff::default(),
        DwgDiff {
            version: Some("AC1032".into()),
            maintenance_version: Some(9),
            codepage: Some(65001),
            drawing: Some(DwgLogicalDrawing::default()),
            header: Some(DwgHeaderVariables::default()),
            classes: Some(vec![DwgClass { number: 500, dxf_name: "ACDBPLACEHOLDER".into(), ..Default::default() }]),
            dependencies: Some(vec![DwgDependency { feature: "xref".into(), relative_path: "site.dwg".into(), ..Default::default() }]),
            summary: Some(DwgSummaryInfo { title: "Architectural".into(), ..Default::default() }),
            application: Some(DwgApplicationInfo { product: "AutoCAD".into(), ..Default::default() }),
            template: Some(DwgTemplate::default()),
            auxiliary_header: Some(DwgAuxiliaryHeader::default()),
            revision_history: Some(DwgRevisionHistory::default()),
            preview: Some(DwgIndexedPreview::default()),
            application_history: Some(DwgApplicationHistory::default()),
            objects: Some(DwgObjectsDiff { put: vec![DwgObjectPut { at: Some(1), object: DwgLogicalObject { handle: 42, ..Default::default() } }], removed: vec![43], owned: vec![DwgOwnedSplice { owner: 31, at: 0, remove: 1, insert: vec![42] }], layers: Some(vec![DwgLogicalLayer { name: "0".into(), color: 7 }]), handle_seed: Some(44), current_layer: Some(16) }),
        },
        diff_set_version_info(&semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::schema::snapshot::demo_dwg_snapshot(), "AC1024", 2, 30),
    ]
}
//#endregion 🔖️DemoCases

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
