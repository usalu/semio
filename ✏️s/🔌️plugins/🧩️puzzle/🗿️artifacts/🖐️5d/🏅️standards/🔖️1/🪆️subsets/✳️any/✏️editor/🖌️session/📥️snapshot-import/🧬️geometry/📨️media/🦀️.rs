//! 📨️ Original structured geometry media transfers its encoded bytes into retained decoding.

use semio_framework_job::{OriginalSourceBinding, OriginalTurnFailure, StepContext, receive_original_retained_work};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_plugin::{ArtifactReservedToolInput, Media, MediaClass, MediaForm, MediaPayload, MediaType};

/// 🏷️ Exact wire schema reserved for the geometry catalog profile.
pub const GEOMETRY_MEDIA_SCHEMA: &str = super::codec::SCHEMA;
/// 🗂️ The opaque ZIP byte shape of a live catalog bundle.
pub const GEOMETRY_BUNDLE_SCHEMA: &str = super::bundle::BLOCK5D_SCHEMA;
const GEOMETRY_PORT: &str = "kit:in";
/// 🖐️ The 5D geometry catalog input.
pub const GEOMETRY_5D_PORT: &str = "catalog5d:in";
/// 🎒️ The intrinsic 5D catalog bundle input.
pub const GEOMETRY_BUNDLE_PORT: &str = "catalog-bundle:in";

fn invalid(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, message) }

fn kit_geometry_payload<'a>(input: &'a ArtifactReservedToolInput, typed_port: &str) -> Result<&'a MediaPayload, ValueError> {
    let ArtifactReservedToolInput::Media { port, media: Media { media_type, payload } } = input else {
        return Err(invalid("geometry admission requires kit media"));
    };
    if (port != GEOMETRY_PORT && port != typed_port) || media_type != &(MediaType { class: MediaClass::Kit, form: MediaForm::Type }) {
        return Err(invalid("geometry admission requires a catalog input and the Kit Type form"));
    }
    Ok(payload)
}

pub(crate) fn geometry_bundle_bytes(input: &ArtifactReservedToolInput) -> Result<&[u8], ValueError> {
    let MediaPayload::Intrinsic { schema, value: semio_framework_value::DslValue::Bytes(bytes) } = kit_geometry_payload(input, GEOMETRY_BUNDLE_PORT)? else {
        return Err(invalid("geometry bundle requires its original intrinsic bytes"));
    };
    if schema != GEOMETRY_BUNDLE_SCHEMA { return Err(invalid("geometry bundle requires its exact media schema")); }
    if bytes.is_empty() || bytes.len() > super::bundle::MAX_BYTES { return Err(invalid("geometry bundle byte extent is outside its profile")); }
    Ok(bytes)
}

pub(crate) fn geometry_media_text(input: &ArtifactReservedToolInput) -> Result<&String, ValueError> {
    let (schema, json) = match kit_geometry_payload(input, GEOMETRY_5D_PORT)? {
        MediaPayload::Structured { schema, json } | MediaPayload::Intrinsic { schema, value: semio_framework_value::DslValue::String(json) } => (schema, json),
        _ => return Err(invalid("geometry admission requires its original UTF-8 JSON text")),
    };
    if schema != GEOMETRY_MEDIA_SCHEMA { return Err(invalid("geometry admission requires its exact media schema")); }
    if json.is_empty() || json.len() > super::codec::MAX_BYTES { return Err(invalid("geometry media byte extent is outside its profile")); }
    Ok(json)
}

/// 📥️ Moves the original allocation to the decoder input under the same Source and paid Work.
pub fn place_geometry_media_bytes(
    cx: &mut StepContext<'_>,
    source: OriginalSourceBinding,
    input: &mut ArtifactReservedToolInput,
    bytes: &mut Option<Vec<u8>>,
) -> Result<bool, OriginalTurnFailure> {
    if !source.matches(cx) || bytes.is_some() {
        return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "geometry media source or decoder slot changed").into());
    }
    geometry_media_text(input)?;
    let demand = RetirementDemand { copy_bytes: size_of::<String>() + size_of::<Option<Vec<u8>>>(), depth: 1, ..Default::default() };
    let grant = cx.retained_grant();
    if cx.should_yield() || !retained_clone_grant_admits(grant, demand) { return Ok(false); }
    let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| {
        if effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let json = match input {
            ArtifactReservedToolInput::Media { media: Media { payload: MediaPayload::Structured { json, .. }
                | MediaPayload::Intrinsic { value: semio_framework_value::DslValue::String(json), .. }, .. }, .. } => json,
            _ => return Err(invalid("geometry media owner changed before transfer")),
        };
        if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "geometry media transfer exceeded its Work")); }
        *bytes = Some(std::mem::take(json).into_bytes());
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    })? else { return Ok(false); };
    receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
    Ok(bytes.is_some())
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
