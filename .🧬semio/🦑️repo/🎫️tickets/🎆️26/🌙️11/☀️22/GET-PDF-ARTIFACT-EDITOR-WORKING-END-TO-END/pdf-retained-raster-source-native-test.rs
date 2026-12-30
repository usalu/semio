//! 🧪️ Draft native source law for inclusion as a child of PDF page export.
use super::*;
use semio_framework_job::{close_original_effect_step, Generation, OperationId, OriginalJobFixtureCaller, OriginalSourceBinding};
use semio_framework_value::{paged_base64::{PagedBase64Cursor, PagedBase64Source}, RetainedCloneGrant, RetainedCloneProgress};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_s_artifact_stdio_pdf_mut_family_11::standards::v1_7::subsets::base::io::import::decode_pdf;

const TURN: RetainedCloneGrant = RetainedCloneGrant {
    maximum_items: 64, maximum_copy_bytes: 524_288, maximum_capacity_bytes: 16_777_216,
    maximum_release_bytes: 1_048_576, maximum_depth: 4096,
};
const STOCK: RetainedCloneGrant = RetainedCloneGrant {
    maximum_items: 1 << 22, maximum_copy_bytes: 1 << 28, maximum_capacity_bytes: 1 << 27,
    maximum_release_bytes: 1 << 27, maximum_depth: 4096,
};
const SOURCE_LIMIT: usize = 2 * 1024 * 1024;
type Cursor = PagedBase64Cursor<SOURCE_LIMIT>;

#[test]
fn visible_pdf_jpeg_source_stages_and_closes_on_its_original_caller() {
    let input = std::fs::read(std::env::var_os("SEMIO_PDF_JPEG_FIXTURE").expect("fixture PDF path")).unwrap();
    let jpeg = std::fs::read(std::env::var_os("SEMIO_PDF_JPEG_BYTES").expect("independent JPEG path")).unwrap();
    let snapshot = decode_pdf(&input).expect("independent JPEG PDF opens");
    assert_eq!(snapshot.pages.len(), 2);
    let mut export = PngExport::new(&snapshot, vec![0, 1], Some(72)).unwrap().bundled();
    assert!(export.advance(&snapshot, 1).unwrap().is_none());
    let draft = export.draft.as_mut().expect("the first real page draft");
    for _ in 0..10_000 {
        if draft.image.is_some() { break; }
        assert!(!draft.draw(1).expect("the page reaches its visible image"));
    }
    assert!(matches!(draft.image.as_ref(), Some(PendingPageImage::Decode(_))), "visible JPEG reaches the decode seam");
    let arc = Arc::as_ptr(&draft.objects);
    let payload = draft.objects[draft.object].layers[draft.layer]["image"]["src"].as_str().expect("image source");
    assert!(payload.starts_with("data:image/jpeg;base64,"), "the scene retains the independent JPEG source");
    let identity = (payload.as_ptr(), payload.len());
    let source = PagedBase64Source::Inline(payload);
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(8402), Generation(1), STOCK, semio_framework_job::default_now_us, u64::MAX, 1 << 30);
    let mut foreign = OriginalJobFixtureCaller::admit(OperationId(8403), Generation(1), STOCK, semio_framework_job::default_now_us, u64::MAX, 1 << 30);
    let mut decoder = caller.admitted_decoder();
    caller.retain_dispatch().unwrap();
    let binding = caller.turn_with_decoder(TURN, &mut decoder, |cx| {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        Ok(OriginalSourceBinding::borrow(cx))
    }).unwrap();
    assert!(!foreign.turn(TURN, |cx| Ok(binding.matches(cx))).unwrap());
    let mut cursor = caller.turn_with_decoder(TURN, &mut decoder, |cx| {
        assert!(binding.matches(cx));
        let grant = cx.retained_grant();
        let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| {
            let demand = semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Cursor>(), depth: 1, ..Default::default() };
            if !effect.funds(demand, 1)? || !effect.performed(1)? { return Ok(None); }
            let cursor = Cursor::new("data:image/jpeg;base64,", SOURCE_LIMIT, &source)?;
            Ok(Some((cursor, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
        })? else { return Ok(None); };
        cx.consume_fuel(u64::try_from(work).unwrap());
        let Some((cursor, progress)) = result? else { return Ok(None); };
        cx.consume_retained(progress)?;
        Ok(Some(cursor))
    }).unwrap().expect("original Source admits the real cursor");
    let mut denied = 0;
    for _ in 0..100_000 {
        if cursor.is_complete() { break; }
        assert_eq!(Arc::as_ptr(&draft.objects), arc);
        assert_eq!((payload.as_ptr(), payload.len()), identity);
        let (demand, _) = cursor.next_demand().unwrap();
        if demand.copy_bytes > 0 {
            let short = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes - 1,
                maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: 0, maximum_depth: demand.depth };
            let before = cursor.next_demand().unwrap();
            caller.turn_with_decoder(short, &mut decoder, |cx| {
                assert!(binding.matches(cx));
                let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| cursor.advance(&source, effect))? else { return Ok(()); };
                cx.consume_fuel(u64::try_from(work).unwrap());
                let receipt = result?;
                assert_eq!(receipt, RetainedCloneProgress::default());
                cx.consume_retained(receipt)?;
                Ok(())
            }).unwrap();
            assert_eq!(cursor.next_demand().unwrap(), before);
            denied += 1;
        }
        if demand.capacity_bytes > 0 {
            let short = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes,
                maximum_capacity_bytes: demand.capacity_bytes - 1, maximum_release_bytes: 0, maximum_depth: demand.depth.max(1) };
            let before = cursor.next_demand().unwrap();
            caller.turn_with_decoder(short, &mut decoder, |cx| {
                assert!(binding.matches(cx));
                let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| cursor.advance(&source, effect))? else { return Ok(()); };
                cx.consume_fuel(u64::try_from(work).unwrap());
                let receipt = result?;
                assert_eq!(receipt, RetainedCloneProgress::default());
                cx.consume_retained(receipt)?;
                Ok(())
            }).unwrap();
            assert_eq!(cursor.next_demand().unwrap(), before);
            denied += 1;
        }
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes,
            maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: 0, maximum_depth: demand.depth.max(1) };
        caller.turn_with_decoder(grant, &mut decoder, |cx| {
            assert!(binding.matches(cx));
            let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| cursor.advance(&source, effect))? else { return Ok(()); };
            cx.consume_fuel(u64::try_from(work).unwrap());
            cx.consume_retained(result?)?;
            Ok(())
        }).unwrap();
    }
    assert!(denied > 0 && cursor.is_complete(), "the actual source pages finish under original turns");
    let pages = caller.turn_with_decoder(TURN, &mut decoder, |cx| {
        assert!(binding.matches(cx));
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| cursor.take(effect))? else { return Ok(None); };
        cx.consume_fuel(u64::try_from(work).unwrap());
        let Some((pages, receipt)) = result? else { return Ok(None); };
        cx.consume_retained(receipt)?;
        Ok(Some(pages))
    }).unwrap().expect("the original page owner moves once");
    assert!(pages.iter().eq(jpeg.iter().copied()), "the borrowed PDF JPEG equals the independent PDF extraction");
    assert_eq!(export.progress().0, 0);
    assert!(export.effects.is_empty(), "a source alone publishes no partial export");
    caller.cancel().cancel_now();
    caller.fund_fuel(1 << 20);
    let mut owner = ControlledRetirement::new((cursor, pages)).unwrap_or_else(|_| panic!("source owner retirement unsupported"));
    for _ in 0..65_536 {
        if owner.terminal_is_empty() { break; }
        caller.turn_with_decoder(TURN, &mut decoder, |cx| cx.with_original_retirement(|cx| {
            assert!(binding.matches(cx));
            let demand = owner.selected_demand(TURN.maximum_copy_bytes)?;
            close_original_effect_step(cx, demand, |effect| owner.step(TURN.maximum_copy_bytes, effect))?;
            Ok(())
        })).unwrap();
    }
    assert!(owner.terminal_is_empty(), "all source backings retire through the original close");
    for _ in 0..semio_framework_job::ORIGINAL_DECODER_TEARDOWN_STEPS {
        let (quote, _) = semio_framework_job::original_decoder_teardown_quote(&decoder).unwrap();
        caller.turn(quote, |cx| { decoder.close_on_source(cx)?; Ok(()) }).unwrap();
    }
    assert!(decoder.terminal_is_empty());
    caller.retire(TURN);
    foreign.retire(TURN);
}
