//! 🫧️ App-local gesture state of `s.nest.nest3d`: the copies held with the keyboard and the measuring tape. Never part of the document, never shared.

//#region 🔖️Transient
/// 🫧️ `Nest3dEditor::Transient`. `measure` holds no or two points as `[x, y, z]` triples of scene millimetres.
#[derive(semio_framework_dsl_record_derive::DslRecord, Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_os_kernel::DslArtifact, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
#[artifact(extension = "nest3dtransient")]
#[artifact(id = "nest.nest3d.transient")]
#[dsl(layout = "lines")]
pub struct Nest3dTransient {
    pub held: Vec<String>,
    pub measure: Vec<f64>,
    pub waiting_page: u32,
}
//#endregion 🔖️Transient

impl pack::snapshot::ArtifactDsl for Nest3dTransient {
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

impl pack::snapshot::ArtifactPack for Nest3dTransient {
    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        let inner = store::pack_rt::encode_document(&Self::__dsl_spec(), &self.__dsl_to_record(), options)?;
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1).map_err(|error| store::PackError::from(error.into_value_error()))?;
        Ok(store::semio_format::wrap_binary(&envelope, &inner))
    }
    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        if bytes.is_empty() {
            return Ok(Self::default());
        }
        let (envelope, inner) = store::semio_format::unwrap_binary(bytes).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {0}.pack v1, got {1} / Pack-Umschlag passt nicht: erwartet {0}.pack v1, erhalten {1}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _report) = store::pack_rt::decode_document(&inner, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        if source.byte_len() == 0 {
            return Ok(Self::default());
        }
        let (envelope, inner) = store::semio_format::unwrap_binary_source(source).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {0}.pack v1, got {1} / Pack-Umschlag passt nicht: erwartet {0}.pack v1, erhalten {1}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _report) = store::pack_rt::decode_document_from_source(&inner, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> {
        Some(Self::__dsl_spec())
    }
}

impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for Nest3dTransient {
    fn reference_snapshot_codec() -> Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>> {
        Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())
    }
}

/// 🔺️ Field-sparse diff of [`Nest3dTransient`]: each field is an optional absolute value.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct Nest3dTransientDiff {
    pub held: Option<Vec<String>>,
    pub measure: Option<Vec<f64>>,
    pub waiting_page: Option<u32>,
}

impl protocol::DiffAlgebra<Nest3dTransient> for Nest3dTransientDiff {
    fn is_empty(&self) -> bool {
        self.held.is_none() && self.measure.is_none() && self.waiting_page.is_none()
    }
}

impl protocol::ColdDiffAlgebra<Nest3dTransient> for Nest3dTransientDiff {
    fn inverse(&self, base: &Nest3dTransient) -> Self {
        Self { held: self.held.as_ref().map(|_| base.held.clone()), measure: self.measure.as_ref().map(|_| base.measure.clone()), waiting_page: self.waiting_page.map(|_| base.waiting_page) }
    }
}

impl protocol::MutationDiff<Nest3dTransient> for Nest3dTransientDiff {}

impl protocol::ColdMutationDiff<Nest3dTransient> for Nest3dTransientDiff {
    fn absorb(&mut self, later: Self) {
        if later.held.is_some() {
            self.held = later.held;
        }
        if later.waiting_page.is_some() {
            self.waiting_page = later.waiting_page;
        }
        if later.measure.is_some() {
            self.measure = later.measure;
        }
    }

    fn apply(&self, unpublished: &mut Nest3dTransient, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let mut next = unpublished.clone();
        if let Some(value) = &self.held {
            next.held.clone_from(value);
        }
        if let Some(value) = &self.measure {
            next.measure.clone_from(value);
        }
        if let Some(value) = self.waiting_page {
            next.waiting_page = value;
        }
        *unpublished = next;
        Ok(())
    }
}

#[path = "🧬️schema/🧬️mutations/🦀️.rs"]
pub mod mutations;
pub use mutations::*;

#[path = "🚪️io/🦀️.rs"]
pub mod io;

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
