//! 🧮️ CAD application preferences shared by the artifact instance. Camera, sun, and Dislocate
//! preferences belong to exact concrete window owners beside the world windows.

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;

//#region 🧩️Modules
#[path = "🧬️schema/🦀️.rs"]
pub mod schema;
//#endregion 🧩️Modules

use protocol::Mutation;
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️WindowView
/// 🎨️ How one world window paints solids.
pub const CAD_DISPLAY_MODES: [&str; 4] = ["shaded", "shadedEdges", "wireframe", "xray"];
/// 🫵️ What hover and selection may reach in one world window.
pub const CAD_PICK_FILTERS: [&str; 5] = ["all", "object", "face", "edge", "vertex"];
/// ✂️ The axis a window's section plane cuts across, or `off`.
pub const CAD_SECTION_AXES: [&str; 4] = ["off", "x", "y", "z"];
/// 👁️ The most objects one window may isolate away, bounded by the window-config publication envelope.
pub const CAD_ISOLATION_MAXIMUM_IDS: usize = 1_000;
/// 🧲️ The object snaps one world window can switch off, in the order the scene index ranks them.
pub const CAD_SNAP_KINDS: [&str; 10] = ["endpoint", "intersection", "midpoint", "center", "quadrant", "perpendicular", "tangent", "edge", "nearest", "grid"];

/// ▦ The grid steps one world window offers, metres.
pub const CAD_GRID_STEPS: [f64; 5] = [0.1, 0.25, 0.5, 1.0, 5.0];

/// 👁️ One world window's local view state: display mode, pick filter, section plane, isolation and the last framing request.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct CadWindowView {
    pub display_mode: String,
    pub pick_filter: String,
    pub section_axis: String,
    pub section_offset: f64,
    pub section_minimum: f64,
    pub section_maximum: f64,
    pub section_flipped: bool,
    pub isolation_hidden_ids: Vec<String>,
    pub snaps_off: Vec<String>,
    pub grid_step: f64,
    pub frame_count: u32,
    pub frame_basis: u32,
    #[dsl(coord)]
    pub frame_minimum: [f64; 3],
    #[dsl(coord)]
    pub frame_maximum: [f64; 3],
}

impl Default for CadWindowView {
    fn default() -> Self {
        Self { display_mode: "shadedEdges".into(), pick_filter: "all".into(), section_axis: "off".into(), section_offset: 0.0, section_minimum: -10.0, section_maximum: 10.0, section_flipped: false, isolation_hidden_ids: Vec::new(), snaps_off: Vec::new(), grid_step: 1.0, frame_count: 0, frame_basis: 0, frame_minimum: [0.0; 3], frame_maximum: [0.0; 3] }
    }
}

impl CadWindowView {
    /// 🖊️ Whether the renderers draw outlines.
    pub fn show_edges(&self) -> bool {
        self.display_mode != "shaded"
    }

    /// 🌗️ The selection lane's `shading` word, `None` for opaque surfaces.
    pub fn shading(&self) -> Option<&'static str> {
        match self.display_mode.as_str() {
            "wireframe" => Some("wireframe"),
            "xray" => Some("xray"),
            _ => None,
        }
    }

    /// 🫵️ The renderers' granularity filter.
    pub fn pick_granularity(&self) -> Option<semio_plugin::World3dPickGranularity> {
        match self.pick_filter.as_str() {
            "object" => Some(semio_plugin::World3dPickGranularity::Shape),
            "face" => Some(semio_plugin::World3dPickGranularity::Face),
            "edge" => Some(semio_plugin::World3dPickGranularity::Edge),
            "vertex" => Some(semio_plugin::World3dPickGranularity::Vertex),
            _ => None,
        }
    }

    /// 🧩️ The component granularity the filter picks at; `None` when whole objects are picked.
    pub fn pick_component(&self) -> Option<&str> {
        matches!(self.pick_filter.as_str(), "face" | "edge" | "vertex").then_some(self.pick_filter.as_str())
    }

    /// ✂️ The capped section plane: geometry beyond `section_offset` along the axis (before it when flipped) is removed.
    pub fn section(&self) -> Option<semio_plugin::World3dSection> {
        let axis = ["x", "y", "z"].iter().position(|axis| *axis == self.section_axis)?;
        let (mut origin, mut normal) = ([0.0; 3], [0.0; 3]);
        origin[axis] = self.section_offset;
        normal[axis] = if self.section_flipped { -1.0 } else { 1.0 };
        Some(semio_plugin::World3dSection::new(origin, normal).capped(semio_plugin::World3dTone::Neutral))
    }

    /// 👁️ Whether this window's isolation keeps the object on screen.
    pub fn shows(&self, object_id: &str) -> bool {
        !self.isolation_hidden_ids.iter().any(|id| id == object_id)
    }

    /// 🔭️ The fit revision and bounds of the last framing request while the pane still holds the object set it framed (`basis`).
    pub fn framing(&self, basis: u32) -> Option<(u32, ([f64; 3], [f64; 3]))> {
        (self.frame_count > 0 && self.frame_basis == basis).then(|| (basis.wrapping_add(self.frame_count), (self.frame_minimum, self.frame_maximum)))
    }
}
//#endregion 🔖️WindowView

//#region 🔖️Config
/// 🎛️ Handle preferences persisted by one exact CAD world-window configuration owner.
#[derive(Clone, Copy, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct CadDislocateOptions {
    pub move_enabled: bool,
    pub rotate_enabled: bool,
}

impl Default for CadDislocateOptions {
    fn default() -> Self {
        Self { move_enabled: true, rotate_enabled: true }
    }
}

/// 🌞️ Local `dsl::DslRecord`-able mirror of `semio_plugin::WorldSunConfig` (foreign,
/// out-of-scope crate — cannot gain a `dsl` derive there). `cad_sun_config_from_world`/
/// `cad_sun_config_to_world` convert at the boundary; field-for-field identical otherwise.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct CadSunConfig {
    pub enabled: bool,
    pub azimuth: f64,
    pub elevation: f64,
    pub intensity: f64,
    pub color: String,
}

impl Default for CadSunConfig {
    fn default() -> Self {
        Self { enabled: false, azimuth: 45.0, elevation: 35.0, intensity: 0.85, color: "#ffffff".into() }
    }
}

pub fn cad_sun_config_from_world(sun: &semio_plugin::WorldSunConfig) -> CadSunConfig {
    CadSunConfig { enabled: sun.enabled, azimuth: sun.azimuth, elevation: sun.elevation, intensity: sun.intensity, color: sun.color.clone() }
}

pub fn cad_sun_config_to_world(sun: &CadSunConfig) -> semio_plugin::WorldSunConfig {
    semio_plugin::WorldSunConfig { enabled: sun.enabled, azimuth: sun.azimuth, elevation: sun.elevation, intensity: sun.intensity, color: sun.color.clone() }
}

/// 🧮️ B1/WORKFLOWS-END-TO-END-TYPED-PORTS: cad's real `ArtifactApp::Config` — see the region doc
/// comment above for the full absorption story.
/// The per-frame engagement state (action line, REPL step, live session, repeat-last) is NOT config: it lives in the
/// addressed world window's transient (`🪟️windows/🫧️transient`, design §17.4 of ticket 26/09/30/NON-DESTRUCTIVE-HISTORY-EDITING).
#[derive(semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, Clone, Debug, PartialEq, ToValue, FromValue, semio_os_kernel::DslArtifact, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
#[artifact(extension = "cadcfg")]
#[artifact(id = "cad.config")]
#[dsl(layout = "lines")]
pub struct CadConfig {
    /// 🕹️ FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM (26/08/14): mesh object/vertex/edge/face
    /// selection AND hover are now the framework-owned `"cad"` interaction domain
    /// (`InteractionView::selection("cad")`/`.hover("cad", "pointer")`) — `selected_object_ids`,
    /// `selection_method`, `hovered_object_id`, `hovered_target`, `active_object_id` (now
    /// `DomainSelection::anchor_id`) and `component_selection` are DELETED, not migrated in place.
    /// 👁️ Node (document-tree) selection stays app-owned — not a mesh-geometry granularity.
    pub selected_node_ids: Vec<String>,
    /// 🐁️ Hovered reference-overlay id (per-pane background image) — app-owned, distinct from the
    /// framework `"cad"` domain's mesh hover; was piggy-backed onto the deleted `hovered_object_id`
    /// via a `"reference:"` string prefix, now its own field.
    pub hovered_reference_id: Option<String>,
    /// 👁️ Was `CadPlayRuntime::active_example_id`.
    pub active_example_id: Option<String>,
    /// 👁️ Was `CadPlayRuntime::selected_reference_model_definition_id`.
    pub selected_reference_model_definition_id: Option<String>,
    /// 👁️ Was `CadPlayRuntime::selected_reference_id`.
    pub selected_reference_id: Option<String>,
    /// 🧩️ Host-pushed `ProgramContributionEntry[]` JSON for `cad.computer` hot-swap installs.
    #[value(default = "default_contributions_json")]
    pub contributions_json: String,
}

//#region 🔖️ArtifactCodec
/// 📜️ Handcrafted ArtifactDsl (P6): uses this type's `__dsl_*` helpers + parse/print, not derive emission.
impl pack::snapshot::ArtifactDsl for CadConfig {
    const EXTENSION: &'static str = Self::__DSL_EXTENSION;
    fn envelope_id() -> &'static str {
        Self::__DSL_ENVELOPE_ID
    }
    fn parse_dsl(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let body = match store::semio_format::split_text_preamble(text) {
            Ok((_, rest)) => rest,
            Err(_) => text,
        };
        let record = semio_framework_dsl_record::parse(body, &Self::__dsl_spec(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Document })?;
        Self::__dsl_from_record(&record)
    }
    fn print_dsl(&self) -> String {
        let body = semio_framework_dsl_record::print(&self.__dsl_to_record(), &Self::__dsl_spec(), semio_framework_dsl_record::JoinMode::Document);
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid envelope_id");
        store::semio_format::wrap_text(&envelope, &body)
    }
}

/// 📦️ Handcrafted ArtifactPack (P6): envelope-wrapped pack body via `__dsl_*` record lowering.
impl pack::snapshot::ArtifactPack for CadConfig {
    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        let inner = store::pack_rt::encode_document(&Self::__dsl_spec(), &self.__dsl_to_record(), options)?;
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1).map_err(|e| store::PackError::from(e.into_value_error()))?;
        Ok(store::semio_format::wrap_binary(&envelope, &inner))
    }
    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, inner) = store::semio_format::unwrap_binary(bytes).map_err(|e| store::PackError::from(e.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _report) = store::pack_rt::decode_document(&inner, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, inner) = store::semio_format::unwrap_binary_source(source).map_err(|e| store::PackError::from(e.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _report) = store::pack_rt::decode_document_from_source(&inner, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> {
        Some(Self::__dsl_spec())
    }
}
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for CadConfig {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}

//#endregion 🔖️ArtifactCodec

fn default_contributions_json() -> String {
    "[]".into()
}

impl Default for CadConfig {
    fn default() -> Self {
        Self {
            selected_node_ids: Vec::new(),
            hovered_reference_id: None,
            active_example_id: None,
            selected_reference_model_definition_id: None,
            selected_reference_id: None,
            contributions_json: default_contributions_json(),
        }
    }
}

impl store::ConfigRecord for CadConfig {}

/// 🧭️ Explicit set-or-clear of an optional text field: an absent patch field leaves it untouched, `value: None` clears it — a bare
/// `Option<Option<String>>` would collapse the two on the wire.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase", default)]
pub struct CadTextSet {
    pub value: Option<String>,
}

/// 🔺️ Sparse delta of the artifact-wide preferences: only the fields a mutation actually changes.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase", default)]
pub struct CadConfigDiff {
    #[value(skip_serializing_if = "Option::is_none")]
    pub selected_node_ids: Option<Vec<String>>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub hovered_reference_id: Option<CadTextSet>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub active_example_id: Option<CadTextSet>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub selected_reference_model_definition_id: Option<CadTextSet>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub selected_reference_id: Option<CadTextSet>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub contributions_json: Option<String>,
}

impl protocol::MutationDiff<CadConfig> for CadConfigDiff {}

impl protocol::ColdMutationDiff<CadConfig> for CadConfigDiff {
    fn absorb(&mut self, other: Self) {
        macro_rules! take {
            ($field:ident) => {
                if other.$field.is_some() {
                    self.$field = other.$field;
                }
            };
        }
        take!(selected_node_ids);
        take!(hovered_reference_id);
        take!(active_example_id);
        take!(selected_reference_model_definition_id);
        take!(selected_reference_id);
        take!(contributions_json);
    }

    fn apply(&self, unpublished: &mut CadConfig, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let base = &*unpublished;
        *unpublished = CadConfig {
            selected_node_ids: self.selected_node_ids.clone().unwrap_or_else(|| base.selected_node_ids.clone()),
            hovered_reference_id: self.hovered_reference_id.as_ref().map_or_else(|| base.hovered_reference_id.clone(), |set| set.value.clone()),
            active_example_id: self.active_example_id.as_ref().map_or_else(|| base.active_example_id.clone(), |set| set.value.clone()),
            selected_reference_model_definition_id: self.selected_reference_model_definition_id.as_ref().map_or_else(|| base.selected_reference_model_definition_id.clone(), |set| set.value.clone()),
            selected_reference_id: self.selected_reference_id.as_ref().map_or_else(|| base.selected_reference_id.clone(), |set| set.value.clone()),
            contributions_json: self.contributions_json.clone().unwrap_or_else(|| base.contributions_json.clone()),
        };
        Ok(())
    }
}

impl protocol::DiffAlgebra<CadConfig> for CadConfigDiff {
    fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

impl protocol::ColdDiffAlgebra<CadConfig> for CadConfigDiff {
    fn inverse(&self, base: &CadConfig) -> Self {
        Self {
            selected_node_ids: self.selected_node_ids.as_ref().map(|_| base.selected_node_ids.clone()),
            hovered_reference_id: self.hovered_reference_id.as_ref().map(|_| CadTextSet { value: base.hovered_reference_id.clone() }),
            active_example_id: self.active_example_id.as_ref().map(|_| CadTextSet { value: base.active_example_id.clone() }),
            selected_reference_model_definition_id: self.selected_reference_model_definition_id.as_ref().map(|_| CadTextSet { value: base.selected_reference_model_definition_id.clone() }),
            selected_reference_id: self.selected_reference_id.as_ref().map(|_| CadTextSet { value: base.selected_reference_id.clone() }),
            contributions_json: self.contributions_json.as_ref().map(|_| base.contributions_json.clone()),
        }
    }
}
//#endregion 🔖️Config

//#region 🔖️ConfigOperations
/// 🧮️ `CadConfig`'s operation enum: `Set` assigns the selection, hover, example and reference-selection fields of its payload
/// (application state mutates in tight clusters, e.g. `worldSelect` touches 5+ fields together); its diff carries only the fields that
/// differ from the base and its inverse is the absolute `Set` of the base values; `SetContributions` assigns the pushed contributions.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum CadConfigMutation {

    #[dsl(key = "set")]
    Set(SetEdit),
    #[dsl(key = "contributions")]
    SetContributions(SetContributionsEdit),
}

/// 📦️ `Set` payload record — wire-identical to the former named variant.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[dsl(keyword = "set")]
pub struct SetEdit {
    #[dsl(block)]
    pub config: Box<CadConfig>,
}

/// 📦️ `SetContributions` payload record — wire-identical to the former named variant.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[dsl(keyword = "contributions")]
pub struct SetContributionsEdit {
    pub json: String,
}
//#region 🔖️OpCodec
impl protocol::OpText for CadConfigMutation {
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        for (keyword, spec_fn) in &variants {
            let probe = format!("{} ", keyword);
            if line == keyword.as_str() || line.starts_with(&probe) {
                let record = semio_framework_dsl_record::parse(line, &(spec_fn.ordinary)(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Inline })?;
                return <Self as semio_framework_dsl_record::DslVariants>::from_named_record(keyword, &record);
            }
        }
        Err(semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue,(format!("unknown mutation line '{line}'")).to_string(),semio_framework_diagnostic::TextSpan::at(1,1)))
    }
    fn print_op(&self) -> String {
        let (keyword, record) = <Self as semio_framework_dsl_record::DslVariants>::to_named_record(self);
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        let spec_fn = variants.iter().find(|(k, _)| k == &keyword).map(|(_, s)| *s).expect("variant spec must exist for its own keyword");
        semio_framework_dsl_record::print(&record, &(spec_fn.ordinary)(), semio_framework_dsl_record::JoinMode::Inline)
    }
}

/// 🎯️ Handcrafted OpBinary (P6).
impl protocol::OpBinary for CadConfigMutation {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        const OP_BINARY_FORMAT: u8 = 1;
        let (keyword, record) = <Self as semio_framework_dsl_record::DslVariants>::to_named_record(self);
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        let ordinal = variants.iter().position(|(k, _)| *k == keyword).ok_or(protocol::ProtocolError::Malformed { what: "op variant", offset: 0, detail: format!("keyword {keyword:?} is not a declared variant") })?;
        let spec = (variants[ordinal].1.ordinary)();
        let body = store::pack_rt::encode_record_body(&spec, &record, &store::PackEncodeOptions::default()).map_err(protocol::ProtocolError::from)?;
        let mut out = Vec::with_capacity(body.len() + 3);
        out.push(OP_BINARY_FORMAT);
        store::pack_rt::write_varint_u64(&mut out, ordinal as u64);
        out.extend_from_slice(&body);
        Ok(out)
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        const OP_BINARY_FORMAT: u8 = 1;
        let mut reader = store::pack_rt::ByteReader::new(bytes);
        let format = reader.read_u8()?;
        if format != OP_BINARY_FORMAT {
            return Err(protocol::ProtocolError::Malformed { what: "op format", offset: 0, detail: format!("unsupported op format {format}") });
        }
        let ordinal = reader.read_varint_u64()?;
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        let (keyword, spec_fn) = variants.get(ordinal as usize).ok_or(protocol::ProtocolError::Malformed { what: "op variant", offset: 1, detail: format!("ordinal {ordinal} out of range for {} declared variants", variants.len()) })?;
        let spec = (spec_fn.ordinary)();
        let body = &bytes[reader.position()..];
        let (record, _report) = store::pack_rt::decode_record_body(body, &spec, &store::PackDecodeOptions::default()).map_err(protocol::ProtocolError::from)?;
        <Self as semio_framework_dsl_record::DslVariants>::from_named_record(keyword, &record).map_err(|error| protocol::ProtocolError::Malformed { what: "op record", offset: reader.position() as u64, detail: error.to_string() })
    }
}
semio_os_kernel::original_ordinal_operation_receiving!(CadConfigMutation);

//#endregion 🔖️OpCodec

impl Mutation<CadConfig> for CadConfigMutation {
    type Diff = CadConfigDiff;

    const DESCRIPTORS: &'static [protocol::MutationLeafDescriptor] = &[
        protocol::MutationLeafDescriptor {
            schema_version: 1,
            owner: "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🎛️set",
            semantic_kind: "set-config",
            display_name: "Set Configuration",
            emoji: "🎛️",
            aggregate_variant: "Set",
            payload_schema: "🧬️schema/🔣️.json",
            text_opcode: None,
            binary_tag: None,
            invertibility: protocol::MutationInvertibility::ExplicitMutation,
            diff_participation: protocol::MutationDiffParticipation::Detect,
            outcome_classes: &[protocol::MutationOutcomeClass::Applied, protocol::MutationOutcomeClass::NoOp],
            composition: protocol::MutationComposition::Atomic,
            required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
        },
        protocol::MutationLeafDescriptor {
            schema_version: 1,
            owner: "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🧮️set-contributions",
            semantic_kind: "set-contributions",
            display_name: "Set Contributions",
            emoji: "🧮️",
            aggregate_variant: "SetContributions",
            payload_schema: "🧬️schema/🔣️.json",
            text_opcode: None,
            binary_tag: None,
            invertibility: protocol::MutationInvertibility::ExplicitMutation,
            diff_participation: protocol::MutationDiffParticipation::Detect,
            outcome_classes: &[protocol::MutationOutcomeClass::Applied, protocol::MutationOutcomeClass::NoOp],
            composition: protocol::MutationComposition::Atomic,
            required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
        },
    ];

    fn descriptor(&self) -> &'static protocol::MutationLeafDescriptor {
        match self {
            CadConfigMutation::Set(_) => &Self::DESCRIPTORS[0],
            CadConfigMutation::SetContributions(_) => &Self::DESCRIPTORS[1],
        }
    }
}

impl protocol::ColdMutation<CadConfig> for CadConfigMutation {
    type ReferenceDiff = CadConfigDiff;
    fn diff(&self, base: &CadConfig) -> protocol::MutationOutcome<CadConfigDiff> {
        match self {
            CadConfigMutation::Set(SetEdit { config }) => {
                let next = config.as_ref();
                let diff = CadConfigDiff {
                    selected_node_ids: (base.selected_node_ids != next.selected_node_ids).then(|| next.selected_node_ids.clone()),
                    hovered_reference_id: (base.hovered_reference_id != next.hovered_reference_id).then(|| CadTextSet { value: next.hovered_reference_id.clone() }),
                    active_example_id: (base.active_example_id != next.active_example_id).then(|| CadTextSet { value: next.active_example_id.clone() }),
                    selected_reference_model_definition_id: (base.selected_reference_model_definition_id != next.selected_reference_model_definition_id).then(|| CadTextSet { value: next.selected_reference_model_definition_id.clone() }),
                    selected_reference_id: (base.selected_reference_id != next.selected_reference_id).then(|| CadTextSet { value: next.selected_reference_id.clone() }),
                    contributions_json: None,
                };
                if diff == CadConfigDiff::default() {
                    return protocol::MutationOutcome::new(diff).warning("mutation.no-op", "Config is already up to date.");
                }
                protocol::MutationOutcome::new(diff)
            }
            CadConfigMutation::SetContributions(SetContributionsEdit { json }) => {
                if &base.contributions_json == json {
                    return protocol::MutationOutcome::new(CadConfigDiff::default()).warning("mutation.no-op", "Contributions are already up to date.");
                }
                let _ = semio_s_artifact_cad_cad_inferences::validate_cad_computer_contributions(json);
                protocol::MutationOutcome::new(CadConfigDiff { contributions_json: Some(json.clone()), ..Default::default() })
            }
        }
    }
    fn inverse(&self, base: &CadConfig) -> Result<Vec<Self>, semio_framework_value::ValueError> {
        Ok(vec![match self {
            CadConfigMutation::Set(_) => CadConfigMutation::Set(SetEdit { config: Box::new(base.clone()) }),
            CadConfigMutation::SetContributions(_) => CadConfigMutation::SetContributions(SetContributionsEdit { json: base.contributions_json.clone() }),
        }])
    }
}
//#endregion 🔖️ConfigOperations

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
