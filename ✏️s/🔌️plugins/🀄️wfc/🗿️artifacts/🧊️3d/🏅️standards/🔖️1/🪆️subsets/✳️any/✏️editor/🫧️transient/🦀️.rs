//! 🫧️ WFC 3D editor — app-local transient state, shared across every window of one app instance and
//! never part of the document. It carries the LAST SOLVE the preview window paints: the solve is an
//! inference, so its result must never reach the mutation/undo machinery. Fill writes this lane when
//! a run completes; abort leaves it untouched.

//#region 🔖️Transient
/// 🏁 One solved slot — the transient's own row type, deliberately not the document's.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
pub struct Wfc3dAssignment {
    pub slot_id: String,
    pub tile_id: String,
}

/// 🫧️ `Wfc3dEditor::Transient` — the inferred assignment in the document's own slot order, plus the
/// contradiction verdict the preview banner reads.
#[derive(semio_framework_dsl_record_derive::DslRecord, Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_os_kernel::DslArtifact, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::SnapshotProjection)]
#[value(rename_all = "camelCase", default, by_value_projection)]
#[artifact(extension = "wfc3dtransient")]
#[artifact(id = "wfc.wfc3d.transient")]
#[dsl(layout = "lines")]
pub struct Wfc3dTransient {
    #[dsl(table)]
    pub assignments: Vec<Wfc3dAssignment>,
    pub contradiction: bool,
    pub source_revision: Vec<u8>,
}

impl pack::snapshot::ArtifactDsl for Wfc3dTransient {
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
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid wfc3d transient envelope");
        store::semio_format::wrap_text(&envelope, &body)
    }
}

impl pack::snapshot::ArtifactPack for Wfc3dTransient {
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
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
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
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _report) = store::pack_rt::decode_document_from_source(&inner, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> {
        Some(Self::__dsl_spec())
    }
}
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for Wfc3dTransient {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}

/// 🗺️ Every slot's assigned tile, indexed once so a render looks each slot up in constant time instead of rescanning the
/// assignment rows per slot.
pub fn assignment_index(transient: &Wfc3dTransient) -> std::collections::HashMap<&str, &str> {
    transient.assignments.iter().map(|row| (row.slot_id.as_str(), row.tile_id.as_str())).collect()
}

/// 🔎️ The tile the last solve put in `slot_id`, if any — the preview window's only lookup.
pub fn assigned_tile<'a>(transient: &'a Wfc3dTransient, slot_id: &str) -> Option<&'a str> {
    transient.assignments.iter().find(|row| row.slot_id == slot_id).map(|row| row.tile_id.as_str())
}


//#endregion 🔖️Transient

#[path = "🧬️schema/🧬️mutations/🦀️.rs"]
pub mod mutations;
pub use mutations::*;



#[path = "🚪️io/🦀️.rs"]
pub mod io;

/// 🪪️ Only a complete source identity equal to the current render authority exposes an inferred cache.
pub fn source_matches(source: &[u8], revision: Option<&[u8;32]>) -> bool { revision.is_some_and(|revision| source.len() == 32 && source == revision) }

#[cfg(any(test, feature = "testkit"))]
#[path = "🧪️testing/🦀️.rs"]
pub mod testing;
