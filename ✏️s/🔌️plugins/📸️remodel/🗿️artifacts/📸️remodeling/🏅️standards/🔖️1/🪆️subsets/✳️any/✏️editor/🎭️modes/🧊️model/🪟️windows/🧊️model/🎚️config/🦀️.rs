//! 🎚️ Persisted local configuration for one exact Remodeling Model window.

use semio_framework_value::{NativeDecodeControl, RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::mesh_edit::{MeshEditOperation, MeshEditPlan};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::face_selection::decode_faces;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RegionBox;
use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::RemodelingDisplay;
use store::os_store::codec_registry::native_snapshot::{OriginalArtifactPackReceiving, OriginalSnapshotRecordReceiving};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_dsl_record_derive::DslReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct RemodelingLayerVisibility {
    pub mesh: bool,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub dense: Option<bool>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub sparse: Option<bool>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub cameras: Option<bool>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub photos: Option<bool>,
    pub gcps: bool,
    pub motion: bool,
}

impl Default for RemodelingLayerVisibility {
    fn default() -> Self { Self { mesh: true, dense: None, sparse: None, cameras: None, photos: None, gcps: true, motion: true } }
}

impl RemodelingLayerVisibility {
    /// 👁️ Whether an evidence layer (a cloud or the cameras) is drawn: the user's `choice`, else only while there is no result mesh.
    pub fn shown(choice: Option<bool>, meshed: bool) -> bool {
        choice.unwrap_or(!meshed)
    }
}

/// ✂️ The operation and values of the mesh-editing tool: every operation keeps its own values.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_dsl_record_derive::DslReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct RemodelingMeshEditSettings {
    pub operation: String,
    pub target_triangles: u32,
    pub iterations: u32,
    pub lambda: f64,
    pub mu: f64,
    pub max_rim_vertices: u32,
    pub min_triangles: u32,
    #[value(default)]
    pub faces: String,
    #[value(default)]
    pub face_mesh: String,
}

impl Default for RemodelingMeshEditSettings {
    fn default() -> Self { Self { operation: "simplify".into(), target_triangles: 100_000, iterations: 5, lambda: 0.5, mu: -0.53, max_rim_vertices: 64, min_triangles: 100, faces: String::new(), face_mesh: String::new() } }
}

/// 🧾️ The operations the mesh-editing tool offers, by their setting value.
pub const REMODELING_MESH_EDIT_OPERATIONS: [&str; 7] = ["simplify", "smooth", "fillHoles", "removeSmall", "keepLargest", "flipNormals", "crop"];

/// 🗑️ The operation only the face selection sets: delete the picked faces.
pub const REMODELING_MESH_EDIT_DELETE_FACES: &str = "deleteFaces";

impl RemodelingMeshEditSettings {
    /// 🛠️ The edit these settings describe; `None` for an unknown operation.
    pub fn operation(&self, region: Option<&RegionBox>) -> Option<MeshEditOperation> {
        Some(match self.operation.as_str() {
            "crop" => {
                let region = region?;
                let [w, x, y, z] = region.rotation_wxyz;
                MeshEditOperation::Crop { center: region.center, rotation: [x, y, z, w], half: region.half_extents }
            }
            "simplify" => MeshEditOperation::Simplify { target_triangles: self.target_triangles as usize },
            "smooth" => MeshEditOperation::Smooth { iterations: self.iterations as usize, lambda: self.lambda as f32, mu: self.mu as f32 },
            "fillHoles" => MeshEditOperation::FillHoles { max_rim_vertices: self.max_rim_vertices as usize },
            "removeSmall" => MeshEditOperation::RemoveSmallComponents { min_triangles: self.min_triangles as usize },
            "keepLargest" => MeshEditOperation::KeepLargestComponent,
            "flipNormals" => MeshEditOperation::FlipNormals,
            _ => return None,
        })
    }

    /// 🗺️ The run these settings describe: [`Self::operation`], or the deletion of the faces picked in the window.
    pub fn plan(&self, region: Option<&RegionBox>) -> Option<MeshEditPlan> {
        if self.operation == REMODELING_MESH_EDIT_DELETE_FACES {
            return decode_faces(&self.faces).map(|faces| MeshEditPlan::DeleteFaces { mesh: self.face_mesh.clone(), faces });
        }
        self.operation(region).map(MeshEditPlan::Operation)
    }

    /// 🎚️ These settings with `field` set to `value`; `None` when the field is unknown or the value is outside its range.
    pub fn with(&self, field: &str, value: &str) -> Option<Self> {
        let mut next = self.clone();
        let whole = |low: u32, high: u32| value.parse::<f64>().ok().filter(|number| number.fract() == 0.0 && *number >= f64::from(low) && *number <= f64::from(high)).map(|number| number as u32);
        let decimal = |low: f64, high: f64| value.parse::<f64>().ok().filter(|number| *number >= low && *number <= high);
        match field {
            "operation" => next.operation = REMODELING_MESH_EDIT_OPERATIONS.iter().find(|known| **known == value)?.to_string(),
            "targetTriangles" => next.target_triangles = whole(4, 1 << 20)?,
            "iterations" => next.iterations = whole(1, 100)?,
            "lambda" => next.lambda = decimal(0.05, 0.9)?,
            "mu" => next.mu = decimal(-0.95, -0.05)?,
            "maxRimVertices" => next.max_rim_vertices = whole(3, 10_000)?,
            "minTriangles" => next.min_triangles = whole(1, 1 << 20)?,
            _ => return None,
        }
        Some(next)
    }
}

/// 👁️ How the window shows the result: the display mode and whether it looks through the camera of the time cursor.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_dsl_record_derive::DslReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct RemodelingModelView {
    #[value(default)]
    pub representation: String,
    pub display: String,
    pub viewing: bool,
    pub selected_occurrence: String,
}

impl Default for RemodelingModelView {
    fn default() -> Self { Self { representation: String::new(), display: RemodelingDisplay::default().word().into(), viewing: false, selected_occurrence: String::new() } }
}

impl RemodelingModelView {
    /// 🎨️ The display mode these settings name.
    pub fn display(&self) -> RemodelingDisplay { RemodelingDisplay::from_word(&self.display).unwrap_or_default() }
}

#[derive(semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, Clone, Debug, PartialEq, ToValue, FromValue, semio_os_kernel::DslArtifact, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase")]
#[dsl(layout = "lines")]
#[artifact(id = "s.remodel.remodeling.modelwindowconfig", extension = "remodelingmodelwindowcfg")]
pub struct RemodelingModelWindowConfig {
    #[dsl(block)]
    pub camera: store::Viewport3dOrbit,
    #[dsl(block)]
    pub layers: RemodelingLayerVisibility,
    #[dsl(block)]
    #[value(default)]
    pub mesh_edit: RemodelingMeshEditSettings,
    #[dsl(block)]
    #[value(default)]
    pub view: RemodelingModelView,
}

impl Default for RemodelingModelWindowConfig {
    fn default() -> Self {
        Self {
            camera: store::Viewport3dOrbit { position: [4.0, -4.0, 3.0], target: [0.0; 3], zoom: 1.0, up: None },
            layers: RemodelingLayerVisibility::default(),
            mesh_edit: RemodelingMeshEditSettings::default(),
            view: RemodelingModelView::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "kebab-case")]
pub enum RemodelingModelWindowConfigMutation {
    SetCamera { camera: store::Viewport3dOrbit },
    SetLayers { layers: RemodelingLayerVisibility },
    SetMeshEdit { settings: RemodelingMeshEditSettings },
    SetView { view: RemodelingModelView },
}

impl protocol::Mutation<RemodelingModelWindowConfig> for RemodelingModelWindowConfigMutation {
    type Diff = RemodelingModelWindowConfigDiff;
    const DESCRIPTORS: &'static [protocol::MutationLeafDescriptor] = &[protocol::MutationLeafDescriptor {
        schema_version: 1,
        owner: "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/🧊️model/🪟️windows/🧊️model/🎚️config",
        semantic_kind: "set-camera",
        display_name: "Set Remodeling Model Window Camera",
        emoji: "🎚️",
        aggregate_variant: "SetCamera",
        payload_schema: "remodeling.modelwindowconfig",
        text_opcode: None,
        binary_tag: None,
        invertibility: protocol::MutationInvertibility::ExplicitMutation,
        diff_participation: protocol::MutationDiffParticipation::Detect,
        outcome_classes: &[protocol::MutationOutcomeClass::Applied],
        composition: protocol::MutationComposition::Atomic,
        required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
    }, protocol::MutationLeafDescriptor {
        schema_version: 1,
        owner: "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/🧊️model/🪟️windows/🧊️model/🎚️config",
        semantic_kind: "set-layers",
        display_name: "Set Remodeling Model Window Layers",
        emoji: "🎚️",
        aggregate_variant: "SetLayers",
        payload_schema: "remodeling.modelwindowconfig",
        text_opcode: None,
        binary_tag: None,
        invertibility: protocol::MutationInvertibility::ExplicitMutation,
        diff_participation: protocol::MutationDiffParticipation::Detect,
        outcome_classes: &[protocol::MutationOutcomeClass::Applied],
        composition: protocol::MutationComposition::Atomic,
        required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
    }, protocol::MutationLeafDescriptor {
        schema_version: 1,
        owner: "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/🧊️model/🪟️windows/🧊️model/🎚️config",
        semantic_kind: "set-mesh-edit",
        display_name: "Set Remodeling Model Window Mesh Edit",
        emoji: "🎚️",
        aggregate_variant: "SetMeshEdit",
        payload_schema: "remodeling.modelwindowconfig",
        text_opcode: None,
        binary_tag: None,
        invertibility: protocol::MutationInvertibility::ExplicitMutation,
        diff_participation: protocol::MutationDiffParticipation::Detect,
        outcome_classes: &[protocol::MutationOutcomeClass::Applied],
        composition: protocol::MutationComposition::Atomic,
        required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
    }, protocol::MutationLeafDescriptor {
        schema_version: 1,
        owner: "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/🧊️model/🪟️windows/🧊️model/🎚️config",
        semantic_kind: "set-view",
        display_name: "Set Remodeling Model Window View",
        emoji: "🎚️",
        aggregate_variant: "SetView",
        payload_schema: "remodeling.modelwindowconfig",
        text_opcode: None,
        binary_tag: None,
        invertibility: protocol::MutationInvertibility::ExplicitMutation,
        diff_participation: protocol::MutationDiffParticipation::Detect,
        outcome_classes: &[protocol::MutationOutcomeClass::Applied],
        composition: protocol::MutationComposition::Atomic,
        required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
    }];
    fn descriptor(&self) -> &'static protocol::MutationLeafDescriptor {
        match self {
            Self::SetCamera { .. } => &Self::DESCRIPTORS[0],
            Self::SetLayers { .. } => &Self::DESCRIPTORS[1],
            Self::SetMeshEdit { .. } => &Self::DESCRIPTORS[2],
            Self::SetView { .. } => &Self::DESCRIPTORS[3],
        }
    }
}

impl protocol::ColdMutation<RemodelingModelWindowConfig> for RemodelingModelWindowConfigMutation {
    type ReferenceDiff = RemodelingModelWindowConfigDiff;
    fn diff(&self, base: &RemodelingModelWindowConfig) -> protocol::MutationOutcome<Self::ReferenceDiff> {
        let diff = match self {
            Self::SetCamera { camera } => RemodelingModelWindowConfigDiff { camera: (&base.camera != camera).then(|| camera.clone()), ..Default::default() },
            Self::SetLayers { layers } => RemodelingModelWindowConfigDiff { layers: (&base.layers != layers).then(|| layers.clone()), ..Default::default() },
            Self::SetMeshEdit { settings } => RemodelingModelWindowConfigDiff { mesh_edit: (&base.mesh_edit != settings).then(|| settings.clone()), ..Default::default() },
            Self::SetView { view } => RemodelingModelWindowConfigDiff { view: (&base.view != view).then(|| view.clone()), ..Default::default() },
        };
        match protocol::DiffAlgebra::<RemodelingModelWindowConfig>::is_empty(&diff) {
            true => protocol::MutationOutcome::empty().warning("mutation.no-op", "Window configuration is unchanged."),
            false => protocol::MutationOutcome::new(diff),
        }
    }
    fn inverse(&self, base: &RemodelingModelWindowConfig) -> Result<Vec<Self>, semio_framework_value::ValueError> {
        Ok(vec![match self {
            Self::SetCamera { .. } => Self::SetCamera { camera: base.camera.clone() },
            Self::SetLayers { .. } => Self::SetLayers { layers: base.layers.clone() },
            Self::SetMeshEdit { .. } => Self::SetMeshEdit { settings: base.mesh_edit.clone() },
            Self::SetView { .. } => Self::SetView { view: base.view.clone() },
        }])
    }
}

/// 📜️ Record-backed text form — the derived `__dsl_spec` grammar inside this window kind's semio
/// text envelope, the same shape every sibling window config prints.
impl pack::snapshot::ArtifactDsl for RemodelingModelWindowConfig {
    const EXTENSION: &'static str = Self::__DSL_EXTENSION;
    fn envelope_id() -> &'static str {
        Self::__DSL_ENVELOPE_ID
    }
    fn parse_dsl(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let body = store::semio_format::split_text_preamble(text).map_or(text, |(_, body)| body);
        let record = semio_framework_dsl_record::parse(body, &Self::__dsl_spec(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Document })?;
        Self::__dsl_from_record(&record)
    }
    fn print_dsl(&self) -> String {
        let body = semio_framework_dsl_record::print(&self.__dsl_to_record(), &Self::__dsl_spec(), semio_framework_dsl_record::JoinMode::Document);
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid Remodeling model window envelope");
        store::semio_format::wrap_text(&envelope, &body)
    }
}

/// 🎒️ Record-backed pack form. `record_spec` is what the retained window-config loader reads to
/// decode a mounted pack field-by-field; returning `None` here would fail every retained load of
/// this window kind with `WindowConfigPackLoadDiagnostic::TypedState`.
impl pack::snapshot::ArtifactPack for RemodelingModelWindowConfig {
    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        let body = store::pack_rt::encode_document(&Self::__dsl_spec(), &self.__dsl_to_record(), options)?;
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1).map_err(|error| store::PackError::from(error.into_value_error()))?;
        Ok(store::semio_format::wrap_binary(&envelope, &body))
    }
    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, body) = store::semio_format::unwrap_binary(bytes).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _) = store::pack_rt::decode_document(&body, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, body) = store::semio_format::unwrap_binary_source(source).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _) = store::pack_rt::decode_document_from_source(&body, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> {
        Some(Self::__dsl_spec())
    }
}
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for RemodelingModelWindowConfig {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}

impl OriginalArtifactPackReceiving for RemodelingModelWindowConfig {
    type Receiving = OriginalSnapshotRecordReceiving<Self>;

    fn original_pack_birth_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: std::mem::size_of::<Self::Receiving>(), depth: 1, ..Default::default() }
    }

    fn admit_original_pack(
        source: &[u8],
        limits: protocol::PackLimits,
        native: &NativeDecodeControl<'_>,
        grant: RetainedCloneGrant,
    ) -> Result<Option<(Self::Receiving, RetainedCloneProgress)>, ValueError> {
        Self::Receiving::admit(source, <Self as pack::snapshot::ArtifactDsl>::envelope_id(), limits, native, grant)
    }
}

impl store::ConfigRecord for RemodelingModelWindowConfig {}
impl protocol::OpText for RemodelingModelWindowConfigMutation {
    fn print_op(&self) -> String { semio_framework_pack_json::to_json_string(self) }
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> { semio_framework_pack_json::from_json_str(line, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| semio_framework_diagnostic::TextError::from_value_error(error, semio_framework_diagnostic::TextSpan::at(1, 1))) }
}
impl protocol::OpBinary for RemodelingModelWindowConfigMutation {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> { Ok(protocol::os_pack::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(self))) }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        let value = protocol::os_pack::pack_rt::decode_wire_value(bytes).map_err(|error| protocol::ProtocolError::Malformed { what: "window config operation", offset: 0, detail: error.to_string() })?; semio_framework_value::FromValue::from_value(value).map_err(|error: semio_framework_value::ValueError| protocol::ProtocolError::Malformed { what: "window config operation", offset: 0, detail: error.to_string() })
    }
}
semio_os_kernel::original_pack_value_operation_receiving!(RemodelingModelWindowConfigMutation, raw);

impl RemodelingModelWindowConfigMutation {
    fn target_segment(&self, index: usize) -> Result<&'static [u8], ValueError> {
        if index != 0 {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "Window target segment is absent"));
        }
        Ok(match self {
            Self::SetCamera { .. } => b"camera",
            Self::SetLayers { .. } => b"layers",
            Self::SetMeshEdit { .. } => b"meshEdit",
            Self::SetView { .. } => b"view",
        })
    }
}

impl store::os_store::ArtifactOperationTargets for RemodelingModelWindowConfigMutation {
    fn len(&self) -> usize { 1 }

    fn segment_len(&self, index: usize) -> Result<usize, ValueError> {
        Ok(self.target_segment(index)?.len())
    }

    fn read_segment(&self, index: usize, offset: usize, output: &mut [u8]) -> Result<usize, ValueError> {
        let source = self.target_segment(index)?.get(offset..).ok_or_else(|| {
            ValueError::literal(ValueRefusalKind::InvalidValue, "Window target offset is outside its source")
        })?;
        let count = source.len().min(output.len());
        output[..count].copy_from_slice(&source[..count]);
        Ok(count)
    }
}

impl semio_plugin::app::WindowConfigApplyMutation<RemodelingModelWindowConfig> for RemodelingModelWindowConfigMutation {
    fn exchange(self, post: &mut RemodelingModelWindowConfig) -> Result<Self, (semio_framework_value::ValueError, Self)> {
        Ok(match self {
            Self::SetCamera { camera } => Self::SetCamera { camera: std::mem::replace(&mut post.camera, camera) },
            Self::SetLayers { layers } => Self::SetLayers { layers: std::mem::replace(&mut post.layers, layers) },
            Self::SetMeshEdit { settings } => Self::SetMeshEdit { settings: std::mem::replace(&mut post.mesh_edit, settings) },
            Self::SetView { view } => Self::SetView { view: std::mem::replace(&mut post.view, view) },
        })
    }
}

pub struct RemodelingModelWindowConfigOwner;

impl semio_plugin::WindowConfigOwner for RemodelingModelWindowConfigOwner {
    fn initial_state_demands()->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{Ok(semio_framework_value::RetirementDemand{copy_bytes:2*std::mem::size_of::<Self::State>(),depth:1,..Default::default()})}
    fn initial_state(grant:semio_framework_value::RetainedCloneGrant)->Result<(Self::State,semio_framework_value::RetainedCloneProgress),semio_framework_value::ValueError>{let d=Self::initial_state_demands()?;if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,d){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original window config birth is not funded"))}Ok((Self::State::default(),semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}
    fn initial_state_pack_source(state:&Self::State)->Result<(&dyn semio_framework_dsl_record::native_encoding::FieldProjectionSource,semio_framework_dsl_record::BorrowedRecordSpec),semio_framework_value::ValueError>{Ok((state,<Self::State as semio_framework_dsl_record::BorrowedDslRecord>::RECORD))}
    const WINDOW_KIND_ID: &'static str = super::REMODELING_PLAY_WINDOW_MAIN;
    const SCHEMA: &'static str = "remodeling.modelwindowconfig";
    const MAXIMUM_PUBLICATION_BYTES: usize = 65_536;
    type State = RemodelingModelWindowConfig;
    type Mutation = RemodelingModelWindowConfigMutation;
    type Edit = semio_plugin::app::WindowConfigApplyEdit<RemodelingModelWindowConfig, RemodelingModelWindowConfigMutation>;
    const MAXIMUM_PREPARATION_DEPTH: usize = 64;
    fn build_retained_edit() -> std::sync::Arc<Self::Edit> { std::sync::Arc::new(semio_plugin::app::WindowConfigApplyEdit::new()) }
    fn preparation_source_birth() -> semio_framework_value::retained_clone::RetainedCloneBirthDemand { semio_plugin::bounded_window_config_preparation_source_birth::<Self>() }
    fn build_store_owners(grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::State, Self::Mutation>, semio_framework_value::retained_clone::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::State, Self::Mutation>> { semio_plugin::bounded_window_config_store_owners::<Self>(grant) }
    fn build_one_item_preparation_factory() -> std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::State, Self::Mutation>> { semio_plugin::bounded_window_config_preparation_factory::<Self>() }
    fn native_pair_demands() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { Ok(semio_plugin::window_config_native_pair_demands::<Self::State>()) }

    fn admit_native_pair(pack: &[u8], spr: &[u8], pack_limits: protocol::PackLimits, history_limits: store::os_store::codec_registry::native_snapshot::OriginalArtifactHistoryReadLimits, native: &mut semio_framework_value::NativeDecodeControl<'_>, grant: semio_framework_value::RetainedCloneGrant, output: &mut Option<Box<dyn semio_plugin::WindowConfigNativePairReceiving<Self::State>>>) -> Result<semio_framework_value::RetainedCloneProgress, store::os_store::codec_registry::native_snapshot::OriginalArtifactPairFailure> {
        semio_plugin::admit_window_config_native_pair::<Self::State>(pack, spr, pack_limits, history_limits, native, grant, output)
    }

    fn native_operation_wire() -> store::os_store::ArtifactOperationWire<Self::Mutation> {
        store::os_store::original_edit::with_original_edit_message(store::os_store::ArtifactOperationWire::canonical().with_original_wire_value_receiving().with_original_target(|operation| Some(operation)))
    }

    fn store_disposer_birth() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { semio_plugin::bounded_window_config_store_disposer_birth::<Self>() }
    fn build_store_disposer() -> Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::State, Self::Mutation>>> { semio_plugin::bounded_window_config_store_disposer::<Self>() }
}

pub fn current<C>(view: &semio_plugin::ConfigView<'_, C>) -> RemodelingModelWindowConfig { view.window::<RemodelingModelWindowConfigOwner>().cloned().unwrap_or_default() }
pub fn from_snapshot(snapshot: Option<&semio_plugin::WindowConfigSnapshot>) -> RemodelingModelWindowConfig { snapshot.and_then(|snapshot| snapshot.get::<RemodelingModelWindowConfigOwner>()).cloned().unwrap_or_default() }
pub fn addressed_camera(view: &semio_plugin::ViewModel, camera: store::Viewport3dOrbit) -> Result<semio_plugin::WindowConfigMutation, semio_plugin::Fault> {
    let id = view.window_id.as_deref().ok_or_else(|| semio_plugin::Fault::from("remodeling-model-window-required"))?;
    let kind = view.window_instances.iter().find(|window| window.id == id).map(|window| window.window_kind_id.as_str()).ok_or_else(|| semio_plugin::Fault::from("remodeling-window-stale"))?;
    if kind != super::REMODELING_PLAY_WINDOW_MAIN { return Err(semio_plugin::Fault::from("remodeling-model-window-kind-required")); }
    Ok(semio_plugin::WindowConfigMutation::of::<RemodelingModelWindowConfigOwner>(id, RemodelingModelWindowConfigMutation::SetCamera { camera }))
}
pub fn addressed_layers(view: &semio_plugin::ViewModel, layers: RemodelingLayerVisibility) -> Result<semio_plugin::WindowConfigMutation, semio_plugin::Fault> {
    let id = view.window_id.as_deref().ok_or_else(|| semio_plugin::Fault::from("remodeling-model-window-required"))?;
    let kind = view.window_instances.iter().find(|window| window.id == id).map(|window| window.window_kind_id.as_str()).ok_or_else(|| semio_plugin::Fault::from("remodeling-window-stale"))?;
    if kind != super::REMODELING_PLAY_WINDOW_MAIN { return Err(semio_plugin::Fault::from("remodeling-model-window-kind-required")); }
    Ok(semio_plugin::WindowConfigMutation::of::<RemodelingModelWindowConfigOwner>(id, RemodelingModelWindowConfigMutation::SetLayers { layers }))
}
/// 🪟️ The write of `settings` into the Model window `id`.
pub fn addressed_view(id: &str, settings: RemodelingModelView) -> semio_plugin::WindowConfigMutation { semio_plugin::WindowConfigMutation::of::<RemodelingModelWindowConfigOwner>(id, RemodelingModelWindowConfigMutation::SetView { view: settings }) }

/// 🎯️ The Model window a panel control or window action speaks for: the dispatching window, else the focused one.
pub fn addressed_mesh_edit(view: &semio_plugin::ViewModel, mesh_edit: RemodelingMeshEditSettings) -> Result<semio_plugin::WindowConfigMutation, semio_plugin::Fault> {
    let id = view.window_id.as_deref().or(view.focused_window_id.as_deref()).ok_or_else(|| semio_plugin::Fault::from("remodeling-model-window-required"))?;
    let kind = view.window_instances.iter().find(|window| window.id == id).map(|window| window.window_kind_id.as_str()).ok_or_else(|| semio_plugin::Fault::from("remodeling-window-stale"))?;
    if kind != super::REMODELING_PLAY_WINDOW_MAIN { return Err(semio_plugin::Fault::from("remodeling-model-window-kind-required")); }
    Ok(semio_plugin::WindowConfigMutation::of::<RemodelingModelWindowConfigOwner>(id, RemodelingModelWindowConfigMutation::SetMeshEdit { settings: mesh_edit }))
}

//#region 🔺️Diff
/// 🔺️ Sparse field delta for the window configuration; an absent field is untouched.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase", default)]
pub struct RemodelingModelWindowConfigDiff {
    pub camera: Option<store::Viewport3dOrbit>,
    pub layers: Option<RemodelingLayerVisibility>,
    pub mesh_edit: Option<RemodelingMeshEditSettings>,
    pub view: Option<RemodelingModelView>,
}

impl protocol::MutationDiff<RemodelingModelWindowConfig> for RemodelingModelWindowConfigDiff {}

impl protocol::ColdMutationDiff<RemodelingModelWindowConfig> for RemodelingModelWindowConfigDiff {
    fn absorb(&mut self, other: Self) {
        if other.camera.is_some() {
            self.camera = other.camera;
        }
        if other.layers.is_some() {
            self.layers = other.layers;
        }
        if other.mesh_edit.is_some() {
            self.mesh_edit = other.mesh_edit;
        }
        if other.view.is_some() {
            self.view = other.view;
        }
    }

    fn apply(&self, unpublished: &mut RemodelingModelWindowConfig, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let base = &*unpublished;
        let mut next = base.clone();
        if let Some(camera) = &self.camera {
            next.camera = camera.clone();
        }
        if let Some(layers) = &self.layers {
            next.layers = layers.clone();
        }
        if let Some(mesh_edit) = &self.mesh_edit {
            next.mesh_edit = mesh_edit.clone();
        }
        if let Some(view) = &self.view {
            next.view = view.clone();
        }
        *unpublished = next;
        Ok(())
    }
}

impl protocol::DiffAlgebra<RemodelingModelWindowConfig> for RemodelingModelWindowConfigDiff {
    fn is_empty(&self) -> bool {
        self == &Self::default()
    }
}

impl protocol::ColdDiffAlgebra<RemodelingModelWindowConfig> for RemodelingModelWindowConfigDiff {
    fn inverse(&self, base: &RemodelingModelWindowConfig) -> Self {
        Self {
            camera: self.camera.as_ref().map(|_| base.camera.clone()),
            layers: self.layers.as_ref().map(|_| base.layers.clone()),
            mesh_edit: self.mesh_edit.as_ref().map(|_| base.mesh_edit.clone()),
            view: self.view.as_ref().map(|_| base.view.clone()),
        }
    }
}
//#endregion 🔺️Diff
