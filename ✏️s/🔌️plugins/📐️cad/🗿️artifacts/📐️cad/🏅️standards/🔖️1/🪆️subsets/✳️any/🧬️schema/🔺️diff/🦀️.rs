//! 🧬️ Cad diff schema — sparse field delta over the artifact.

extern crate semio_os_kernel as protocol;
extern crate semio_framework_schema as framework_schema;

//#region 🧩️Modules
#[path = "."]
pub mod standards {
    #[path = "."]
    pub mod v1 {
        #[path = "."]
        pub mod subsets {
            #[path = "."]
            pub mod any {
                #[path = "."]
                pub mod io {
                    #[path = "."]
                    pub mod component {
                        #[path = "."]
                        pub mod binary {
                            #[path = "../../🚪️io/💾️binary/🔺️diff/🦀️.rs"]
                            pub mod diff;
                        }
                        #[path = "."]
                        pub mod text {
                            #[path = "../../🚪️io/📝️text/🔺️diff/🦀️.rs"]
                            pub mod diff;
                        }
                    }
                    pub use component::*;
                }
            }
        }
    }
}
//#endregion 🧩️Modules

use semio_s_artifact_cad_cad_model::{snapshot::CadBrepChild, snapshot::CadDrawingChild, snapshot::CadModelChild, snapshot::CadNode, snapshot::CadReference, snapshot::CadLayer, snapshot::CadAnnotation, snapshot::CadConstructionPlane};
use framework_schema::ArtifactSchema;
use semio_framework_value_derive::{FromValue, ToValue};
use std::collections::BTreeMap;

//#region 🔖️Diff
/// 🔺️ Sparse field delta for the cad artifact; persistent entries apply via [`MutationDiff`](protocol::MutationDiff).
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, ArtifactSchema, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default, deny_unknown_fields)]
#[artifact_schema(id = "s.cad.cad")]
pub struct CadDiff {
    #[state(artifact)]
    pub schema: Option<String>,
    #[state(artifact)]
    pub id: Option<String>,
    #[state(artifact)]
    pub shape_model: Option<CadModelSlot>,
    #[state(artifact)]
    pub building_model: Option<CadModelSlot>,
    #[state(artifact)]
    pub energy_model: Option<CadModelSlot>,
    #[state(artifact)]
    pub structure_classic_model: Option<CadModelSlot>,
    #[state(artifact)]
    pub drawings: Option<CadDrawingsDelta>,
    #[state(artifact)]
    pub breps: Option<CadBrepsDelta>,
    #[state(artifact)]
    pub references_by_model_definition_id: Option<BTreeMap<String, CadReferencesDelta>>,
    #[state(artifact)]
    pub nodes: Option<CadNodesDelta>,
    #[state(artifact)]
    #[value(skip_serializing_if = "Option::is_none")]
    pub annotations: Option<CadAnnotationsDelta>,
    #[state(artifact)]
    #[value(skip_serializing_if = "Option::is_none")]
    pub construction_planes: Option<CadConstructionPlanesDelta>,
    #[state(artifact)]
    #[value(skip_serializing_if = "Option::is_none")]
    pub layers: Option<CadLayersDelta>,
}
//#endregion 🔖️Diff

//#region 🔖️DeltaHelpers

/// 🧱️ Explicit replacement of one fixed model slot: preserves an untouched slot (absent) apart from a cleared one (`child: None`),
/// which a bare `Option<Option<_>>` would collapse on the wire.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase", default)]
pub struct CadModelSlot {
    pub child: Option<CadModelChild>,
}

protocol::list_delta! {
    /// 🧩 Positional delta for nodes (`protocol::list_delta`).
    pub CadNodesDelta { removal: CadNodeRemoval, insertion: CadNodeInsertion, relocation: CadNodeRelocation, modification: CadNodeModification, row: CadNode, patch: CadNodePatch, list: Vec<CadNode>, key: String = by CadNodeKeys }
}

/// 🔑️ Keys the foreign `CadNode` rows of their list delta by `id`.
pub(crate) struct CadNodeKeys;

impl protocol::list_delta::KeyOf<CadNode> for CadNodeKeys {
    type Key = String;
    fn key_of(row: &CadNode) -> String { row.id.clone() }
}

protocol::list_delta! {
    /// 📎 Positional delta for one model's reference list (`protocol::list_delta`).
    pub CadReferencesDelta { removal: CadReferenceRemoval, insertion: CadReferenceInsertion, relocation: CadReferenceRelocation, modification: CadReferenceModification, row: CadReference, patch: CadReferencePatch, list: Vec<CadReference>, key: String = by CadReferenceKeys }
}

/// 🔑️ Keys the foreign `CadReference` rows of their list delta by `id`.
pub(crate) struct CadReferenceKeys;

impl protocol::list_delta::KeyOf<CadReference> for CadReferenceKeys {
    type Key = String;
    fn key_of(row: &CadReference) -> String { row.id.clone() }
}

/// 🔑️ Keys annotation rows by `id`.
pub(crate) struct CadAnnotationKeys;

impl protocol::list_delta::KeyOf<CadAnnotation> for CadAnnotationKeys {
    type Key = String;
    fn key_of(row: &CadAnnotation) -> String { row.id.clone() }
}

/// 🔑️ Keys construction plane rows by `id`.
pub(crate) struct CadConstructionPlaneKeys;

impl protocol::list_delta::KeyOf<CadConstructionPlane> for CadConstructionPlaneKeys {
    type Key = String;
    fn key_of(row: &CadConstructionPlane) -> String { row.id.clone() }
}

protocol::plain_list_delta! {
    /// 🗒️ Positional delta for `annotations`; an edit removes the row and inserts it again at its index.
    pub CadAnnotationsDelta { removal: CadAnnotationRemoval, insertion: CadAnnotationInsertion, relocation: CadAnnotationRelocation, row: CadAnnotation, list: Vec<CadAnnotation>, key: String = by CadAnnotationKeys }
}

protocol::plain_list_delta! {
    /// 📐️ Positional delta for `constructionPlanes`.
    pub CadConstructionPlanesDelta { removal: CadConstructionPlaneRemoval, insertion: CadConstructionPlaneInsertion, relocation: CadConstructionPlaneRelocation, row: CadConstructionPlane, list: Vec<CadConstructionPlane>, key: String = by CadConstructionPlaneKeys }
}

protocol::list_delta! {
    /// 🗂️ Positional delta for the ordered layers (`protocol::list_delta`).
    pub CadLayersDelta { removal: CadLayerRemoval, insertion: CadLayerInsertion, relocation: CadLayerRelocation, modification: CadLayerModification, row: CadLayer, patch: CadLayerPatch, list: Vec<CadLayer>, key: String = by CadLayerKeys }
}

/// 🔑️ Keys the foreign `CadLayer` rows of their list delta by `id`.
pub(crate) struct CadLayerKeys;

impl protocol::list_delta::KeyOf<CadLayer> for CadLayerKeys {
    type Key = String;
    fn key_of(row: &CadLayer) -> String { row.id.clone() }
}

/// 🔑️ Keys the foreign drawing child rows by their child id.
pub(crate) struct CadDrawingKeys;

impl protocol::list_delta::KeyOf<CadDrawingChild> for CadDrawingKeys {
    type Key = String;
    fn key_of(row: &CadDrawingChild) -> String { row.child_id.clone() }
}

/// 🔑️ Keys the foreign brep child rows by their child id.
pub(crate) struct CadBrepKeys;

impl protocol::list_delta::KeyOf<CadBrepChild> for CadBrepKeys {
    type Key = String;
    fn key_of(row: &CadBrepChild) -> String { row.child_id.clone() }
}

protocol::plain_list_delta! {
    /// 🧩️ Positional delta for the `drawings` composed CHILD COLLECTION (`protocol::list_delta`).
    pub CadDrawingsDelta { removal: CadDrawingRemoval, insertion: CadDrawingInsertion, relocation: CadDrawingRelocation, row: CadDrawingChild, list: Vec<CadDrawingChild>, key: String = by CadDrawingKeys }
}

protocol::plain_list_delta! {
    /// 🧊️ Positional delta for the ordered `breps` topology sibling collection (`protocol::list_delta`).
    pub CadBrepsDelta { removal: CadBrepRemoval, insertion: CadBrepInsertion, relocation: CadBrepRelocation, row: CadBrepChild, list: Vec<CadBrepChild>, key: String = by CadBrepKeys }
}
//#endregion 🔖️DeltaHelpers

//#region 🔖️Rows
use semio_s_artifact_cad_cad_model::snapshot::CadSnapshot;
use protocol::list_delta::RowPatch;
use protocol::MutationDiff;

impl RowPatch<CadNode> for CadNodePatch {
    fn commit_into(&self, row: &mut CadNode, _capability: protocol::ApplyCapability) -> Result<(), protocol::MutationApplyError> {
        patch_node(row, self);
        Ok(())
    }

    fn absorb(&mut self, later: Self) {
        merge_node_patch(self, later);
    }

    fn inverse(&self, row: &CadNode) -> Self {
        invert_node_patch(self, row)
    }

    fn is_empty(&self) -> bool {
        *self == CadNodePatch::default()
    }
}

impl RowPatch<CadReference> for CadReferencePatch {
    fn commit_into(&self, row: &mut CadReference, _capability: protocol::ApplyCapability) -> Result<(), protocol::MutationApplyError> {
        patch_reference(row, self);
        Ok(())
    }

    fn absorb(&mut self, later: Self) {
        merge_reference_patch(self, later);
    }

    fn inverse(&self, row: &CadReference) -> Self {
        invert_reference_patch(self, row)
    }

    fn is_empty(&self) -> bool {
        *self == CadReferencePatch::default()
    }
}

impl RowPatch<CadLayer> for CadLayerPatch {
    fn commit_into(&self, row: &mut CadLayer, _capability: protocol::ApplyCapability) -> Result<(), protocol::MutationApplyError> {
        if let Some(name) = &self.name {
            row.name = name.clone();
        }
        if let Some(color) = &self.color {
            row.color = color.value.clone();
        }
        if let Some(material) = &self.material {
            row.material = material.value.clone();
        }
        if let Some(hidden) = self.hidden {
            row.hidden = hidden;
        }
        if let Some(locked) = self.locked {
            row.locked = locked;
        }
        Ok(())
    }

    fn absorb(&mut self, later: Self) {
        if later.name.is_some() {
            self.name = later.name;
        }
        if later.color.is_some() {
            self.color = later.color;
        }
        if later.material.is_some() {
            self.material = later.material;
        }
        if later.hidden.is_some() {
            self.hidden = later.hidden;
        }
        if later.locked.is_some() {
            self.locked = later.locked;
        }
    }

    fn inverse(&self, row: &CadLayer) -> Self {
        Self {
            name: self.name.as_ref().map(|_| row.name.clone()),
            color: self.color.as_ref().map(|_| CadTextSet { value: row.color.clone() }),
            material: self.material.as_ref().map(|_| CadTextSet { value: row.material.clone() }),
            hidden: self.hidden.map(|_| row.hidden),
            locked: self.locked.map(|_| row.locked),
        }
    }

    fn is_empty(&self) -> bool {
        *self == CadLayerPatch::default()
    }
}

fn patch_node(node: &mut CadNode, patch: &CadNodePatch) {
    if let Some(label) = &patch.label {
        node.label = label.clone();
    }
}

fn merge_node_patch(existing: &mut CadNodePatch, incoming: CadNodePatch) {
    if incoming.label.is_some() {
        existing.label = incoming.label;
    }
}

fn invert_node_patch(patch: &CadNodePatch, base: &CadNode) -> CadNodePatch {
    CadNodePatch { label: patch.label.as_ref().map(|_| base.label.clone()) }
}


fn patch_reference(reference: &mut CadReference, patch: &CadReferencePatch) {
    if let Some(source_url) = &patch.source_url {
        reference.source_url = source_url.clone();
    }
    if let Some(media_kind) = &patch.media_kind {
        reference.media_kind = media_kind.clone();
    }
    if let Some(origin) = patch.origin {
        reference.origin = origin;
    }
    if let Some(orientation) = &patch.orientation {
        reference.orientation = orientation.value;
    }
    if let Some(scale) = &patch.scale {
        reference.scale = scale.value;
    }
    if let Some(width_world) = patch.width_world {
        reference.width_world = width_world;
    }
    if let Some(hidden) = patch.hidden {
        reference.hidden = hidden;
    }
    if let Some(locked) = patch.locked {
        reference.locked = locked;
    }
    if let Some(opacity) = &patch.opacity {
        reference.opacity = opacity.value;
    }
}

fn merge_reference_patch(existing: &mut CadReferencePatch, incoming: CadReferencePatch) {
    macro_rules! take {
        ($field:ident) => {
            if incoming.$field.is_some() {
                existing.$field = incoming.$field;
            }
        };
    }
    take!(source_url);
    take!(media_kind);
    take!(origin);
    take!(orientation);
    take!(scale);
    take!(width_world);
    take!(hidden);
    take!(locked);
    take!(opacity);
}

fn invert_reference_patch(patch: &CadReferencePatch, base: &CadReference) -> CadReferencePatch {
    CadReferencePatch {
        source_url: patch.source_url.as_ref().map(|_| base.source_url.clone()),
        media_kind: patch.media_kind.as_ref().map(|_| base.media_kind.clone()),
        origin: patch.origin.map(|_| base.origin),
        orientation: patch.orientation.as_ref().map(|_| CadOrientationSet { value: base.orientation }),
        scale: patch.scale.as_ref().map(|_| CadScaleSet { value: base.scale }),
        width_world: patch.width_world.map(|_| base.width_world),
        hidden: patch.hidden.map(|_| base.hidden),
        locked: patch.locked.map(|_| base.locked),
        opacity: patch.opacity.as_ref().map(|_| CadOpacitySet { value: base.opacity }),
    }
}


//#endregion 🔖️Rows

//#region 🔖️Apply
impl MutationDiff<CadSnapshot> for CadDiff {}

impl protocol::ColdMutationDiff<CadSnapshot> for CadDiff {
    fn absorb(&mut self, other: Self) {
        macro_rules! take {
            ($field:ident) => {
                if other.$field.is_some() {
                    self.$field = other.$field;
                }
            };
        }
        take!(schema);
        take!(id);
        take!(shape_model);
        take!(building_model);
        take!(energy_model);
        take!(structure_classic_model);
        match (&mut self.drawings, other.drawings) {
            (Some(dst), Some(src)) => dst.absorb(src),
            (None, Some(src)) => self.drawings = Some(src),
            _ => {}
        }
        match (&mut self.breps, other.breps) {
            (Some(dst), Some(src)) => dst.absorb(src),
            (None, Some(src)) => self.breps = Some(src),
            _ => {}
        }
        if let Some(incoming) = other.references_by_model_definition_id {
            let models = self.references_by_model_definition_id.get_or_insert_with(BTreeMap::new);
            for (model, src) in incoming {
                match models.get_mut(&model) {
                    Some(dst) => dst.absorb(src),
                    None => {
                        models.insert(model, src);
                    }
                }
            }
        }
        match (&mut self.nodes, other.nodes) {
            (Some(dst), Some(src)) => dst.absorb(src),
            (None, Some(src)) => self.nodes = Some(src),
            _ => {}
        }
        match (&mut self.layers, other.layers) {
            (Some(dst), Some(src)) => dst.absorb(src),
            (None, Some(src)) => self.layers = Some(src),
            _ => {}
        }
        if self.layers.as_ref().is_some_and(CadLayersDelta::is_empty) {
            self.layers = None;
        }
        match (&mut self.annotations, other.annotations) {
            (Some(dst), Some(src)) => dst.absorb(src),
            (None, Some(src)) => self.annotations = Some(src),
            _ => {}
        }
        match (&mut self.construction_planes, other.construction_planes) {
            (Some(dst), Some(src)) => dst.absorb(src),
            (None, Some(src)) => self.construction_planes = Some(src),
            _ => {}
        }
        if self.annotations.as_ref().is_some_and(CadAnnotationsDelta::is_empty) {
            self.annotations = None;
        }
        if self.construction_planes.as_ref().is_some_and(CadConstructionPlanesDelta::is_empty) {
            self.construction_planes = None;
        }
        if self.drawings.as_ref().is_some_and(CadDrawingsDelta::is_empty) {
            self.drawings = None;
        }
        if self.breps.as_ref().is_some_and(CadBrepsDelta::is_empty) {
            self.breps = None;
        }
        if self.nodes.as_ref().is_some_and(CadNodesDelta::is_empty) {
            self.nodes = None;
        }
        if let Some(models) = self.references_by_model_definition_id.as_mut() {
            models.retain(|_, delta| !delta.is_empty());
            if models.is_empty() {
                self.references_by_model_definition_id = None;
            }
        }
    }

    fn apply(&self, unpublished: &mut CadSnapshot, capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let snapshot = &*unpublished;
        let mut next = snapshot.clone();
        if let Some(schema) = &self.schema {
            next.schema = schema.clone();
        }
        if let Some(id) = &self.id {
            next.id = id.clone();
        }
        if let Some(slot) = &self.shape_model {
            next.shape_model = slot.child.clone();
        }
        if let Some(slot) = &self.building_model {
            next.building_model = slot.child.clone();
        }
        if let Some(slot) = &self.energy_model {
            next.energy_model = slot.child.clone();
        }
        if let Some(slot) = &self.structure_classic_model {
            next.structure_classic_model = slot.child.clone();
        }
        if let Some(delta) = &self.drawings {
            next.drawings = delta.commit_onto(&next.drawings, capability).map_err(|error| error.under(["drawings"]))?;
        }
        if let Some(delta) = &self.breps {
            next.breps = delta.commit_onto(&next.breps, capability).map_err(|error| error.under(["breps"]))?;
        }
        if let Some(models) = &self.references_by_model_definition_id {
            for (model, delta) in models {
                let existing = next.references_by_model_definition_id.get(model).cloned().unwrap_or_default();
                let rows = delta.commit_onto(&existing, capability).map_err(|error| error.under(["referencesByModelDefinitionId".to_string(), model.clone()]))?;
                if rows.is_empty() {
                    next.references_by_model_definition_id.remove(model);
                } else {
                    next.references_by_model_definition_id.insert(model.clone(), rows);
                }
            }
        }
        if let Some(delta) = &self.nodes {
            next.nodes = delta.commit_onto(&next.nodes, capability).map_err(|error| error.under(["nodes"]))?;
        }
        if let Some(delta) = &self.layers {
            next.layers = delta.commit_onto(&next.layers, capability).map_err(|error| error.under(["layers"]))?;
        }
        if let Some(delta) = &self.annotations {
            next.annotations = delta.commit_onto(&next.annotations, capability).map_err(|error| error.under(["annotations"]))?;
        }
        if let Some(delta) = &self.construction_planes {
            next.construction_planes = delta.commit_onto(&next.construction_planes, capability).map_err(|error| error.under(["constructionPlanes"]))?;
        }
        *unpublished = next;
        Ok(())
    }
}

impl protocol::DiffAlgebra<CadSnapshot> for CadDiff {
    fn is_empty(&self) -> bool {
        self.schema.is_none()
            && self.id.is_none()
            && self.shape_model.is_none()
            && self.building_model.is_none()
            && self.energy_model.is_none()
            && self.structure_classic_model.is_none()
            && self.drawings.as_ref().is_none_or(CadDrawingsDelta::is_empty)
            && self.breps.as_ref().is_none_or(CadBrepsDelta::is_empty)
            && self.references_by_model_definition_id.as_ref().is_none_or(|models| models.values().all(CadReferencesDelta::is_empty))
            && self.nodes.as_ref().is_none_or(CadNodesDelta::is_empty)
            && self.layers.as_ref().is_none_or(CadLayersDelta::is_empty)
            && self.annotations.as_ref().is_none_or(CadAnnotationsDelta::is_empty)
            && self.construction_planes.as_ref().is_none_or(CadConstructionPlanesDelta::is_empty)
    }
}

impl protocol::ColdDiffAlgebra<CadSnapshot> for CadDiff {
    fn inverse(&self, base: &CadSnapshot) -> Self {
        Self {
            schema: self.schema.as_ref().map(|_| base.schema.clone()),
            id: self.id.as_ref().map(|_| base.id.clone()),
            shape_model: self.shape_model.as_ref().map(|_| CadModelSlot { child: base.shape_model.clone() }),
            building_model: self.building_model.as_ref().map(|_| CadModelSlot { child: base.building_model.clone() }),
            energy_model: self.energy_model.as_ref().map(|_| CadModelSlot { child: base.energy_model.clone() }),
            structure_classic_model: self.structure_classic_model.as_ref().map(|_| CadModelSlot { child: base.structure_classic_model.clone() }),
            drawings: self.drawings.as_ref().map(|delta| delta.inverse(&base.drawings)),
            breps: self.breps.as_ref().map(|delta| delta.inverse(&base.breps)),
            references_by_model_definition_id: self.references_by_model_definition_id.as_ref().map(|models| {
                let none = Vec::new();
                models
                    .iter()
                    .map(|(model, delta)| {
                        let existing = base.references_by_model_definition_id.get(model).unwrap_or(&none);
                        (model.clone(), delta.inverse(existing))
                    })
                    .collect()
            }),
            nodes: self.nodes.as_ref().map(|delta| delta.inverse(&base.nodes)),
            layers: self.layers.as_ref().map(|delta| delta.inverse(&base.layers)),
            annotations: self.annotations.as_ref().map(|delta| delta.inverse(&base.annotations)),
            construction_planes: self.construction_planes.as_ref().map(|delta| delta.inverse(&base.construction_planes)),
        }
    }
}
//#endregion 🔖️Apply


//#region 🔖️InternalPatches
/// 🩹 Option-bag field delta for [`crate::CadNode`] — INTERNAL diff-construction glue only.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct CadNodePatch {
    pub label: Option<String>,
}
/// 🩹 Option-bag field delta for [`crate::snapshot::CadLayer`] — INTERNAL diff-construction glue only.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct CadLayerPatch {
    pub name: Option<String>,
    pub color: Option<CadTextSet>,
    pub material: Option<CadTextSet>,
    pub hidden: Option<bool>,
    pub locked: Option<bool>,
}
/// 🏷️ Explicit set-or-clear of an optional text field (an absent patch field leaves it untouched).
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct CadTextSet {
    pub value: Option<String>,
}
/// 🩹 Option-bag field delta for [`crate::CadReference`] — INTERNAL diff-construction glue only.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct CadReferencePatch {
    pub source_url: Option<String>,
    pub media_kind: Option<String>,
    pub origin: Option<[f64; 3]>,
    pub orientation: Option<CadOrientationSet>,
    pub scale: Option<CadScaleSet>,
    pub width_world: Option<f64>,
    pub hidden: Option<bool>,
    pub locked: Option<bool>,
    pub opacity: Option<CadOpacitySet>,
}
/// 🧭️ Explicit set-or-clear of a reference's orientation (an absent patch field leaves it untouched).
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct CadOrientationSet {
    pub value: Option<[f64; 4]>,
}
/// 📐️ Explicit set-or-clear of a reference's scale.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct CadScaleSet {
    pub value: Option<f64>,
}
/// 🌫️ Explicit set-or-clear of a reference's opacity.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct CadOpacitySet {
    pub value: Option<f64>,
}
//#endregion 🔖️InternalPatches

/// 🔺️ The diff facet's schema leaves (rust, typescript, graphql, json schema, proto).
pub const DIFF_LEAVES: semio_framework_schema_registry::FacetLeaves = semio_framework_schema_registry::FacetLeaves { rust: include_str!("🦀️.rs"), typescript: include_str!("🟦️.ts"), graphql: include_str!("🔗️.graphql"), json_schema: include_str!("🔣️.json"), proto: include_str!("🛰️.proto"), };
