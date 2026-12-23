//! 🎚️ Persisted local configuration for one exact WFC Bitmap Output window — whether the pinned
//! cells are marked over the inferred image, where the canvas looks, and which pixels the last
//! "collapse selected" run addressed. One instance PER PANE.

use semio_framework_value_derive::{FromValue, ToValue};

#[derive(semio_framework_dsl_record_derive::DslRecord, Clone, Debug, PartialEq, ToValue, FromValue, semio_os_kernel::DslArtifact, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase")]
#[dsl(layout = "lines")]
#[artifact(id = "s.wfc.bitmap.outputwindowconfig", extension = "wfcbitmapoutputwindowcfg")]
pub struct BitmapOutputWindowConfig {
    pub show_pins: bool,
    pub zoom: f64,
    /// 🎥️ The world point at the centre of the pane; `None` centres the bitmap.
    pub camera_x: Option<f64>,
    pub camera_y: Option<f64>,
    /// 🎯️ The `cell` ids the collapse tool solves.
    pub collapse_cells: Vec<String>,
}

impl Default for BitmapOutputWindowConfig {
    fn default() -> Self {
        Self { show_pins: true, zoom: 8.0, camera_x: None, camera_y: None, collapse_cells: Vec::new() }
    }
}

/// 🔺️ Field-sparse diff of [`BitmapOutputWindowConfig`]: each field is an optional absolute value.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct BitmapOutputWindowConfigDiff {
    pub show_pins: Option<bool>,
    pub zoom: Option<f64>,
    pub camera_x: Option<Option<f64>>,
    pub camera_y: Option<Option<f64>>,
    pub collapse_cells: Option<Vec<String>>,
}

impl protocol::DiffAlgebra<BitmapOutputWindowConfig> for BitmapOutputWindowConfigDiff {
    fn is_empty(&self) -> bool {
        self.show_pins.is_none() && self.zoom.is_none() && self.camera_x.is_none() && self.camera_y.is_none() && self.collapse_cells.is_none()
    }
}

impl protocol::ColdDiffAlgebra<BitmapOutputWindowConfig> for BitmapOutputWindowConfigDiff {
    fn inverse(&self, base: &BitmapOutputWindowConfig) -> Self {
        Self {
            show_pins: self.show_pins.as_ref().map(|_| base.show_pins.clone()),
            zoom: self.zoom.as_ref().map(|_| base.zoom),
            camera_x: self.camera_x.as_ref().map(|_| base.camera_x),
            camera_y: self.camera_y.as_ref().map(|_| base.camera_y),
            collapse_cells: self.collapse_cells.as_ref().map(|_| base.collapse_cells.clone()),
        }
    }
}

impl protocol::MutationDiff<BitmapOutputWindowConfig> for BitmapOutputWindowConfigDiff {}

impl protocol::ColdMutationDiff<BitmapOutputWindowConfig> for BitmapOutputWindowConfigDiff {
    fn absorb(&mut self, later: Self) {
        if later.show_pins.is_some() {
            self.show_pins = later.show_pins;
        }
        if later.zoom.is_some() {
            self.zoom = later.zoom;
        }
        if later.camera_x.is_some() {
            self.camera_x = later.camera_x;
        }
        if later.camera_y.is_some() {
            self.camera_y = later.camera_y;
        }
        if later.collapse_cells.is_some() {
            self.collapse_cells = later.collapse_cells;
        }
    }

    fn apply(&self, unpublished: &mut BitmapOutputWindowConfig, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let base = &*unpublished;
        let mut next = base.clone();
        if let Some(value) = &self.show_pins {
            next.show_pins.clone_from(value);
        }
        if let Some(value) = &self.zoom {
            next.zoom.clone_from(value);
        }
        if let Some(value) = &self.camera_x {
            next.camera_x.clone_from(value);
        }
        if let Some(value) = &self.camera_y {
            next.camera_y.clone_from(value);
        }
        if let Some(value) = &self.collapse_cells {
            next.collapse_cells.clone_from(value);
        }
        *unpublished = next;
        Ok(())
    }
}

/// 🪟️ The bitmap output window configuration's mutation vocabulary: one absolute setter per field group.
#[derive(Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[value(tag = "kind", rename_all = "kebab-case")]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum BitmapOutputWindowConfigMutation {
    SetShowPins { show_pins: bool },
    SetCamera { x: Option<f64>, y: Option<f64>, zoom: f64 },
    SetCollapseCells { cells: Vec<String> },
}
semio_os_kernel::original_pack_value_operation_receiving!(BitmapOutputWindowConfigMutation);

impl protocol::Mutation<BitmapOutputWindowConfig> for BitmapOutputWindowConfigMutation {
    type Diff = BitmapOutputWindowConfigDiff;
    const DESCRIPTORS: &'static [protocol::MutationLeafDescriptor] = &[
        protocol::MutationLeafDescriptor {
            schema_version: 1,
            owner: "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧩️output/🎚️config",
            semantic_kind: "set-show-pins",
            display_name: "Set Show Pins",
            emoji: "🪟️",
            aggregate_variant: "SetShowPins",
            payload_schema: "wfcbitmap.outputwindowconfig",
            text_opcode: None,
            binary_tag: None,
            invertibility: protocol::MutationInvertibility::ExplicitMutation,
            diff_participation: protocol::MutationDiffParticipation::Detect,
            outcome_classes: &[protocol::MutationOutcomeClass::Applied],
            composition: protocol::MutationComposition::Atomic,
            required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
        },
        protocol::MutationLeafDescriptor {
            schema_version: 1,
            owner: "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧩️output/🎚️config",
            semantic_kind: "set-camera",
            display_name: "Set Camera",
            emoji: "🪟️",
            aggregate_variant: "SetCamera",
            payload_schema: "wfcbitmap.outputwindowconfig",
            text_opcode: None,
            binary_tag: None,
            invertibility: protocol::MutationInvertibility::ExplicitMutation,
            diff_participation: protocol::MutationDiffParticipation::Detect,
            outcome_classes: &[protocol::MutationOutcomeClass::Applied],
            composition: protocol::MutationComposition::Atomic,
            required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
        },
        protocol::MutationLeafDescriptor {
            schema_version: 1,
            owner: "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧩️output/🎚️config",
            semantic_kind: "set-collapse-cells",
            display_name: "Set Collapse Cells",
            emoji: "🪟️",
            aggregate_variant: "SetCollapseCells",
            payload_schema: "wfcbitmap.outputwindowconfig",
            text_opcode: None,
            binary_tag: None,
            invertibility: protocol::MutationInvertibility::ExplicitMutation,
            diff_participation: protocol::MutationDiffParticipation::Detect,
            outcome_classes: &[protocol::MutationOutcomeClass::Applied],
            composition: protocol::MutationComposition::Atomic,
            required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
        },
    ];
    fn descriptor(&self) -> &'static protocol::MutationLeafDescriptor {
        match self {
            Self::SetShowPins { .. } => &Self::DESCRIPTORS[0],
            Self::SetCamera { .. } => &Self::DESCRIPTORS[1],
            Self::SetCollapseCells { .. } => &Self::DESCRIPTORS[2],
        }
    }
}

impl protocol::ColdMutation<BitmapOutputWindowConfig> for BitmapOutputWindowConfigMutation {
    type ReferenceDiff = BitmapOutputWindowConfigDiff;
    fn diff(&self, base: &BitmapOutputWindowConfig) -> protocol::MutationOutcome<BitmapOutputWindowConfigDiff> {
        let diff = match self {
            Self::SetShowPins { show_pins } => BitmapOutputWindowConfigDiff { show_pins: (base.show_pins != *show_pins).then(|| show_pins.clone()), ..Default::default() },
            Self::SetCamera { x, y, zoom } => BitmapOutputWindowConfigDiff { camera_x: (base.camera_x != *x).then_some(*x), camera_y: (base.camera_y != *y).then_some(*y), zoom: (base.zoom != *zoom).then_some(*zoom), ..Default::default() },
            Self::SetCollapseCells { cells } => BitmapOutputWindowConfigDiff { collapse_cells: (base.collapse_cells != *cells).then(|| cells.clone()), ..Default::default() },
        };
        if protocol::DiffAlgebra::<BitmapOutputWindowConfig>::is_empty(&diff) {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", "The window configuration already holds that value.");
        }
        protocol::MutationOutcome::new(diff)
    }
    fn inverse(&self, base: &BitmapOutputWindowConfig) -> Result<Vec<Self>, semio_framework_value::ValueError> {
        Ok(vec![match self {
            Self::SetShowPins { .. } => Self::SetShowPins { show_pins: base.show_pins },
            Self::SetCamera { .. } => Self::SetCamera { x: base.camera_x, y: base.camera_y, zoom: base.zoom },
            Self::SetCollapseCells { .. } => Self::SetCollapseCells { cells: base.collapse_cells.clone() },
        }])
    }
}
impl pack::snapshot::ArtifactDsl for BitmapOutputWindowConfig {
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
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid bitmap output window envelope");
        store::semio_format::wrap_text(&envelope, &body)
    }
}

impl pack::snapshot::ArtifactPack for BitmapOutputWindowConfig {
    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        let body = store::pack_rt::encode_document(&Self::__dsl_spec(), &self.__dsl_to_record(), options)?;
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1).map_err(|error| store::PackError::from(error.into_value_error()))?;
        Ok(store::semio_format::wrap_binary(&envelope, &body))
    }
    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, body) = store::semio_format::unwrap_binary(bytes).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch / Pack-Hülle passt nicht: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _) = store::pack_rt::decode_document(&body, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, body) = store::semio_format::unwrap_binary_source(source).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch / Pack-Hülle passt nicht: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _) = store::pack_rt::decode_document_from_source(&body, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> {
        Some(Self::__dsl_spec())
    }
}
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for BitmapOutputWindowConfig {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}

impl store::ConfigRecord for BitmapOutputWindowConfig {}

impl protocol::OpText for BitmapOutputWindowConfigMutation {
    fn print_op(&self) -> String {
        crate::standards::v1::subsets::any::io::text::snapshot::bitmap_json_encode(self)
    }
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        crate::standards::v1::subsets::any::io::text::snapshot::bitmap_json_decode(line).map_err(|error| semio_framework_diagnostic::TextError::from_value_error(error, semio_framework_diagnostic::TextSpan::at(1, 1)))
    }
}

impl protocol::OpBinary for BitmapOutputWindowConfigMutation {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(protocol::OpText::print_op(self).into_bytes())
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        let text = std::str::from_utf8(bytes).map_err(|error| protocol::ProtocolError::Pack(store::PackError::from(semio_framework_value::ValueError::from(error))))?;
        crate::standards::v1::subsets::any::io::text::snapshot::bitmap_json_decode(text).map_err(|error| protocol::ProtocolError::Pack(store::PackError::from(error)))
    }
}

impl semio_plugin::WindowConfigApplyMutation<BitmapOutputWindowConfig> for BitmapOutputWindowConfigMutation {
    fn exchange(self, post: &mut BitmapOutputWindowConfig) -> Result<Self, (semio_framework_value::ValueError, Self)> {
        Ok(match self {
            Self::SetShowPins { mut show_pins } => {
                std::mem::swap(&mut show_pins, &mut post.show_pins);
                Self::SetShowPins { show_pins }
            }
            Self::SetCamera { mut x, mut y, mut zoom } => {
                std::mem::swap(&mut x, &mut post.camera_x);
                std::mem::swap(&mut y, &mut post.camera_y);
                std::mem::swap(&mut zoom, &mut post.zoom);
                Self::SetCamera { x, y, zoom }
            }
            Self::SetCollapseCells { mut cells } => {
                std::mem::swap(&mut cells, &mut post.collapse_cells);
                Self::SetCollapseCells { cells }
            }
        })
    }
}

pub struct BitmapOutputWindowConfigOwner;

impl semio_plugin::WindowConfigOwner for BitmapOutputWindowConfigOwner {
    fn initial_state_demands()->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{Ok(semio_framework_value::RetirementDemand{copy_bytes:2*std::mem::size_of::<Self::State>(),depth:1,..Default::default()})}
    fn initial_state(grant:semio_framework_value::RetainedCloneGrant)->Result<(Self::State,semio_framework_value::RetainedCloneProgress),semio_framework_value::ValueError>{let d=Self::initial_state_demands()?;if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,d){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original window config birth is not funded / Das Anlegen der Fensterkonfiguration ist nicht gedeckt"))}Ok((Self::State::default(),semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}
    fn initial_state_pack_source(state:&Self::State)->Result<(&dyn semio_framework_dsl_record::native_encoding::FieldProjectionSource,semio_framework_dsl_record::BorrowedRecordSpec),semio_framework_value::ValueError>{Ok((state,<Self::State as semio_framework_dsl_record::BorrowedDslRecord>::RECORD))}
    const WINDOW_KIND_ID: &'static str = super::WFC_BITMAP_WINDOW_OUTPUT;
    const SCHEMA: &'static str = "wfcbitmap.outputwindowconfig";
    const MAXIMUM_PUBLICATION_BYTES: usize = 65_536;
    type State = BitmapOutputWindowConfig;
    type Mutation = BitmapOutputWindowConfigMutation;
    type Edit = semio_plugin::WindowConfigApplyEdit<BitmapOutputWindowConfig, BitmapOutputWindowConfigMutation>;
    const MAXIMUM_PREPARATION_DEPTH: usize = 64;
    fn build_retained_edit() -> std::sync::Arc<Self::Edit> {
        std::sync::Arc::new(semio_plugin::WindowConfigApplyEdit::new())
    }
    fn preparation_source_birth() -> semio_framework_value::retained_clone::RetainedCloneBirthDemand { semio_plugin::bounded_window_config_preparation_source_birth::<Self>() }
    fn build_store_owners(grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::State, Self::Mutation>, semio_framework_value::retained_clone::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::State, Self::Mutation>> { semio_plugin::bounded_window_config_store_owners::<Self>(grant) }
    fn build_one_item_preparation_factory() -> std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::State, Self::Mutation>> {
        semio_plugin::bounded_window_config_preparation_factory::<Self>()
    }
    fn store_disposer_birth() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { semio_plugin::bounded_window_config_store_disposer_birth::<Self>() }
    fn build_store_disposer() -> Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::State, Self::Mutation>>> {
        semio_plugin::bounded_window_config_store_disposer::<Self>()
    }
}

/// 🎚️ The configuration a tool-run request captured for its window, or the default.
pub fn from_snapshot(snapshot: Option<&semio_plugin::WindowConfigSnapshot>) -> BitmapOutputWindowConfig {
    snapshot.and_then(|snapshot| snapshot.get::<BitmapOutputWindowConfigOwner>()).cloned().unwrap_or_default()
}

/// 🎚️ This window instance's persisted configuration, or the default when it has none yet.
pub fn current<C>(view: &semio_plugin::ConfigView<'_, C>) -> BitmapOutputWindowConfig {
    view.window::<BitmapOutputWindowConfigOwner>().cloned().unwrap_or_default()
}

/// 🎯️ Addresses one config write at the window instance being dispatched — refuses outright when
/// the active window is not an input window, rather than writing a zoom into some other pane.
pub fn addressed(view: &semio_plugin::ViewModel, mutation: BitmapOutputWindowConfigMutation) -> Result<semio_plugin::WindowConfigMutation, semio_plugin::Fault> {
    let id = view.window_id.as_deref().ok_or_else(|| semio_plugin::Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc.bitmap.output.window-required"), "wfc.bitmap.output.window-required"))?;
    let kind = view.window_instances.iter().find(|window| window.id == id).map(|window| window.window_kind_id.as_str()).ok_or_else(|| semio_plugin::Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc.bitmap.window.stale"), "wfc.bitmap.window.stale"))?;
    if kind != super::WFC_BITMAP_WINDOW_OUTPUT {
        return Err(semio_plugin::Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("wfc.bitmap.output.window-kind-required"), "wfc.bitmap.output.window-kind-required"));
    }
    Ok(semio_plugin::WindowConfigMutation::of::<BitmapOutputWindowConfigOwner>(id, mutation))
}
