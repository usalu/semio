//! 🫧️ Generation3dViewTransient — the read-only surface's ephemeral LOCAL-ONLY state.
//!
//! One item: the evaluated flow output the preview window paints from. It is local (never shared —
//! that is `👥️presence`), ephemeral (never persisted — that is `🎚️config`) and derived (a pure
//! function of the document), which is exactly the lane definition. Populating it is what stops the
//! preview window from re-evaluating the whole fixture on every single repaint.
//!
//! 🕹️ Hover and selection are deliberately NOT here. They are the framework's own interaction
//! mechanism (ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM): hover lives in the
//! ephemeral `InteractionHoverState` and selection in the persisted `protocol::InteractionState`,
//! both read through `InteractionView` in `render_with_request_context`. A surface that copied them
//! into its own transient would own two sources of truth for one fact.
#![allow(clippy::result_large_err)]
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️Transient
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_os_kernel::DslArtifact, semio_framework_value::RetainedClone, semio_framework_value::SnapshotProjection)]
#[value(rename_all = "camelCase", default, by_value_projection)]
#[artifact(extension = "generation3dview.transient")]
#[dsl(layout = "lines")]
pub struct Generation3dViewTransient {
    /// 🧮️ `FlowEvalSession::eval_json()` for the current document — `None` until the first command
    /// evaluated it, in which case the preview window evaluates once inline instead.
    pub preview_eval_text: Option<String>,
}

impl pack::snapshot::ArtifactDsl for Generation3dViewTransient {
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
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid Generation3d viewer transient envelope");
        store::semio_format::wrap_text(&envelope, &body)
    }
}

impl pack::snapshot::ArtifactPack for Generation3dViewTransient {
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
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for Generation3dViewTransient {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}


// 🧹️ The explicit retirement ladder both this surface's APP-level transient lane and its preview
// WINDOW-level one publish through (`🪟️windows/👁️preview/🫧️transient`): a published evaluation is
// the largest ephemeral value this viewer owns, so the store retires its bytes under a grant
// rather than dropping them (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
semio_framework_value::artifact_retire_struct!(Generation3dViewTransient { preview_eval_text });
//#endregion 🔖️Transient

#[path = "🧬️schema/🧬️mutations/🦀️.rs"]
mod mutations;
pub use mutations::*;

#[path = "🚪️io/🦀️.rs"]
pub mod io;

/// 🩹 Owned-field diff of [`Generation3dViewTransient`]: exactly the fields a leaf sets; the inner `None` clears the nullable evaluation text. Transient state is ephemeral local-only, so the patch never crosses a wire where nested options collapse.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct Generation3dViewTransientPatch {
    pub preview_eval_text: Option<Option<String>>,
}

protocol::retained_row_patch!(pub retained_fields for Generation3dViewTransientPatch => Generation3dViewTransient { preview_eval_text: Option<String> });
protocol::retained_empty_option_patch!(Generation3dViewTransientPatch { preview_eval_text });
protocol::retained_patch_diff!(Generation3dViewTransientPatch => Generation3dViewTransient);

impl protocol::MutationDiff<Generation3dViewTransient> for Generation3dViewTransientPatch {}

impl protocol::ColdMutationDiff<Generation3dViewTransient> for Generation3dViewTransientPatch {
    fn absorb(&mut self, other: Self) {
        self.preview_eval_text = other.preview_eval_text.or_else(|| self.preview_eval_text.take());
    }

    fn apply(&self, unpublished: &mut Generation3dViewTransient, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let base = &*unpublished;
        *unpublished = Generation3dViewTransient { preview_eval_text: self.preview_eval_text.clone().unwrap_or_else(|| base.preview_eval_text.clone()), ..base.clone() };
        Ok(())
    }
}

impl protocol::DiffAlgebra<Generation3dViewTransient> for Generation3dViewTransientPatch {
    fn is_empty(&self) -> bool {
        self.preview_eval_text.is_none()
    }
}

impl protocol::ColdDiffAlgebra<Generation3dViewTransient> for Generation3dViewTransientPatch {
    fn inverse(&self, base: &Generation3dViewTransient) -> Self {
        Self { preview_eval_text: self.preview_eval_text.as_ref().map(|_| base.preview_eval_text.clone()) }
    }
}
