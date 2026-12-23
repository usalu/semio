//! 🧩️ Transfers already-funded PNG and metadata owners into one clipboard fragment.
use semio_framework::{kernel::{ClipboardFragment, CLIPBOARD_FRAGMENT_MAX_WIRE_BYTES, CLIPBOARD_METADATA_MAX_WIRE_BYTES}, MediaClass, MediaForm, MediaType};
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, ValueError, ValueRefusalKind};

/// 🪪️ Schema shared by Raster clipboard producers and consumers.
pub const RASTER_CLIPBOARD_SCHEMA: &str = "s.raster.clipboard.v1";

/// 📦️ Moves original string and PNG backings only after quoting the fragment headers.
pub fn assemble(
    schema: &mut Option<String>,
    text: &mut Option<String>,
    source_app: &mut Option<String>,
    label: &mut Option<String>,
    png: &mut Option<Vec<u8>>,
    output: &mut Option<ClipboardFragment>,
    cx: &mut StepContext<'_>,
) -> Result<bool, OriginalTurnFailure> {
    if output.is_some() { return Err(ValueError::invariant("clipboard fragment destination is occupied").into()); }
    let strings = [schema.as_ref(), text.as_ref(), source_app.as_ref(), label.as_ref()];
    if strings.iter().any(|value| value.is_none()) || png.is_none() {
        return Err(ValueError::invariant("clipboard fragment source is incomplete").into());
    }
    let metadata_bytes = strings.into_iter().try_fold(0usize, |total, value| total.checked_add(value.expect("checked metadata").len()))
        .and_then(|bytes| bytes.checked_mul(6))
        .and_then(|bytes| bytes.checked_add(2048))
        .ok_or_else(|| ValueError::invariant("clipboard metadata extent overflow"))?;
    if metadata_bytes > CLIPBOARD_METADATA_MAX_WIRE_BYTES
        || !super::wire::fragment_fits(png.as_ref().expect("checked PNG").len(), CLIPBOARD_FRAGMENT_MAX_WIRE_BYTES, CLIPBOARD_METADATA_MAX_WIRE_BYTES)
    {
        return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "clipboard fragment exceeds its wire budget").into());
    }
    let bytes = std::mem::size_of::<ClipboardFragment>()
        + 4 * std::mem::size_of::<Option<String>>()
        + std::mem::size_of::<Option<Vec<u8>>>();
    let grant = cx.retained_grant();
    if cx.should_yield() || cx.is_cancelled() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return Ok(false); }
    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
    cx.consume_fuel(1);
    *output = Some(ClipboardFragment {
        schema: schema.take().expect("checked metadata"),
        media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Raster },
        dsl_text: text.take().expect("checked metadata"),
        pack_bytes: png.take(),
        source_app: source_app.take().expect("checked metadata"),
        label: label.take().expect("checked metadata"),
    });
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_job::{Generation, OperationId};
    use semio_framework_value::{RetainedCloneGrant, retirement::controlled::ControlledRetirement};
    use semio_plugin::artifact_app_laws::OriginalWorkFixture;

    #[test]
    fn oversized_metadata_refuses_without_moving_png() {
        let grant = RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 };
        let mut caller = OriginalWorkFixture::with_source(OperationId(705), Generation(1), OriginalWorkFixture::stock(), || Some(1), u64::MAX, 1 << 20);
        let mut schema = Some("x".repeat(4096));
        let mut text = Some("{}".to_string());
        let mut source = Some("raster".to_string());
        let mut label = Some("Raster".to_string());
        let mut png = Some(vec![137, 80, 78, 71]);
        let pointer = png.as_ref().unwrap().as_ptr();
        let mut fragment = None;
        caller.turn(grant, |cx| {
            assert!(assemble(&mut schema, &mut text, &mut source, &mut label, &mut png, &mut fragment, cx).is_err());
            Ok(())
        }).unwrap();
        assert_eq!(png.as_ref().unwrap().as_ptr(), pointer);
        assert!(fragment.is_none());
        caller.finish();
    }

    #[test]
    fn original_png_moves_only_after_the_fragment_header_is_funded() {
        let grant = RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 };
        let mut caller = OriginalWorkFixture::with_source(OperationId(704), Generation(1), OriginalWorkFixture::stock(), || Some(1), u64::MAX, 1 << 20);
        let mut schema = Some("s.raster.clipboard.v1".to_string());
        let mut text = Some("{\"version\":1}".to_string());
        let mut source = Some("raster".to_string());
        let mut label = Some("Raster".to_string());
        let mut png = Some(vec![137, 80, 78, 71]);
        let pointer = png.as_ref().unwrap().as_ptr();
        let mut fragment = None;
        caller.turn(RetainedCloneGrant::default(), |cx| {
            assert!(!assemble(&mut schema, &mut text, &mut source, &mut label, &mut png, &mut fragment, cx)?);
            Ok(())
        }).unwrap();
        assert_eq!(png.as_ref().unwrap().as_ptr(), pointer);
        caller.turn(grant, |cx| {
            assert!(assemble(&mut schema, &mut text, &mut source, &mut label, &mut png, &mut fragment, cx)?);
            Ok(())
        }).unwrap();
        assert_eq!(fragment.as_ref().unwrap().pack_bytes.as_ref().unwrap().as_ptr(), pointer);
        assert!(png.is_none());
        let mut close = ControlledRetirement::retain(fragment);
        for _ in 0..128 {
            if close.terminal_is_empty() { break; }
            caller.turn(grant, |cx| {
                let demand = close.selected_demand(512)?;
                semio_framework_job::close_original_effect_step(cx, demand, |effect| close.step(512, effect))?;
                Ok(())
            }).unwrap();
        }
        assert!(close.terminal_is_empty());
        caller.finish();
    }
}
