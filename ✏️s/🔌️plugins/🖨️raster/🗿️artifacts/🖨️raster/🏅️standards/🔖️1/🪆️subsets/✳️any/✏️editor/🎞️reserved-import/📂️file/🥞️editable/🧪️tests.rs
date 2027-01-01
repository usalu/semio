//! 🧪️ Exercises the editor adapter with genuine original Source and retirement loans.
use super::*;
use semio_plugin::artifact_app_laws::OriginalWorkFixture;

#[test]
fn original_psd_file_source_resumes_and_preserves_input_custody() {
    for (bytes, editable) in [
        (&include_bytes!("../../../../../../../../../../../🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/mounted-editable-synthetic.psd")[..], true),
        (&include_bytes!("../../../../../../../../../../../🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/psb-rgb16-zip-composite.psb")[..], false),
    ] {
        let mut caller = OriginalWorkFixture::new();
        let grant = OriginalWorkFixture::stock();
        let mut input = Some(bytes.to_vec());
        let pointer = input.as_ref().unwrap().as_ptr();
        let mut source = PsdFileSource::default();
        caller.work_turn(grant, 0, |cx| {
            assert!(matches!(source.advance(&mut input, cx)?, PsdFileSourceStep::Pending));
            Ok(())
        }).unwrap();
        assert_eq!(input.as_ref().unwrap().as_ptr(), pointer);
        let mut outcome = PsdFileSourceStep::Pending;
        for _ in 0..64 {
            outcome = caller.work_turn(grant, 1, |cx| source.advance(&mut input, cx)).unwrap();
            if !matches!(outcome, PsdFileSourceStep::Pending) { break; }
        }
        if editable {
            assert!(matches!(outcome, PsdFileSourceStep::Editable));
            assert!(input.is_none());
            let mut next = None;
            caller.work_turn(grant, 0, |cx| {
                assert!(!source.transfer_editable(&mut next, cx)?);
                Ok(())
            }).unwrap();
            caller.work_turn(grant, 1, |cx| {
                assert!(source.transfer_editable(&mut next, cx)?);
                Ok(())
            }).unwrap();
            let Some(RasterPsdSource::Editable { source: document, records }) = next else { panic!("expected original editable PSD ownership") };
            assert_eq!(records, 4);
            assert_eq!(document.bytes().as_ptr(), pointer);
            source.editable = Some(RasterPsdSource::Editable { source: document, records });
        } else {
            assert!(matches!(outcome, PsdFileSourceStep::Bitmap));
            assert_eq!(input.as_ref().unwrap().as_ptr(), pointer);
        }
        source.begin_close();
        for _ in 0..256 {
            if source.terminal_is_empty() { break; }
            caller.turn(grant, |cx| cx.with_original_retirement(|cx| {
                let demand = source.close_demands(4096)?;
                semio_framework_job::close_original_effect_step(cx, demand, |effect| source.close_step(4096, effect))?;
                Ok(())
            })).unwrap();
        }
        assert!(source.terminal_is_empty());
        caller.finish();
    }
}

#[test]
fn photoshop_wire_magic_recognizes_each_complete_base64_variant() {
    for row in include_str!("🧫️wire-magic.tsv").lines() {
        let (encoded, expected) = row.split_once('\t').unwrap();
        assert_eq!(is_psd_base64(encoded), expected == "psd", "{encoded}");
    }
}
