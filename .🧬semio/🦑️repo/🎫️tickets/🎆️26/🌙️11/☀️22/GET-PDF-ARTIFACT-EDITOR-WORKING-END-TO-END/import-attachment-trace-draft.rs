#[test]
fn trace_compressed_attachment_import_and_cancel() {
    use semio_plugin::{NaturalFileDecodeStep, app::NATURAL_SOURCE_TOOL_CONTRACT};
    use semio_plugin::artifact_app_laws::OriginalWorkFixture;
    for key in ["SEMIO_PDF_TRACE_SMALL", "SEMIO_PDF_TRACE_LARGE"] {
        let input = std::fs::read(std::env::var_os(key).expect("fixture path")).unwrap();
        let (mut scope, mut decoder, granted) = admit_paged_decoder(&input, NATURAL_SOURCE_TOOL_CONTRACT);
        let mut last_work = 0;
        let mut completed = None;
        for turn in 0..32 {
            let (step,stage) = scope.turn(granted, |cx| { let step=decoder.advance(cx).unwrap(); Ok((step,cx.stage())) }).unwrap();
            match step {
                NaturalFileDecodeStep::Progress(p) => {
                    assert!(p.completed_work_units >= last_work);
                    eprintln!("{key} turn={turn} stage={stage} input={} items={} output={} work={}", p.consumed_input_bytes, p.decoded_items, p.owned_output_bytes, p.completed_work_units);
                    last_work = p.completed_work_units;
                }
                NaturalFileDecodeStep::Yield => eprintln!("{key} turn={turn} stage={stage} yield"),
                NaturalFileDecodeStep::Complete { snapshot, progress } => { eprintln!("{key} turn={turn} stage={stage} complete work={}",progress.completed_work_units); completed=Some(snapshot); break; }
            }
        }
        if completed.is_none() {
            semio_framework_async::poll::resolve_ready(scope.cancel().cancel());
            assert!(matches!(scope.turn(granted, |cx| Ok(decoder.advance(cx).unwrap())).unwrap(), NaturalFileDecodeStep::Yield));
        }
        close_paged_decoder(&mut scope, decoder, granted);
        if let Some(snapshot)=completed { scope.retire_owned(snapshot, OriginalWorkFixture::stock()); }
        scope.finish();
    }
}
