//! 👥️ Drawing presence — shareable live ephemeral state + mutations.

use protocol::Mutation;
use semio_os_kernel::os_pack as pack;
use pack::snapshot::ArtifactPack;

//#region 🔖️Presence
/// 👥️ Shareable live subset of drawing camera and rename input state — layer
/// selection/hover moved to the framework's typed `PresencePeer.interaction` broadcast (ticket
/// 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM); this facet keeps only genuinely
/// drawing-specific presence.
#[derive(semio_framework_value::RetireOwned, semio_framework_dsl_record_derive::DslRecord, Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_os_kernel::DslArtifact, semio_framework_value_derive::NativeReceive)]
#[value(rename_all = "camelCase", default)]
#[artifact(extension = "drawing.presence")]
#[dsl(layout = "lines")]
pub struct DrawingPresence {
    pub engagement_input: String,
    #[dsl(block)]
    pub camera: store::Viewport2d,
    /// 👻️ The gesture in flight as one polyline `[x, y, …]` in drawing coordinates, empty when there is none.
    pub outline: Vec<f64>,
    /// ✂️ The point index where each further contour of the outline starts.
    pub breaks: Vec<f64>,
    /// 🔀️ The matrix the gesture in flight applies to the selection, empty when it moves nothing.
    pub transform: Vec<f64>,
}

impl Default for DrawingPresence {
    fn default() -> Self {
        Self { engagement_input: String::new(), camera: store::Viewport2d { x: 512.0, y: 512.0, zoom: 0.75 }, outline: Vec::new(), breaks: Vec::new(), transform: Vec::new() }
    }
}


/// 🔺️ Sparse delta of the shareable presence: only the fields a mutation actually changes.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[value(rename_all = "camelCase", default)]
pub struct DrawingPresenceDiff {
    #[value(skip_serializing_if = "Option::is_none")]
    pub engagement_input: Option<String>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub camera: Option<store::Viewport2d>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub outline: Option<Vec<f64>>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub breaks: Option<Vec<f64>>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub transform: Option<Vec<f64>>,
}

impl protocol::MutationDiff<DrawingPresence> for DrawingPresenceDiff {}

impl protocol::ColdMutationDiff<DrawingPresence> for DrawingPresenceDiff {
    fn absorb(&mut self, other: Self) {
        if other.engagement_input.is_some() {
            self.engagement_input = other.engagement_input;
        }
        if other.camera.is_some() {
            self.camera = other.camera;
        }
        if other.outline.is_some() {
            self.outline = other.outline;
        }
        if other.breaks.is_some() {
            self.breaks = other.breaks;
        }
        if other.transform.is_some() {
            self.transform = other.transform;
        }
    }

    fn apply(&self, unpublished: &mut DrawingPresence, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let base = &*unpublished;
        *unpublished = DrawingPresence { engagement_input: self.engagement_input.clone().unwrap_or_else(|| base.engagement_input.clone()), camera: self.camera.clone().unwrap_or_else(|| base.camera.clone()), outline: self.outline.clone().unwrap_or_else(|| base.outline.clone()), breaks: self.breaks.clone().unwrap_or_else(|| base.breaks.clone()), transform: self.transform.clone().unwrap_or_else(|| base.transform.clone()) };
        Ok(())
    }
}

impl protocol::DiffAlgebra<DrawingPresence> for DrawingPresenceDiff {
    fn is_empty(&self) -> bool {
        self.engagement_input.is_none() && self.camera.is_none() && self.outline.is_none() && self.breaks.is_none() && self.transform.is_none()
    }
}

impl protocol::ColdDiffAlgebra<DrawingPresence> for DrawingPresenceDiff {
    fn inverse(&self, base: &DrawingPresence) -> Self {
        Self { engagement_input: self.engagement_input.as_ref().map(|_| base.engagement_input.clone()), camera: self.camera.as_ref().map(|_| base.camera.clone()), outline: self.outline.as_ref().map(|_| base.outline.clone()), breaks: self.breaks.as_ref().map(|_| base.breaks.clone()), transform: self.transform.as_ref().map(|_| base.transform.clone()) }
    }
}

impl store::ArtifactPresenceSnapshot for DrawingPresence {
    fn decode_presence_native(bytes: &[u8], owner: &mut store::io::control::NativeSnapshotDecodeOwner<'_, '_>) -> semio_framework_value::RetainedWorkOutcome<Self, store::io::control::NativeSnapshotFailure> {
        store::decode_presence_json(bytes, owner)
    }
}

impl pack::snapshot::ArtifactDsl for DrawingPresence {
    const EXTENSION: &'static str = Self::__DSL_EXTENSION;
    fn envelope_id() -> &'static str {
        Self::__DSL_ENVELOPE_ID
    }
    fn parse_dsl(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let body = match store::semio_format::split_text_preamble(text) {
            Ok((_, rest)) => rest,
            Err(_) => text,
        };
        if body.trim().is_empty() {
            return Ok(Self::default());
        }
        let record = semio_framework_dsl_record::parse(body, &Self::__dsl_spec(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Document })?;
        Self::__dsl_from_record(&record)
    }
    fn print_dsl(&self) -> String {
        let body = semio_framework_dsl_record::print(&self.__dsl_to_record(), &Self::__dsl_spec(), semio_framework_dsl_record::JoinMode::Document);
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid envelope_id");
        store::semio_format::wrap_text(&envelope, &body)
    }
}

impl ArtifactPack for DrawingPresence {
    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        let inner = store::pack_rt::encode_document(&Self::__dsl_spec(), &self.__dsl_to_record(), options)?;
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1).map_err(|e| store::PackError::from(e.into_value_error()))?;
        Ok(store::semio_format::wrap_binary(&envelope, &inner))
    }
    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        if bytes.is_empty() {
            return Ok(Self::default());
        }
        let (envelope, inner) = store::semio_format::unwrap_binary(bytes).map_err(|e| store::PackError::from(e.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _report) = store::pack_rt::decode_document(&inner, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        if source.byte_len() == 0 {
            return Ok(Self::default());
        }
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
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for DrawingPresence {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}
//#endregion 🔖️Presence

//#region 🔖️PresenceMutation
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub enum DrawingPresenceMutation {
    #[dsl(key = "set")]
    Set {
        engagement_input: String,
        #[dsl(block)]
        camera: store::Viewport2d,
    },
    #[dsl(key = "gesture")]
    Gesture {
        outline: Vec<f64>,
        breaks: Vec<f64>,
        transform: Vec<f64>,
    },
}

impl Mutation<DrawingPresence> for DrawingPresenceMutation {
    type Diff = DrawingPresenceDiff;

    /// 🧷️ Hand-written: `dsl::DslOps` supplies `DslVariants` only, not this trait's leaf metadata.
    /// ⚠️ PROVISIONAL: the `owner` leaf directory does not exist on disk — a placeholder that
    /// satisfies `protocol::Mutation`, not a real registration.
    const DESCRIPTORS: &'static [protocol::MutationLeafDescriptor] = &[protocol::MutationLeafDescriptor {
        schema_version: 1,
        owner: "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/👥️presence",
        semantic_kind: "set-presence",
        display_name: "Set Presence",
        emoji: "👥️",
        aggregate_variant: "Set",
        payload_schema: "🧬️schema/🔣️.json",
        text_opcode: None,
        binary_tag: None,
        invertibility: protocol::MutationInvertibility::ExplicitMutation,
        diff_participation: protocol::MutationDiffParticipation::Detect,
        outcome_classes: &[protocol::MutationOutcomeClass::Applied],
        composition: protocol::MutationComposition::Atomic,
        required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
    }, protocol::MutationLeafDescriptor {
        schema_version: 1,
        owner: "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/👥️presence",
        semantic_kind: "share-gesture",
        display_name: "Share Gesture",
        emoji: "👻️",
        aggregate_variant: "Gesture",
        payload_schema: "🧬️schema/🔣️.json",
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
            Self::Set { .. } => &Self::DESCRIPTORS[0],
            Self::Gesture { .. } => &Self::DESCRIPTORS[1],
        }
    }
}

impl protocol::ColdMutation<DrawingPresence> for DrawingPresenceMutation {
    type ReferenceDiff = DrawingPresenceDiff;
    fn diff(&self, base: &DrawingPresence) -> protocol::MutationOutcome<DrawingPresenceDiff> {
        match self {
            Self::Set { engagement_input, camera } => protocol::MutationOutcome::new(DrawingPresenceDiff { engagement_input: (&base.engagement_input != engagement_input).then(|| engagement_input.clone()), camera: (&base.camera != camera).then(|| camera.clone()), ..Default::default() }),
            Self::Gesture { outline, breaks, transform } => protocol::MutationOutcome::new(DrawingPresenceDiff { outline: (&base.outline != outline).then(|| outline.clone()), breaks: (&base.breaks != breaks).then(|| breaks.clone()), transform: (&base.transform != transform).then(|| transform.clone()), ..Default::default() }),
        }
    }
    fn inverse(&self, base: &DrawingPresence) -> Result<Vec<Self>, semio_framework_value::ValueError> {
        Ok(vec![match self {
            Self::Set { .. } => Self::Set { engagement_input: base.engagement_input.clone(), camera: base.camera.clone() },
            Self::Gesture { .. } => Self::Gesture { outline: base.outline.clone(), breaks: base.breaks.clone(), transform: base.transform.clone() },
        }])
    }
}

impl protocol::OpText for DrawingPresenceMutation {
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        for (keyword, spec_fn) in &variants {
            let probe = format!("{keyword} ");
            if line == keyword.as_str() || line.starts_with(&probe) {
                let body = if line.len() > keyword.len() { line[keyword.len()..].trim_start() } else { "" };
                let record = semio_framework_dsl_record::parse(body, &(spec_fn.ordinary)(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Inline })?;
                return <Self as semio_framework_dsl_record::DslVariants>::from_named_record(keyword, &record);
            }
        }
        Err(semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue,(format!("unknown operation line '{line}'")).to_string(),semio_framework_diagnostic::TextSpan::at(1,1)))
    }
    fn print_op(&self) -> String {
        let (keyword, record) = <Self as semio_framework_dsl_record::DslVariants>::to_named_record(self);
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        let spec_fn = variants.iter().find(|(k, _)| k == &keyword).map(|(_, s)| *s).expect("variant spec must exist for its own keyword");
        let body = semio_framework_dsl_record::print(&record, &(spec_fn.ordinary)(), semio_framework_dsl_record::JoinMode::Inline);
        if body.is_empty() {
            keyword
        } else {
            format!("{keyword} {body}")
        }
    }
}

impl protocol::OpBinary for DrawingPresenceMutation {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        dsl::variants_binary::encode_op(self)
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        dsl::variants_binary::decode_op(bytes)
    }
}
dsl::original_ordinal_operation_receiving!(DrawingPresenceMutation);
//#endregion 🔖️PresenceMutation


//#region 🪢️TaxonomyMounts
#[path = "🧬️schema/🦀️.rs"]
pub mod schema;
//#endregion 🪢️TaxonomyMounts
