use super::{RetainedSvgInput, RetainedSvgStroke, RetainedSvgWriter};
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::{RetainedCloneGrant, RetainedWorkPoll};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioRgba;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawCanvas, PathSegment, SemioPoint2};

#[test]
fn real_path_reaches_bounded_svg_and_retires() {
    run_path(true);
    run_path(false);
}

fn run_path(closed: bool) {
    let fixture = include_str!("../🧪️fixtures/🔣️.json");
    assert!(fixture.contains("\"layerId\":\"deck & rail\""));
    let encoded = if closed { fixture.split_once("\"expected\":\"").unwrap().1.split_once("\",\"expectedOpen\"").unwrap().0 } else { fixture.split_once("\"expectedOpen\":\"").unwrap().1.rsplit_once("\"}").unwrap().0 };
    let expected = encoded.replace("\\\"", "\"").replace("\\n", "\n");
    let canvas = DrawCanvas { width: 30.0, height: 20.0, background: None };
    let translation = SemioPoint2 { x: 5.0, y: 7.0 };
    let black = SemioRgba { r: 0.0, g: 0.0, b: 0.0, a: 1.0 };
    let mut segments = vec![PathSegment::MoveTo { to: SemioPoint2 { x: 0.0, y: 0.0 } }, PathSegment::LineTo { to: SemioPoint2 { x: 30.0, y: 0.0 } }, PathSegment::LineTo { to: SemioPoint2 { x: 30.0, y: 20.0 } }];
    if closed { segments.push(PathSegment::Close); }
    let input = RetainedSvgInput { canvas: &canvas, layer_id: "deck & rail", group_translation: &translation, stroke: Some(RetainedSvgStroke { color: &black, width: 1.0 }), segments: &segments };
    let stock = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 16_777_216, maximum_capacity_bytes: 16_777_216, maximum_release_bytes: 16_777_216, maximum_depth: 256 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(0x535647), Generation(1), stock, || Some(1_000), 1_500, 10_000_000);
    let mut writer = Box::pin(RetainedSvgWriter::new());
    let (_, quote) = writer.as_ref().next_demand(&input, 256).unwrap();
    let mut denied = Vec::with_capacity(16);
    caller.turn(stock, |cx| {
        let (poll, work) = cx.with_original_effect(stock, |_, effect| {
            let grant = effect.grant();
            let mut short = effect.nested_within(grant, quote - 1);
            writer.as_mut().advance(&input, &mut denied, 16, 256, &mut short)
        })?.expect("original effect");
        let RetainedWorkPoll::Complete(turn) = poll else { panic!("denied turn pending") };
        assert_eq!(turn.result.unwrap().progress(), Default::default());
        assert_eq!(work, 0);
        assert!(denied.is_empty());
        Ok(())
    }).unwrap();
    let mut actual = Vec::new();
    for _ in 0..1_000_000 {
        if writer.as_ref().is_done() { break; }
        let mut page = Vec::with_capacity(16);
        caller.turn(stock, |cx| {
            let (poll, _) = cx.with_original_effect(stock, |_, effect| writer.as_mut().advance(&input, &mut page, 16, 256, effect))?.expect("original effect");
            match poll {
                RetainedWorkPoll::Complete(turn) => { let progress = turn.result.unwrap().progress(); assert!(progress.copied_bytes >= page.len()); cx.consume_retained(progress)?; }
                RetainedWorkPoll::Pending { .. } => assert!(page.is_empty()),
            }
            Ok(())
        }).unwrap();
        actual.extend_from_slice(&page);
    }
    assert!(writer.as_ref().is_done());
    assert_eq!(std::str::from_utf8(&actual).unwrap(), expected);
    for _ in 0..1_000_000 {
        if writer.as_ref().terminal_is_empty() { break; }
        caller.retirement_turn(stock, |cx| {
            let (poll, _) = cx.with_original_effect(stock, |_, effect| writer.as_mut().close_step(256, effect))?.expect("original effect");
            if let RetainedWorkPoll::Complete(turn) = poll { cx.consume_retained(turn.result.unwrap().progress())?; }
            Ok(())
        }).unwrap();
    }
    assert!(writer.as_ref().terminal_is_empty());
    caller.retire(stock);
}
