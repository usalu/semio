//! 🧬️ Cad snapshot schema — artifact-lane fields only.
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::SemioDrawingSnapshot;
use semio_s_artifact_stdio_semio_model::schema::snapshot::SemioModelSnapshot;

use framework_schema::ArtifactSchema;
use semio_framework_value_derive::{FromValue, ToValue};
use crate::CadReferenceIndex;




//#region 🔖️Snapshot
/// 📸️ Persisted cad document snapshot (persistent fields of the artifact). Ticket
/// `26/08/12/UNIFIED-COMPOSABLE-ARTIFACT-SYSTEM` wave 3: the four per-pane object/geometry field
/// pairs that used to duplicate `SemioBrepSnapshot`'s topology inline (`CadObject`/`CadGeometry` at
/// `crate::🦀️.rs`) are replaced by four fixed composed
/// `s.stdio.semio.model` CHILD slots — one per `CadPaneId` — plus a forward `drawings` composition
/// slot per the design map's `cad | engineering assembly | model, drawing` row. `#[child(...)]`
/// drives `#[derive(ArtifactSchema)]`'s slot-table emission; never hand-written.
///
/// 🛡️ `deny_unknown_fields` closes that replacement: a snapshot still carrying the retired inline
/// `objects`/`shapeGeometry`/`activeModelDefinitionId` keys must FAIL to decode, never decode with
/// them silently dropped (`🧫️fixtures/🪪️document`'s `invalidDocuments`).
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, ArtifactSchema, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[dsl(extension = "cad")]
#[artifact_schema(id = "s.cad.cad")]
pub struct CadSnapshot {
    #[state(artifact)]
    pub schema: String,
    #[state(artifact)]
    pub id: String,
    #[state(artifact)]
    #[child(kind = "s.stdio.semio")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub shape_model: Option<CadModelChild>,
    #[state(artifact)]
    #[child(kind = "s.stdio.semio")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub building_model: Option<CadModelChild>,
    #[state(artifact)]
    #[child(kind = "s.stdio.semio")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub energy_model: Option<CadModelChild>,
    #[state(artifact)]
    #[child(kind = "s.stdio.semio")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub structure_classic_model: Option<CadModelChild>,
    #[state(artifact)]
    #[child(kind = "s.stdio.semio")]
    #[value(default)]
    pub drawings: Vec<CadDrawingChild>,
    #[state(artifact)]
    #[child(kind = "s.stdio.semio")]
    #[value(default)]
    pub breps: Vec<CadBrepChild>,
    #[value(default)]
    #[state(artifact)]
    pub references_by_model_definition_id: CadReferenceIndex,
    #[value(default)]
    #[state(artifact)]
    pub nodes: Vec<CadNode>,
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub annotations: Vec<CadAnnotation>,
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub construction_planes: Vec<CadConstructionPlane>,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    #[state(artifact)]
    pub layers: Vec<CadLayer>,
}

//#region 🔖️NativeSnapshot
/// 🫴️ The controlled native record factories the typed io entries decode this snapshot through.
impl pack::snapshot::ArtifactNativeSnapshot for CadSnapshot {
    fn decode_native_snapshot(payload: pack::snapshot::NativeSnapshotInput<'_>, control: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>) -> Result<Self, semio_framework_value::ValueError> {
        let snapshot = store::decode_native_snapshot_record(payload, <Self as pack::snapshot::ArtifactDsl>::envelope_id(), Self::__dsl_spec_producer(), |record, native| Self::__dsl_from_record_controlled(record, native), control)?;
        crate::standards::v1::subsets::any::io::text::snapshot::require_exact_children(&snapshot).map_err(|error| semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, error))?;
        Ok(snapshot)
    }
    fn encode_native_snapshot(&self, encoding: pack::snapshot::NativeSnapshotEncoding, control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<store::io_schema::IoPayload, semio_framework_value::ValueError> {
        store::encode_native_snapshot_record(encoding, <Self as pack::snapshot::ArtifactDsl>::envelope_id(), Self::__dsl_spec_producer(), |native| self.__dsl_to_record_controlled(native), control)
    }
}
//#endregion 🔖️NativeSnapshot

//#region 🔖️ExactChildren



//#endregion 🔖️ExactChildren

//#region 🔖️HandcraftedArtifactCodecs



//#endregion 🔖️HandcraftedArtifactCodecs
//#endregion 🔖️Snapshot

//#region 🔖️Domain
pub const CAD_DOCUMENT_SCHEMA: &str = "cad.scene";
pub const CAD_PLAY_DOCUMENT_SCHEMA: &str = "cad.document";
/// 🎯️ Ticket 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET: the one `Dialect` coordinate every
/// surface (`✏️editor`, `👁️viewer`) of the `✳️any` subset binds `ArtifactEditor::DIALECT`/
/// `ArtifactViewer::DIALECT` to — `"s.cad.cad"` matches the artifact-kind id this subset's own
/// mutation/inference descriptors already key off (see `definition()`'s `"s.cad.schema.artifact"`
/// row), standard `"1"` and subset `"*"` match this file's own `🏅️standards/🔖️1/🪆️subsets/✳️any`
/// location. Lives at the artifact level (not under `editor`/`viewer`) so `policyViewerPurityBreaches`
/// never sees a viewer file importing through an `::editor::` path just to read this constant.
pub const CAD_DIALECT: semio_plugin::app::Dialect = semio_plugin::app::Dialect { artifact_kind: "s.cad.cad", standard: semio_plugin::app::StandardId("1"), subset: semio_plugin::app::SubsetId::ANY };
#[derive(Clone, Copy, Debug, PartialEq, Eq, ToValue, FromValue, semio_framework_dsl_record_derive::DslScalar)]
#[value(rename_all = "kebab-case")]
pub enum CadPaneId {
    Shape,
    Building,
    Energy,
    StructureClassic,
}
impl CadPaneId {
    pub fn model_definition_id(self) -> &'static str {
        match self {
            Self::Shape => "spatial.shape",
            Self::Building => "aec.building",
            Self::Energy => "aec.building.energy",
            Self::StructureClassic => "aec.building.structure.classic",
        }
    }

    pub fn all() -> [Self; 4] {
        [Self::Shape, Self::Building, Self::Energy, Self::StructureClassic]
    }

    /// 🔢️ The pane's position in [`Self::all`].
    pub fn index(self) -> usize {
        self as usize
    }
}
/// 🧩️ Fixed per-pane composed `s.stdio.semio.model` child slot — one of the four fields the
/// derived `ArtifactSchema` on `CadSnapshot` classifies as a `#[child(...)]` slot. Kept as a plain
/// helper alias so accessor functions below read uniformly across all four panes.
pub type CadModelChild = store::os_store::artifact_child::ArtifactChild<SemioModelSnapshot>;
/// 📐️ Composed `s.stdio.semio.drawing` child — cad's forward-declared "engineering assembly"
/// composition slot (design-full-plan.md §4: `cad | engineering assembly | model, drawing`). Empty
/// today (cad carries no persisted 2D drawing content yet); real cardinality grows via
/// `create-drawing`/`delete-drawing` once a caller actually attaches one.
pub type CadDrawingChild = store::os_store::artifact_child::ArtifactChild<SemioDrawingSnapshot>;
/// 🧊️ Exact owned topology sibling of a pane model's geometry reference.
pub type CadBrepChild = store::os_store::artifact_child::ArtifactChild<semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot>;
/// 🪪️ Validates one owned CAD child reference before it enters a parent diff.
pub fn cad_child<S>(child_id: &str, target: &semio_framework_artifact_reference::ArtifactRef, expected_subset: &str) -> Result<store::os_store::artifact_child::ArtifactChild<S>, String> {
    if child_id.is_empty() || target.artifact_id.is_empty() || target.dialect.artifact_kind != "s.stdio.semio" || target.dialect.standard != "v1" || target.dialect.subset != expected_subset {
        return Err(format!("CAD child target must own a nonempty identity and s.stdio.semio v1 {expected_subset} dialect"));
    }
    Ok(store::os_store::artifact_child::ArtifactChild::new(child_id.to_string(), target.clone()))
}
/// 🧩️ Validates a composed model child handle.
pub fn cad_model_child(child_id: &str, target: &semio_framework_artifact_reference::ArtifactRef) -> Result<CadModelChild, String> { cad_child(child_id, target, "model") }
/// 📐️ Validates a composed drawing child handle.
pub fn cad_drawing_child(child_id: &str, target: &semio_framework_artifact_reference::ArtifactRef) -> Result<CadDrawingChild, String> { cad_child(child_id, target, "drawing") }
/// 🧊️ Validates the topology child's exact dialect and local identity.
pub fn cad_brep_child(child_id: &str, target: &semio_framework_artifact_reference::ArtifactRef) -> Result<CadBrepChild, String> { cad_child(child_id, target, "brep") }
//#endregion 🔖️Domain
//#region 🔖️Domain
//#region 🔖️WorkingScene
/// 🧱️ EPHEMERAL working representation of per-pane object content and raw geometry — never persisted, never a
/// `CadSnapshot` field and never attached to a child handle: `CadSnapshot` composes only child HANDLES (`CadModelChild`,
/// two strings). It is what an importer derives from literal input before any child exists (the WRITE direction —
/// `🚪️io/🦀️.rs`'s `cad_document_from_dwg`/`scene_from_spatial_payload`) and what the bundled genesis catalogue holds per
/// pane ([`cad_bundled_pane_scene`]); readers see a pane through [`CadComposedPanes`].
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct CadWorkingScene {
    #[value(default)]
    pub objects: Vec<crate::geometry::CadObject>,
    #[value(default)]
    pub building_objects: Vec<crate::geometry::CadObject>,
    #[value(default)]
    pub energy_objects: Vec<crate::geometry::CadObject>,
    #[value(default)]
    pub structure_classic_objects: Vec<crate::geometry::CadObject>,
    #[value(default)]
    pub geometry: Option<crate::geometry::CadGeometry>,
    #[value(default)]
    pub building_geometry: Option<crate::geometry::CadGeometry>,
    #[value(default)]
    pub energy_geometry: Option<crate::geometry::CadGeometry>,
    #[value(default)]
    pub structure_classic_geometry: Option<crate::geometry::CadGeometry>,
}
/// 🌉 WRITE direction: a deterministic, content-addressed `s.stdio.semio.model` CHILD HANDLE for
/// `pane`, minted from `content_json` (mirrors `💠️lowpoly`'s `mesh_child_handle` — same pattern,
/// same shared `store::os_store::artifact_child::ArtifactChild::new`/`ArtifactDialect` shape). Two callers with byte-identical
/// content mint the same handle. This is a HANDLE only — the target artifact id is a forward
/// reference; materializing it as a real, persisted, resolvable document is the two-step
/// host-level gesture (mint the child, dispatch `create-<pane>-model` against the result)
/// `🚪️io/🦀️.rs`'s own comments already document, since minting the actual store entry
/// needs `ChildStoreFactory`/`CompositionCoordinator`, out of a pure function's reach.
pub fn cad_model_child_handle(pane: CadPaneId, content_json: &str) -> CadModelChild {
    let child_id = store::content_id(&format!("{}-model", cad_model_child_pane_slug(pane)), content_json.as_bytes());
    let dialect = semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.stdio.semio".into(), standard: "v1".into(), subset: "model".into() };
    let target = semio_framework_artifact_reference::ArtifactRef { artifact_id: child_id.clone(), dialect };
    store::os_store::artifact_child::ArtifactChild::new(child_id, target)
}
fn cad_model_child_pane_slug(pane: CadPaneId) -> &'static str {
    match pane {
        CadPaneId::Shape => "shape",
        CadPaneId::Building => "building",
        CadPaneId::Energy => "energy",
        CadPaneId::StructureClassic => "structure-classic",
    }
}
/// 🪪️ The STABLE composed model child of `pane` in the bundled document `document_id`: a NAME (`<document>-<pane>-model`),
/// never a digest of content — a child's content changes with every child-lane edit while its id stays (design §20.15),
/// so the genesis catalogue, the shipped assets and every reload agree on it and nothing is re-sealed when the model
/// bridge changes.
pub fn cad_named_pane_child(document_id: &str, pane: CadPaneId) -> CadModelChild {
    let child_id = format!("{document_id}-{}-model", cad_model_child_pane_slug(pane));
    let dialect = semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.stdio.semio".into(), standard: "v1".into(), subset: "model".into() };
    let target = semio_framework_artifact_reference::ArtifactRef { artifact_id: child_id.clone(), dialect };
    store::os_store::artifact_child::ArtifactChild::new(child_id, target)
}
/// 🧊️ The id of the topology child that belongs to the pane model child `model_child_id`: the same stem, `-topology` for `-model`.
pub fn cad_pane_topology_child_id(model_child_id: &str) -> String {
    format!("{}-topology", model_child_id.strip_suffix("-model").unwrap_or(model_child_id))
}
/// 🧊️ The topology child of the pane `pane` of the bundled document `document_id`: born with the topology of that pane's bundled scene (`cad_genesis_child_pack`), so every primitive of a shipped example can be moved and linked across panes.
pub fn cad_named_pane_topology_child(document_id: &str, pane: CadPaneId) -> CadBrepChild {
    let child_id = cad_pane_topology_child_id(&cad_named_pane_child(document_id, pane).child_id);
    let dialect = semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.stdio.semio".into(), standard: "v1".into(), subset: "brep".into() };
    let target = semio_framework_artifact_reference::ArtifactRef { artifact_id: child_id.clone(), dialect };
    store::os_store::artifact_child::ArtifactChild::new(child_id, target)
}
/// 🈳️ The composed model child an EMPTY pane of a new document is born with, so the document composes every pane from
/// its first render and an object gesture always has a child lane to land on (design §20.15). Its genesis is the empty
/// scene of the catalogue ([`cad_bundled_pane_scene`]).
pub fn cad_empty_pane_child(pane: CadPaneId) -> CadModelChild {
    cad_named_pane_child("cad", pane)
}
/// 🏷️ The composed `#[child]` slot name (camelCase field name) each pane's model child lives under.
pub fn cad_pane_model_slot(pane: CadPaneId) -> &'static str {
    match pane {
        CadPaneId::Shape => "shapeModel",
        CadPaneId::Building => "buildingModel",
        CadPaneId::Energy => "energyModel",
        CadPaneId::StructureClassic => "structureClassicModel",
    }
}
/// 🗂️ The composed `#[child]` slot name the document's drawing children live under.
pub const CAD_DRAWINGS_SLOT: &str = "drawings";
/// 🧬️ The bounded projection of this snapshot's composed child handles, as both surfaces hand it to
/// the framework (`ArtifactEditor::child_restore_projection` / `ArtifactViewer::child_restore_projection`).
pub fn cad_child_restore_projection(snapshot: &CadSnapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, semio_plugin::Fault> {
    semio_framework_composition_admission::ChildRestoreProjection::from_snapshot(snapshot).map_err(|error| semio_plugin::Fault::from(format!("cad child projection failed: {error}")))
}
/// 🧱️ One pane's objects in a working scene.
pub fn cad_scene_pane_objects(scene: &CadWorkingScene, pane: CadPaneId) -> &[crate::geometry::CadObject] {
    match pane {
        CadPaneId::Shape => &scene.objects,
        CadPaneId::Building => &scene.building_objects,
        CadPaneId::Energy => &scene.energy_objects,
        CadPaneId::StructureClassic => &scene.structure_classic_objects,
    }
}
/// 📐️ One pane's raw geometry in a working scene.
pub fn cad_scene_pane_geometry(scene: &CadWorkingScene, pane: CadPaneId) -> Option<&crate::geometry::CadGeometry> {
    match pane {
        CadPaneId::Shape => scene.geometry.as_ref(),
        CadPaneId::Building => scene.building_geometry.as_ref(),
        CadPaneId::Energy => scene.energy_geometry.as_ref(),
        CadPaneId::StructureClassic => scene.structure_classic_geometry.as_ref(),
    }
}
//#endregion 🔖️WorkingScene
//#endregion 🔖️Domain
//#region 🔖️Domain
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct CadReference {
    pub id: String,
    pub source_url: String,
    #[value(default = "default_image_media_kind")]
    pub media_kind: String,
    #[value(default)]
    pub origin: [f64; 3],
    #[value(default)]
    pub orientation: Option<[f64; 4]>,
    /// 📐️ Uniform scale factor applied to the image plane (unlike `CadObject.scale`, references
    /// are flat and never scaled non-uniformly per axis — every call site only ever reads/writes
    /// a single number, see `apply_reference_patch`/`sample_reference` in `cad/op/rs`).
    #[value(default)]
    pub scale: Option<f64>,
    #[value(default = "default_width_world")]
    pub width_world: f64,
    #[value(default)]
    pub hidden: bool,
    #[value(default)]
    pub locked: bool,
    #[value(default)]
    pub opacity: Option<f64>,
}
fn default_image_media_kind() -> String {
    "image".into()
}
fn default_width_world() -> f64 {
    10.0
}
/// 📎 Map-value scalar for `referencesByModelDefinitionId` (schema parity).
pub type CadReferenceList = Vec<CadReference>;
/// 📐️ Local twin of `semio_plugin::WorldProjectionConfig`'s flat 15-field classical
/// taxonomy (Parallel: Orthographic/Axonometric/Oblique, Perspective: 1/2/3-Point/Curvilinear) —
/// mirrored here rather than imported because `cad/rs` has no dependency on the plugin layer;
/// `cad/engine/rs`'s `cad_camera_projection_config`/`cad_camera_set_projection_config` convert
/// field-for-field between this and the real `WorldProjectionConfig` around the shared projection
/// helpers. See https://en.wikipedia.org/wiki/Axonometric_projection and
/// https://en.wikipedia.org/wiki/Oblique_projection.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
pub struct CadProjectionDsl {
    pub kind: String,
    pub orthographic_view: String,
    pub axonometric_variant: String,
    pub axonometric_angle_a: f64,
    pub axonometric_angle_b: f64,
    pub axonometric_quadrant: String,
    pub oblique_variant: String,
    pub oblique_angle: f64,
    pub oblique_depth: f64,
    pub one_point_axis: String,
    pub fov: f64,
    pub two_point_shift: f64,
    pub curvilinear_fov: f64,
    pub curvilinear_strength: f64,
    pub curvilinear_mapping: String,
}
const DEFAULT_PROJECTION_LABELS: [&str; 7] = ["threePoint", "top", "isometric", "ne", "cavalier", "y", "fisheye"];

impl Default for CadProjectionDsl {
    fn default() -> Self {
        Self::from_default_labels(DEFAULT_PROJECTION_LABELS.map(String::from))
    }
}

impl CadProjectionDsl {
    fn from_default_labels([kind, orthographic_view, axonometric_variant, axonometric_quadrant, oblique_variant, one_point_axis, curvilinear_mapping]: [String; 7]) -> Self {
        Self {
            kind,
            orthographic_view,
            axonometric_variant,
            axonometric_angle_a: 15.0,
            axonometric_angle_b: 12.0,
            axonometric_quadrant,
            oblique_variant,
            oblique_angle: 45.0,
            oblique_depth: 1.0,
            one_point_axis,
            fov: 50.0,
            two_point_shift: 0.0,
            curvilinear_fov: 120.0,
            curvilinear_strength: 1.0,
            curvilinear_mapping,
        }
    }
}

use semio_framework_value::native_decoding::{
    OriginalEffectReply, OriginalEffectReplyComplete, OriginalReceivingPrimary,
    owned::{NativeDefault, NativeDefaultValue, NativeDefaultValueCursor},
};

impl NativeDefaultValue for CadProjectionDsl {
    fn default_demand() -> semio_framework_value::RetirementDemand {
        let capacity_bytes = DEFAULT_PROJECTION_LABELS.iter().map(|label| label.len()).sum();
        semio_framework_value::RetirementDemand {
            copy_bytes: 2 * std::mem::size_of::<Self>() + capacity_bytes,
            capacity_bytes,
            release_bytes: capacity_bytes,
            depth: 1,
            ..Default::default()
        }
    }

    fn default_work_demand() -> Result<u64, semio_framework_value::ValueError> {
        Ok(DEFAULT_PROJECTION_LABELS.len() as u64 + 1)
    }

    fn admit_default<'reply>(
        output: &mut Option<Self>,
        effect: &mut semio_framework_value::RetainedAllocationEffect<'_>,
        reply: OriginalEffectReply<'reply, semio_framework_value::RetainedCloneStep, OriginalReceivingPrimary>,
    ) -> Result<OriginalEffectReplyComplete<'reply, semio_framework_value::RetainedCloneStep, OriginalReceivingPrimary>, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, ValueError, ValueRefusalKind};
        if output.is_some() || effect.actual().is_some() {
            return Ok(reply.complete(Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "CAD projection default destination is occupied").into())));
        }
        let demand = Self::default_demand();
        let work = Self::default_work_demand()?;
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work {
            return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))));
        }
        if !effect.performed(work)? {
            return Ok(reply.complete(Err(ValueError::literal(ValueRefusalKind::WorkLimit, "CAD projection default exceeded work authority").into())));
        }

        let mut labels = DEFAULT_PROJECTION_LABELS.map(|_| String::new());
        let mut allocated = 0;
        for (destination, source) in labels.iter_mut().zip(DEFAULT_PROJECTION_LABELS) {
            if destination.try_reserve_exact(source.len()).is_err() {
                *effect.actual() = Some(allocated);
                let progress = RetainedCloneProgress { retained_capacity_bytes: allocated, released_bytes: allocated, ..Default::default() };
                let error = ValueError::literal(ValueRefusalKind::AllocationFailed, "CAD projection default could not reserve its labels").with_retained_progress(progress);
                return Ok(reply.complete(Err(error.into())));
            }
            allocated += destination.capacity();
            destination.push_str(source);
        }
        *effect.actual() = Some(allocated);
        *output = Some(Self::from_default_labels(labels));
        Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress {
            copied_items: 1,
            copied_bytes: demand.copy_bytes,
            retained_capacity_bytes: allocated,
            ..Default::default()
        }))))
    }

    fn recover_default<'reply>(
        _: &mut Option<Self>,
        _: &mut semio_framework_value::RetainedAllocationEffect<'_>,
        reply: OriginalEffectReply<'reply, semio_framework_value::RetainedCloneStep, OriginalReceivingPrimary>,
    ) -> Result<OriginalEffectReplyComplete<'reply, semio_framework_value::RetainedCloneStep, OriginalReceivingPrimary>, semio_framework_value::ValueError> {
        Ok(reply.pending())
    }
}

impl NativeDefault for CadProjectionDsl {
    type Cursor = NativeDefaultValueCursor<Self>;

    fn default_cursor() -> Self::Cursor {
        Self::Cursor::new()
    }
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct CadCamera {
    #[value(default = "default_camera_position")]
    #[dsl(coord)]
    pub position: [f64; 3],
    #[value(default = "default_camera_target")]
    #[dsl(coord)]
    pub target: [f64; 3],
    #[value(default = "one_f64")]
    pub zoom: f64,
    #[value(default = "default_fov")]
    pub fov: f64,
    #[value(default)]
    #[dsl(block)]
    pub projection: CadProjectionDsl,
    #[value(default, skip_serializing_if = "Option::is_none")]
    #[dsl(coord)]
    pub up: Option<[f64; 3]>,
}
impl Default for CadCamera {
    fn default() -> Self {
        Self { position: default_camera_position(), target: default_camera_target(), up: None, zoom: one_f64(), fov: default_fov(), projection: CadProjectionDsl::default() }
    }
}
impl CadCamera {
    /// 📐️ A free orthographic camera owns its roll and direction independently of world-axis presets.
    pub fn is_free_orthographic(&self) -> bool {
        self.projection.kind == "orthographic" && self.up.is_some()
    }
}
const fn default_camera_position() -> [f64; 3] {
    [12.0, -12.0, 8.0]
}
const fn default_camera_target() -> [f64; 3] {
    [0.0, 0.0, 0.0]
}
const fn default_fov() -> f64 {
    50.0
}
const fn one_f64() -> f64 {
    1.0
}
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct CadNode {
    pub id: String,
    pub label: String,
    pub kind: String,
}
/// 📌️ One measured or anchored point of an annotation. With an `object_id` it follows that object: `fraction` is the point's
/// position inside the object's own local box (0 = low, 1 = high per axis); `point` is the world position at authoring time
/// and stands in when the object is gone or `object_id` is empty.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct CadAnnotationAnchor {
    #[value(default)]
    pub object_id: String,
    #[value(default)]
    pub fraction: [f64; 3],
    pub point: [f64; 3],
}
/// 🗒️ A persistent dimension or text note of one model. `kind` is one of [`CAD_ANNOTATION_KINDS`]; `anchors` are `[a, b]`
/// (linear, aligned), `[vertex, a, b]` (angular), `[centre, rim]` (radial) or `[at]` (note). `offset` moves the dimension
/// line or note text away from the measured geometry, `axis` is the measured world direction of a linear dimension, and
/// `text` is the note body, or the label a dimension shows instead of its measured value.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct CadAnnotation {
    pub id: String,
    pub model_definition_id: String,
    pub kind: String,
    pub anchors: Vec<CadAnnotationAnchor>,
    #[value(default)]
    pub offset: [f64; 3],
    #[value(default)]
    pub axis: [f64; 3],
    #[value(default)]
    pub text: String,
    /// 🗂️ The layer the annotation belongs to; empty is none.
    #[value(default, skip_serializing_if = "String::is_empty")]
    pub layer: String,
}
/// 🗒️ The annotation kinds with the number of anchors each takes.
pub const CAD_ANNOTATION_KINDS: [(&str, usize); 5] = [("linear", 2), ("aligned", 2), ("angular", 3), ("radial", 2), ("note", 1)];
/// 📐️ A named construction plane: an origin and two orthonormal in-plane axes; its normal is `x_axis × y_axis`.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct CadConstructionPlane {
    pub id: String,
    pub label: String,
    pub origin: [f64; 3],
    pub x_axis: [f64; 3],
    pub y_axis: [f64; 3],
    /// 🗂️ The layer the plane belongs to; empty is none.
    #[value(default, skip_serializing_if = "String::is_empty")]
    pub layer: String,
}
/// 🗂️ One named layer. The order of `CadSnapshot::layers` is the layer order; an object belongs to at most one layer, named in its own model element, and takes that layer's colour and material where it sets none. A hidden layer hides its objects from display, picking and export, a locked one keeps them from being picked.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct CadLayer {
    pub id: String,
    pub name: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<String>,
    #[value(default)]
    pub hidden: bool,
    #[value(default)]
    pub locked: bool,
}
/// 🧱️ One material of the catalogue: the id a layer or object stores, its names, and the sRGB colour and surface it renders with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CadMaterial {
    pub id: &'static str,
    pub label_en: &'static str,
    pub label_de: &'static str,
    pub color: &'static str,
    pub metallic: f32,
    pub roughness: f32,
}
/// 🧱️ The material catalogue, in the order the pickers offer it.
pub const CAD_MATERIALS: [CadMaterial; 7] = [
    CadMaterial { id: "concrete", label_en: "Concrete", label_de: "Beton", color: "#a9a8a2", metallic: 0.0, roughness: 0.9 },
    CadMaterial { id: "steel", label_en: "Steel", label_de: "Stahl", color: "#8a929c", metallic: 1.0, roughness: 0.35 },
    CadMaterial { id: "timber", label_en: "Timber", label_de: "Holz", color: "#b98a54", metallic: 0.0, roughness: 0.7 },
    CadMaterial { id: "brick", label_en: "Brick", label_de: "Backstein", color: "#a5503a", metallic: 0.0, roughness: 0.85 },
    CadMaterial { id: "glass", label_en: "Glass", label_de: "Glas", color: "#9fc9d9", metallic: 0.0, roughness: 0.05 },
    CadMaterial { id: "aluminium", label_en: "Aluminium", label_de: "Aluminium", color: "#c4c8cc", metallic: 1.0, roughness: 0.25 },
    CadMaterial { id: "insulation", label_en: "Insulation", label_de: "Dämmung", color: "#e2cf5a", metallic: 0.0, roughness: 1.0 },
];
/// 🔎️ The catalogue material `id` names.
pub fn cad_material(id: &str) -> Option<&'static CadMaterial> {
    CAD_MATERIALS.iter().find(|material| material.id == id)
}
/// 🎨️ The canonical `#rrggbb` form of a colour, `None` for any other text.
pub fn cad_color(text: &str) -> Option<String> {
    let digits = text.strip_prefix('#')?;
    (digits.len() == 6 && digits.bytes().all(|byte| byte.is_ascii_hexdigit())).then(|| text.to_ascii_lowercase())
}
/// 🎨️ The sRGB channels of a canonical `#rrggbb` colour, each in `0..=1`.
pub fn cad_color_channels(text: &str) -> Option<[f64; 3]> {
    let color = cad_color(text)?;
    let channel = |at: usize| u8::from_str_radix(&color[at..at + 2], 16).ok().map(|value| f64::from(value) / 255.0);
    Some([channel(1)?, channel(3)?, channel(5)?])
}
/// 🧩️ Reads the fixed per-pane `s.stdio.semio.model` CHILD HANDLE (`child_id`/`target` only —
/// never the resolved content; a child is its own document, resolving it is a host/composition
/// concern, never something a pure `CadSnapshot` accessor can do — see `🔖️Composition` in
/// `🏪️store/🦀️.rs`).
pub fn cad_pane_model(scene: &CadSnapshot, pane: CadPaneId) -> Option<&CadModelChild> {
    match pane {
        CadPaneId::Shape => scene.shape_model.as_ref(),
        CadPaneId::Building => scene.building_model.as_ref(),
        CadPaneId::Energy => scene.energy_model.as_ref(),
        CadPaneId::StructureClassic => scene.structure_classic_model.as_ref(),
    }
}
pub fn cad_pane_model_mut(scene: &mut CadSnapshot, pane: CadPaneId) -> &mut Option<CadModelChild> {
    match pane {
        CadPaneId::Shape => &mut scene.shape_model,
        CadPaneId::Building => &mut scene.building_model,
        CadPaneId::Energy => &mut scene.energy_model,
        CadPaneId::StructureClassic => &mut scene.structure_classic_model,
    }
}
pub fn empty_cad_snapshot() -> CadSnapshot {
    CadSnapshot {
        schema: CAD_PLAY_DOCUMENT_SCHEMA.into(),
        id: "cad".into(),
        shape_model: None,
        building_model: None,
        energy_model: None,
        structure_classic_model: None,
        drawings: Vec::new(),
        breps: Vec::new(),
        references_by_model_definition_id: CadReferenceIndex::new(),
        nodes: Vec::new(),
        layers: Vec::new(),
        annotations: Vec::new(),
        construction_planes: Vec::new(),
    }
}
pub fn cad_pane_from_model_definition_id(model_definition_id: &str) -> Option<CadPaneId> {
    CadPaneId::all().into_iter().find(|pane| pane.model_definition_id() == model_definition_id)
}
//#endregion 🔖️Domain

//#region 🔖️Formats
/// 📏️ Chordal tolerance, in model units, of every triangulated export; the labels of those formats name it.
pub const CAD_TESSELLATION_TOLERANCE: f64 = 0.1;

/// 🎚️ What an exported file keeps of the model's solids.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CadExportFidelity {
    /// 🧊️ The model itself: exact solids or the authored model space.
    Exact,
    /// 🔺️ Triangles within [`CAD_TESSELLATION_TOLERANCE`]; exact surfaces are not kept.
    Tessellated,
    /// 🖼️ A rendered picture; no geometry is kept.
    Picture,
    /// 🖊️ A line drawing of the current view, drawn by the host; no geometry is kept.
    Drawing,
}

impl CadExportFidelity {
    /// 🏷️ The id the language-agnostic fixture names.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Exact => "exact",
            Self::Tessellated => "tessellated",
            Self::Picture => "picture",
            Self::Drawing => "drawing",
        }
    }
}

/// 🧾️ One file format of the CAD artifact — the single row the declared stdio kinds, the chooser's extensions, the export choice, the downloaded file name, media type and payload encoding are all read from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CadFormat {
    pub id: &'static str,
    pub kind: &'static str,
    pub extensions: &'static [&'static str],
    pub mime_type: &'static str,
    pub binary: bool,
    pub import: bool,
    pub export: Option<CadExportFidelity>,
    pub label_en: &'static str,
    pub label_de: &'static str,
}

const fn solid_format(id: &'static str, kind: &'static str, extensions: &'static [&'static str], mime_type: &'static str, binary: bool, label_en: &'static str, label_de: &'static str) -> CadFormat {
    CadFormat { id, kind, extensions, mime_type, binary, import: true, export: Some(CadExportFidelity::Tessellated), label_en, label_de }
}

/// 🧾️ Every CAD file format in the order the export choice offers it, the first being the default.
pub static CAD_FORMATS: [CadFormat; 12] = [
    CadFormat { id: "step", kind: "step", extensions: &["step", "stp"], mime_type: "model/step", binary: false, import: true, export: Some(CadExportFidelity::Exact), label_en: "STEP (exact solids)", label_de: "STEP (exakte Körper)" },
    solid_format("ifc", "ifc", &["ifc"], "model/ifc", false, "IFC (triangles, tolerance 0.1)", "IFC (Dreiecke, Toleranz 0,1)"),
    solid_format("gltf", "gltf", &["gltf"], "model/gltf+json", false, "glTF (triangles, tolerance 0.1)", "glTF (Dreiecke, Toleranz 0,1)"),
    solid_format("glb", "gltf", &["glb"], "model/gltf-binary", true, "GLB (triangles, tolerance 0.1)", "GLB (Dreiecke, Toleranz 0,1)"),
    solid_format("obj", "obj", &["obj"], "model/obj", false, "OBJ (triangles, tolerance 0.1)", "OBJ (Dreiecke, Toleranz 0,1)"),
    solid_format("stl", "stl", &["stl"], "model/stl", true, "STL (triangles, tolerance 0.1)", "STL (Dreiecke, Toleranz 0,1)"),
    solid_format("ply", "ply", &["ply"], "model/ply", true, "PLY (triangles, tolerance 0.1)", "PLY (Dreiecke, Toleranz 0,1)"),
    solid_format("dwg", "dwg", &["dwg"], "image/vnd.dwg", true, "DWG (triangles, tolerance 0.1)", "DWG (Dreiecke, Toleranz 0,1)"),
    solid_format("dxf", "dxf", &["dxf"], "image/vnd.dxf", false, "DXF (triangles, tolerance 0.1)", "DXF (Dreiecke, Toleranz 0,1)"),
    CadFormat { id: "json", kind: "json", extensions: &["json"], mime_type: "application/json", binary: false, import: true, export: Some(CadExportFidelity::Exact), label_en: "JSON (full copy of the document)", label_de: "JSON (vollständige Kopie des Dokuments)" },
    CadFormat { id: "png", kind: "png", extensions: &["png"], mime_type: "image/png", binary: true, import: false, export: Some(CadExportFidelity::Picture), label_en: "PNG (picture only)", label_de: "PNG (nur Bild)" },
    CadFormat { id: "svg", kind: "svg", extensions: &["svg"], mime_type: "image/svg+xml", binary: false, import: false, export: Some(CadExportFidelity::Drawing), label_en: "SVG (line drawing of this view)", label_de: "SVG (Strichzeichnung dieser Ansicht)" },
];

/// 🔎️ The row an id such as `"glb"` names.
pub fn cad_format_of_id(id: &str) -> Option<&'static CadFormat> {
    CAD_FORMATS.iter().find(|format| format.id == id)
}

/// 📤️ The export choices, in table order.
pub fn cad_export_formats() -> impl Iterator<Item = &'static CadFormat> {
    CAD_FORMATS.iter().filter(|format| format.export.is_some())
}

/// 🚪️ The stdio formats the CAD io routes read, sorted: the importable rows of [`CAD_FORMATS`].
pub const CAD_IMPORT_STDIO_KINDS: &[&str] = &["stdio.dwg", "stdio.dxf", "stdio.gltf", "stdio.ifc", "stdio.json", "stdio.obj", "stdio.ply", "stdio.step", "stdio.stl"];

/// 🚪️ The stdio formats the CAD io writes, sorted: the exportable rows of [`CAD_FORMATS`].
pub const CAD_EXPORT_STDIO_KINDS: &[&str] = &["stdio.dwg", "stdio.dxf", "stdio.gltf", "stdio.ifc", "stdio.json", "stdio.obj", "stdio.ply", "stdio.png", "stdio.step", "stdio.stl", "stdio.svg"];
//#endregion 🔖️Formats

//#region 🔖️ArtifactKind
/// 🗿️ The `3d.cad` artifact kind this plugin contributes — lifted out of the app manifest builder's
/// `.artifact_kind(…)` so the artifact node owns its own identity (schema, media capability, and the
/// import/export format set the kernel exposes for it).
pub fn artifact_kind() -> semio_plugin::ArtifactKindSpec {
    semio_plugin::ArtifactKindSpec {
        id: "3d.cad".into(),
        label: semio_ui_locale::LocalizedLabel::native("3D CAD", "3D-CAD"),
        source_format: "cad.scene".into(),
        component_kind: "cad".into(),
        dimension: "3d".into(),
        media_capability: semio_plugin::OsMediaCapability::Brep,
        media_type: semio_plugin::MediaType { class: semio_plugin::MediaClass::ThreeD, form: semio_plugin::MediaForm::Brep },
        schema: "cad.scene".into(),
        export_formats: vec![],
        import_formats: vec![],
        export_stdio_kinds: CAD_EXPORT_STDIO_KINDS.iter().map(|kind| (*kind).into()).collect(),
        import_stdio_kinds: CAD_IMPORT_STDIO_KINDS.iter().map(|kind| (*kind).into()).collect(),
    }
}
//#endregion 🔖️ArtifactKind

/// 📸️ The snapshot facet's schema leaves (rust, typescript, graphql, json schema, proto).
pub const SNAPSHOT_LEAVES: semio_framework_schema_registry::FacetLeaves = semio_framework_schema_registry::FacetLeaves { rust: include_str!("🦀️.rs"), typescript: include_str!("🟦️.ts"), graphql: include_str!("🔗️.graphql"), json_schema: include_str!("🔣️.json"), proto: include_str!("🛰️.proto"), };
