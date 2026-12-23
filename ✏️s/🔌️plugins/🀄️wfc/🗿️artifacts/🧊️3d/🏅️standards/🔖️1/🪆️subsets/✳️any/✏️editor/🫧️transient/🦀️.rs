//! 🫧️ WFC 3D editor — app-local transient state, shared across every window of one app instance and
//! never part of the document. It carries the LAST SOLVE the preview window paints: the solve is an
//! inference, so its result must never reach the mutation/undo machinery. Fill writes this lane when
//! a run completes; abort leaves it untouched.

//#region 🔖️Transient
/// 🫧️ `Wfc3dEditor::Transient` — the inferred assignment packed in the slot order of the revision it was solved on, one tile
/// index per slot, plus the contradiction verdict the preview banner reads.
#[derive(semio_framework_dsl_record_derive::DslRecord, Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_os_kernel::DslArtifact, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::SnapshotProjection)]
#[value(rename_all = "camelCase", default, by_value_projection)]
#[artifact(extension = "wfc3dtransient")]
#[artifact(id = "wfc.wfc3d.transient")]
#[dsl(layout = "lines")]
pub struct Wfc3dTransient {
    pub cells: String,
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

/// 🗜️ The packed cells of one assignment over `slots` and `tiles` in document order; empty when no slot has a tile.
pub fn packed_cells<'a, 'b>(slots: impl Iterator<Item = &'b str>, tiles: impl Iterator<Item = &'b str>, assigned: impl Fn(&str) -> Option<&'a str>) -> String {
    let index: std::collections::HashMap<&str, u16> = tiles.zip(0..semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::snapshot::WFC_3D_NO_TILE).collect();
    let words: Vec<u16> = slots.map(|slot| assigned(slot).and_then(|tile| index.get(tile).copied()).unwrap_or(semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::snapshot::WFC_3D_NO_TILE)).collect();
    if words.iter().all(|word| *word == semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::snapshot::WFC_3D_NO_TILE) {
        return String::new();
    }
    semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::snapshot::pack_slot_words(&words)
}

fn words(transient: &Wfc3dTransient) -> Vec<u16> {
    semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::snapshot::unpack_slot_words(&transient.cells, transient.cells.trim_end_matches('=').len() * 3 / 8).unwrap_or_default()
}

/// 🔢️ How many slots the last solve assigned.
pub fn solved_count(transient: &Wfc3dTransient) -> usize {
    words(transient).into_iter().filter(|word| *word != semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::snapshot::WFC_3D_NO_TILE).count()
}

/// 🗺️ Every assigned slot's tile over the document of the solved revision, decoded once so a render looks each slot up in
/// constant time; empty when the cells do not fit the document.
pub fn assignment_index<'a>(transient: &Wfc3dTransient, document: &'a semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::snapshot::Wfc3dSnapshot) -> std::collections::HashMap<&'a str, &'a str> {
    let words = words(transient);
    if words.len() != document.slots.len() {
        return Default::default();
    }
    document.slots.iter().zip(words).filter_map(|(slot, word)| Some((slot.id.as_str(), document.tiles.get(usize::from(word))?.id.as_str()))).collect()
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
