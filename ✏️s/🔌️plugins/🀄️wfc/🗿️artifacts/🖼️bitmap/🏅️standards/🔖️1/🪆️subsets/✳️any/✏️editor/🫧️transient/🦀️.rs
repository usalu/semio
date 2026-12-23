//! 🫧️ Bitmap app-local computed solve state shared by every window of one editor instance. The
//! INFERRED output bitmap lives here and only here: it is never a snapshot field, never an edit,
//! never undoable — exactly the law the schema tree states. A `Solve` command recomputes it; the source revision identifies the exact document that produced it.

/// ✉️ The envelope id must be DOTTED (`plugin.artifact`). `DslArtifact` falls back to the extension
/// when no `id` is given, and `SemioEnvelope::from_envelope_id` refuses an id without a `.` — so a
/// bare `wfcbitmaptransient` made `print_dsl`'s own `expect` PANIC the guest the first time the solve
/// was published on the transient lane, trapping every later dispatch in the shell
/// (found live on the bitmap playground, 2026-09-18).
#[derive(semio_framework_dsl_record_derive::DslRecord, Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_os_kernel::DslArtifact, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::SnapshotProjection)]
#[value(rename_all = "camelCase", default, by_value_projection)]
#[artifact(id = "wfc.bitmaptransient")]
#[artifact(extension = "wfcbitmaptransient")]
#[dsl(layout = "lines")]
pub struct BitmapTransient {
    /// 🖼️ Base64 palette indices of the last solved output, row-major. `None` until a solve ran.
    pub output_pixels: Option<String>,
    /// 🎭️ Base64 mask of the pixels `output_pixels` decides, one byte per pixel; `None` decides them all.
    pub output_decided: Option<String>,
    /// 🩺 Whether the last solve ended in a contradiction rather than a complete assignment.
    pub contradiction: bool,
    /// 📐️ The output extent the cached pixels were solved for, so a render never reshapes a stale
    /// buffer into the document's current extent and shows a plausible lie.
    pub output_width: u32,
    pub output_height: u32,
    /// 🧾️ Canonical document revision captured by the fill run, encoded as base64.
    pub source_revision: String,
}

impl pack::snapshot::ArtifactDsl for BitmapTransient {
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
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid bitmap transient envelope");
        store::semio_format::wrap_text(&envelope, &body)
    }
}

impl pack::snapshot::ArtifactPack for BitmapTransient {
    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        let inner = store::pack_rt::encode_document(&Self::__dsl_spec(), &self.__dsl_to_record(), options)?;
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1).map_err(|error| store::PackError::from(error.into_value_error()))?;
        Ok(store::semio_format::wrap_binary(&envelope, &inner))
    }
    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, inner) = store::semio_format::unwrap_binary(bytes).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch / Pack-Hülle passt nicht: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _) = store::pack_rt::decode_document(&inner, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, inner) = store::semio_format::unwrap_binary_source(source).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch / Pack-Hülle passt nicht: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _) = store::pack_rt::decode_document_from_source(&inner, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> {
        Some(Self::__dsl_spec())
    }
}
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for BitmapTransient {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}

/// 🔺️ Field-sparse diff of [`BitmapTransient`]: each field is an optional absolute value.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct BitmapTransientDiff {
    pub output_pixels: Option<Option<String>>,
    pub output_decided: Option<Option<String>>,
    pub contradiction: Option<bool>,
    pub output_width: Option<u32>,
    pub output_height: Option<u32>,
    pub source_revision: Option<String>,
}

protocol::retained_row_patch!(pub retained_fields for BitmapTransientDiff => BitmapTransient { output_pixels: Option<String>, output_decided: Option<String>, contradiction: bool, output_width: u32, output_height: u32, source_revision: String });
protocol::retained_empty_option_patch!(BitmapTransientDiff { output_pixels, output_decided, contradiction, output_width, output_height, source_revision });
protocol::retained_patch_diff!(BitmapTransientDiff => BitmapTransient);

impl protocol::DiffAlgebra<BitmapTransient> for BitmapTransientDiff {
    fn is_empty(&self) -> bool {
        self.output_pixels.is_none() && self.output_decided.is_none() && self.contradiction.is_none() && self.output_width.is_none() && self.output_height.is_none() && self.source_revision.is_none()
    }
}

impl protocol::ColdDiffAlgebra<BitmapTransient> for BitmapTransientDiff {
    fn inverse(&self, base: &BitmapTransient) -> Self {
        Self {
            output_pixels: self.output_pixels.as_ref().map(|_| base.output_pixels.clone()),
            output_decided: self.output_decided.as_ref().map(|_| base.output_decided.clone()),
            contradiction: self.contradiction.as_ref().map(|_| base.contradiction.clone()),
            output_width: self.output_width.as_ref().map(|_| base.output_width.clone()),
            output_height: self.output_height.as_ref().map(|_| base.output_height.clone()),
            source_revision: self.source_revision.as_ref().map(|_| base.source_revision.clone()),
        }
    }
}

impl protocol::MutationDiff<BitmapTransient> for BitmapTransientDiff {}

impl protocol::ColdMutationDiff<BitmapTransient> for BitmapTransientDiff {
    fn absorb(&mut self, later: Self) {
        if later.output_decided.is_some() {
            self.output_decided = later.output_decided;
        }
        if later.output_pixels.is_some() {
            self.output_pixels = later.output_pixels;
        }
        if later.contradiction.is_some() {
            self.contradiction = later.contradiction;
        }
        if later.output_width.is_some() {
            self.output_width = later.output_width;
        }
        if later.source_revision.is_some() { self.source_revision = later.source_revision; }
        if later.output_height.is_some() {
            self.output_height = later.output_height;
        }
    }

    fn apply(&self, unpublished: &mut BitmapTransient, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let base = &*unpublished;
        let mut next = base.clone();
        if let Some(value) = &self.output_decided {
            next.output_decided.clone_from(value);
        }
        if let Some(value) = &self.output_pixels {
            next.output_pixels.clone_from(value);
        }
        if let Some(value) = &self.contradiction {
            next.contradiction.clone_from(value);
        }
        if let Some(value) = &self.output_width {
            next.output_width.clone_from(value);
        }
        if let Some(value) = &self.output_height {
            next.output_height.clone_from(value);
        }
        if let Some(value) = &self.source_revision { next.source_revision.clone_from(value); }
        *unpublished = next;
        Ok(())
    }
}
#[path = "🧬️schema/🧬️mutations/🦀️.rs"]
mod mutations;
pub use mutations::*;
