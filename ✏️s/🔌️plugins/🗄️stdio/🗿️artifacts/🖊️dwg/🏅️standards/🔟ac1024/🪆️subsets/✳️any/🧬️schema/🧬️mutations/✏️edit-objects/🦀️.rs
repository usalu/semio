//! ✏️ `edit-objects` — the granular drawing change: handles removed, objects put and owned-handle splices, plus the layer view and header handles when they move. Its cost and size follow the touched objects, never the drawing.

use super::*;
use semio_s_artifact_stdio_dwg_diff::standards::v_ac1024::subsets::any::schema::diff::{object_position, DwgObjectPut, DwgObjectsDiff, DwgOwnedSplice};
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::schema::snapshot::*;
use semio_s_artifact_stdio_dwg_snapshot_drawing::standards::v_ac1024::subsets::any::schema::snapshot::drawing::geometry::DwgLogicalLayer;

//#region 🔖️Payload
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct EditObjects {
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

impl From<DwgObjectsDiff> for EditObjects {
    fn from(change: DwgObjectsDiff) -> Self {
        Self { put: change.put, removed: change.removed, owned: change.owned, layers: change.layers, handle_seed: change.handle_seed, current_layer: change.current_layer }
    }
}

impl EditObjects {
    /// 🧾️ The payload as the diff part it raises.
    pub fn change(&self) -> DwgObjectsDiff {
        DwgObjectsDiff { put: self.put.clone(), removed: self.removed.clone(), owned: self.owned.clone(), layers: self.layers.clone(), handle_seed: self.handle_seed, current_layer: self.current_layer }
    }

    /// 🪶️ The change without the parts `base` already agrees with.
    fn sparse(&self, base: &DwgSnapshot) -> DwgObjectsDiff {
        let objects = &base.drawing.objects;
        let removed: std::collections::HashSet<u64> = self.removed.iter().copied().collect();
        DwgObjectsDiff {
            put: self.put.iter().filter(|put| removed.contains(&put.object.handle) || object_position(objects, put.object.handle).is_none_or(|row| objects[row] != put.object)).cloned().collect(),
            removed: self.removed.iter().copied().filter(|handle| object_position(objects, *handle).is_some()).collect(),
            owned: self.owned.iter().filter(|splice| splice.remove > 0 || !splice.insert.is_empty()).cloned().collect(),
            layers: self.layers.clone().filter(|layers| *layers != base.drawing.layers),
            handle_seed: self.handle_seed.filter(|seed| *seed != base.header.relations.handle_seed),
            current_layer: self.current_layer.filter(|layer| *layer != base.header.relations.current_layer),
        }
    }
}

impl protocol::MutationKind<DwgSnapshot, DwgMutation> for EditObjects {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "edit", entity: "objects", kind: "edit-objects", record: "EditedObjects" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Edit drawing objects", "Zeichnungsobjekte bearbeiten")
    }
    fn target(&self) -> Vec<String> {
        self.put.iter().map(|put| put.object.handle).chain(self.removed.iter().copied()).map(|handle| handle.to_string()).collect()
    }
}

impl protocol::ColdMutationKind<DwgSnapshot, DwgMutation> for EditObjects {
    fn diff(&self, base: &DwgSnapshot) -> protocol::MutationOutcome<<DwgMutation as protocol::ColdMutation<DwgSnapshot>>::ReferenceDiff> {
        protocol::MutationOutcome::new(DwgDiff { objects: Some(self.sparse(base)).filter(|change| !change.is_empty()), ..DwgDiff::default() })
    }
    fn inverse(&self, base: &DwgSnapshot) -> Result<Vec<DwgMutation>, semio_framework_value::ValueError> {
        let inverse = self.sparse(base).inverse(&base.drawing, &base.header);
        Ok((!inverse.is_empty()).then(|| DwgMutation::EditObjects(inverse.into())).into_iter().collect())
    }
}
//#endregion 🔖️Payload
