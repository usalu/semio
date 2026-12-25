//! 🧪️ Real outline publication keeps relative inset widths, layer order and original snapshot identity.
use super::*;
use semio_framework_value::{RetainedCloneGrant,RetirementDemand,retirement::controlled::ControlledRetirement};
const STOCK:RetainedCloneGrant=RetainedCloneGrant{maximum_items:usize::MAX/4,maximum_copy_bytes:usize::MAX/4,maximum_capacity_bytes:usize::MAX/4,maximum_release_bytes:usize::MAX/4,maximum_depth:128};
const TURN:RetainedCloneGrant=RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:65536,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:64};
fn caller()->semio_framework_job::OriginalJobFixtureCaller{semio_framework_job::OriginalJobFixtureCaller::admit(semio_framework_job::OperationId(472),semio_framework_job::Generation(2),STOCK,semio_framework_job::default_now_us,u64::MAX,u64::MAX)}
fn drive(work:&mut LayoutRenderWork,doc:&LayoutSnapshot){
    let mut caller=caller();
    for _ in 0..2_000_000{
        if caller.turn(TURN,|cx|work.advance(doc,None,cx)).unwrap(){caller.retire(STOCK);return}
    }
    panic!("original live render did not terminate")
}
/// 📐️ The grant that pays exactly one retirement quote and nothing beyond it.
fn quoted_grant(demand:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:TURN.maximum_items,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth}}
/// 📏️ Every grant one unit below the quote in exactly one currency the quote spends.
fn short_quotes(demand:RetirementDemand)->Vec<RetirementDemand>{
    [(demand.copy_bytes,0),(demand.capacity_bytes,1),(demand.release_bytes,2),(demand.depth,3)].into_iter().filter(|(value,_)|*value>0).map(|(_,field)|{
        let mut short=demand;
        match field{0=>short.copy_bytes-=1,1=>short.capacity_bytes-=1,2=>short.release_bytes-=1,_=>short.depth-=1}
        short
    }).collect()
}
/// ♻️ Retires the owner only with its exact quote and proves that a grant one unit short of the quote in any currency never progresses.
fn retire(work:LayoutRenderWork){
    let mut owner=ControlledRetirement::new(work).unwrap_or_else(|_|panic!("controlled render"));
    let mut payer=caller();
    for _ in 0..1_000_000{
        if owner.terminal_is_empty(){payer.retire(STOCK);return}
        let demand=owner.selected_demand(4096).unwrap();
        for short in short_quotes(demand){
            payer.retirement_turn(quoted_grant(short),|cx|{semio_framework_job::close_original_effect_step(cx,demand,|effect|owner.step(4096,effect))?;Ok(())}).unwrap();
            assert_eq!(payer.receipt(),Default::default(),"a grant short of the quote {demand:?} by {short:?} progressed");
        }
        payer.retirement_turn(quoted_grant(demand),|cx|{semio_framework_job::close_original_effect_step(cx,demand,|effect|owner.step(4096,effect))?;Ok(())}).unwrap();
        assert!(payer.receipt()!=Default::default()||owner.terminal_is_empty(),"the exact quote {demand:?} did not progress");
    }
    panic!("render retirement did not terminate")
}
#[test]fn portable_transformed_segments_match_independent_matrix_fixture(){let fixture:Value=serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../../⚙️engine/🎬️scene/📄️paragraph/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();for row in fixture["segments"].as_array().unwrap(){let point=|value:&Value|[value[0].as_f64().unwrap(),value[1].as_f64().unwrap()];let s=&row["source"];let segment=match s["kind"].as_str().unwrap(){"move"=>PathSegment::Move{to:point(&s["to"])},"line"=>PathSegment::Line{to:point(&s["to"])},"quad"=>PathSegment::Quad{ctrl:point(&s["ctrl"]),to:point(&s["to"])},"cubic"=>PathSegment::Cubic{ctrl1:point(&s["ctrl1"]),ctrl2:point(&s["ctrl2"]),to:point(&s["to"])},_=>PathSegment::Close};let center=point(&row["center"]);let actual:Value=serde_json::from_str(&segment_json(&segment,row["baseline"].as_f64().unwrap(),row["italic"].as_bool().unwrap(),row["rotation"].as_f64().unwrap()as f32,[center[0]as f32,center[1]as f32]).unwrap()).unwrap();let expected=&row["expected"];assert_eq!(actual["kind"],expected["kind"]);for key in ["to","ctrl","ctrl1","ctrl2"]{if let Some(point)=expected.get(key){for at in 0..2{assert!((actual[key][at].as_f64().unwrap()-point[at].as_f64().unwrap()).abs()<0.000001);}}}}}
#[test]fn retained_render_publishes_real_glyph_paths_and_preserves_top_overlay(){let mut doc=semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();doc.stories[0].content="AB".into();doc.stories[0].style_runs.clear();let mut work=LayoutRenderWork::new();work.prepare(&doc,CanvasRenderInput { blueprint: true, overlay: r#"[{"id":"meta:utility"}]"#.into(), ..CanvasRenderInput::preview("", [0.0, 0.0, 1.0]) }).unwrap();drive(&mut work,&doc);let layers:Value=serde_json::from_str(&work.owners.output).unwrap();let layers=layers.as_array().unwrap();assert!(layers.iter().any(|layer|layer["id"]=="frame-text-1.glyph.0"&&layer["kind"]=="path"));assert!(layers.iter().all(|layer|layer["kind"]!="text"));assert_eq!(layers.last().unwrap()["id"],"meta:utility");retire(work);}
#[test]
fn read_only_canvas_publishes_glyph_paths_and_the_authored_image() {
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    document.stories[0].content = "AB".into();
    document.stories[0].style_runs.clear();
    let fixture: Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../../🖼️canvas/🧪️tests/🧫️fixtures/rotated-proxy.json")).unwrap();
    let source = &fixture["source"];
    let png = semio_framework_pixels::encode_png(&semio_framework_pixels::RasterImage {
        width: serde_json::from_value(source["width"].clone()).unwrap(),
        height: serde_json::from_value(source["height"].clone()).unwrap(),
        pixels: serde_json::from_value(source["rgba"].clone()).unwrap(),
    }).unwrap();
    let url = format!("data:image/png;base64,{}", crate::scene::canvas_layers::base64_encode(&png));
    document.links[0].state = Some("ready".into());
    document.links[0].proxy_data_url = Some(url.clone());
    let mut work = LayoutRenderWork::new();
    work.prepare(&document, CanvasRenderInput::preview(&document.pages[0].id, [0.0, 0.0, 1.0])).unwrap();
    drive(&mut work, &document);
    let layers: Vec<Value> = serde_json::from_str(&work.owners.output).unwrap();
    assert!(layers.iter().any(|layer| layer["id"] == "frame-text-1.glyph.0" && layer["kind"] == "path"));
    let image = layers.iter().find(|layer| layer["id"] == "frame-image-1.image").expect("linked image layer");
    assert_eq!(image["kind"], "image");
    assert_eq!(image["dataUrl"].as_str(), Some(url.as_str()));
    assert!(layers.iter().filter_map(|layer| layer["id"].as_str()).all(|id| !id.starts_with("layout.guide.") && !id.starts_with("meta:")));
    retire(work);
}

#[test]
fn preview_prepares_flow_only_when_a_story_is_visible() {
    let doc = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let fixture: Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../../⚙️engine/🎬️scene/📄️paragraph/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let bounds = doc.pages[0].frames.iter().find(|frame| frame.id() == "frame-text-1").unwrap().bounds();
    assert_eq!(Some(bounds.x), fixture["preview"]["storyXRange"][0].as_f64());
    assert_eq!(Some(bounds.x + bounds.width), fixture["preview"]["storyXRange"][1].as_f64());
    for view in fixture["preview"]["views"].as_array().unwrap() {
        let camera = [view["cameraX"].as_f64().unwrap(), 0.0, view["zoom"].as_f64().unwrap()];
        let expected = view["storyVisible"].as_bool().unwrap();
        let mut work = LayoutRenderWork::new();
        work.prepare(&doc, CanvasRenderInput { blueprint: true, ..CanvasRenderInput::preview("", camera) }).unwrap();
        drive(&mut work, &doc);
        assert_eq!(work.owners.text.flow_projection_ready(), expected);
        let layers: Value = serde_json::from_str(&work.owners.output).unwrap();
        assert_eq!(layers.as_array().unwrap().iter().any(|layer| layer["id"].as_str().is_some_and(|id| id.contains(".glyph."))), expected);
        let bars = view["lineBars"].as_bool().unwrap();
        let boxed = layers.as_array().unwrap().iter().filter(|layer| layer["id"].as_str().is_some_and(|id| id.contains(".glyph."))).all(|layer| layer["segments"].as_array().unwrap().len() == 5);
        assert!(!bars || boxed, "text below the legible zoom is one closed box per line");
        retire(work);
    }
}
#[test]fn changed_original_snapshot_is_refused(){let doc=semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();let changed=doc.clone();let mut work=LayoutRenderWork::new();work.prepare(&doc,CanvasRenderInput::preview("", [0.0, 0.0, 1.0])).unwrap();assert!(work.step(&changed,None).is_err());retire(work);}

#[test]
fn gesture_preview_translates_real_text_and_keeps_live_snapshot_identity() {
    let fixture: Value=serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../../🎭️modes/✏️edit/🛠️tools/🔄️transform/🧪️tests/🔬️unit/🔣️.json")).unwrap();
    let motion=fixture["previews"][0]["motion"].as_array().unwrap();
    let dx=motion[1].as_f64().unwrap();
    let dy=motion[2].as_f64().unwrap();
    let mut doc=semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    doc.stories[0].content="AB".into();
    doc.stories[0].style_runs.clear();
    let original=doc.clone();
    let frame="frame-text-1";
    let targets = vec![frame.to_string()];
    let gesture = FrameBoundsPreview::for_transform(&doc, &doc.pages[0].id, &targets, |bounds| {
        let mut moved = bounds.clone();
        moved.x += dx;
        moved.y += dy;
        moved
    }).expect("addressed frame preview");
    let collect = |preview| {
        let mut work = LayoutRenderWork::new();
        work.prepare(&doc, CanvasRenderInput {
            selected_ids: &targets, blueprint: true, preview,
            ..CanvasRenderInput::preview("", [0.0, 0.0, 1.0])
        }).unwrap();
        drive(&mut work, &doc);
        let result: Value = serde_json::from_str(&work.owners.output).unwrap();
        retire(work);
        result
    };
    let point = |layers: &Value| {
        let row = layers.as_array().unwrap().iter().find(|row| row["id"] == "frame-text-1.glyph.0").unwrap();
        let point = &row["segments"][0]["to"];
        [point[0].as_f64().unwrap(), point[1].as_f64().unwrap()]
    };
    let a = point(&collect(None));
    let z = point(&collect(Some(gesture)));
    assert!((z[0] - a[0] - dx).abs() < 1e-4);
    assert!((z[1] - a[1] - dy).abs() < 1e-4);
    assert_eq!(doc,original);
}

#[path="🖼️drawing/🦀️.rs"]mod drawing_tests;

#[test]
fn blueprint_emits_one_funded_page_row_before_entering_frame_ordering() {
    use semio_s_artifact_layout_layout_model::LayoutRect;
    let fixture: Value = serde_json::from_str(include_str!("blueprint-background.fixture.json")).unwrap();
    let number = |value: &Value| value.as_f64().unwrap();
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let page = &mut document.pages[0];
    page.width = number(&fixture["page"][0]);
    page.height = number(&fixture["page"][1]);
    page.margins.left = number(&fixture["margins"]["left"]);
    page.margins.top = number(&fixture["margins"]["top"]);
    page.margins.right = number(&fixture["margins"]["right"]);
    page.margins.bottom = number(&fixture["margins"]["bottom"]);
    page.columns.count = fixture["columns"]["count"].as_u64().unwrap().try_into().unwrap();
    page.columns.gutter = number(&fixture["columns"]["gutter"]);
    page.guides = fixture["guides"].as_array().unwrap().iter().map(|row|
        LayoutRect { x: number(&row[0]), y: number(&row[1]), width: number(&row[2]), height: number(&row[3]) }).collect();
    page.frames.clear();
    page.parent_page_id = None;

    let mut work = LayoutRenderWork::new();
    work.prepare(&document, CanvasRenderInput { blueprint: true, ..CanvasRenderInput::preview("", [0.0, 0.0, 1.0]) }).unwrap();
    assert_eq!(work.phase, BACKDROP_PHASE);
    assert!(work.flow_demand.is_none());
    assert_eq!(work.owners.chunks.len(), 0);
    assert!(work.owners.list.as_ref().unwrap().guides.is_empty());
    let mut job = caller();
    for _ in 0..64 {
        if work.owners.chunks.has_reserved_slot() { break; }
        job.turn(TURN, |cx| work.advance(&document, None, cx)).unwrap();
    }
    assert!(work.owners.chunks.has_reserved_slot());
    let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..TURN };
    job.turn(denied, |cx| work.advance(&document, None, cx)).unwrap();
    assert_eq!(work.owners.chunks.len(), 0);
    assert_eq!(work.index, 0);
    for _ in 0..64 {
        if work.phase != BACKDROP_PHASE { break; }
        let count = work.owners.chunks.len();
        job.turn(TURN, |cx| work.advance(&document, None, cx)).unwrap();
        assert!(work.owners.chunks.len() - count <= 1);
    }
    assert_eq!(work.phase, 1);
    assert_eq!(work.owners.chunks.len(), fixture["expected"].as_array().unwrap().len());
    job.retire(STOCK);
    drive(&mut work, &document);
    let layers: Vec<Value> = serde_json::from_str(&work.owners.output).unwrap();
    let page = &document.pages[0];
    let direct = crate::scene::layout_engine_and_views::build_interactive_display_list(&document, page, &page.id, &[], None, true, 0.0, 0.0, 1.0, None);
    assert_eq!(layers, crate::scene::canvas_layers::page_layers(&direct, true, Default::default()));
    let rows = layers.iter().map(|layer| {
        let as_point = |point: &Value| [number(&point[0]) as i32, number(&point[1]) as i32];
        json!([layer["id"], as_point(&layer["segments"][0]["to"]), as_point(&layer["segments"][1]["to"])])
    }).collect();
    assert_eq!(Value::Array(rows), fixture["expected"]);
    retire(work);

    let mut cancelled = LayoutRenderWork::new();
    cancelled.prepare(&document, CanvasRenderInput { blueprint: true, ..CanvasRenderInput::preview("", [0.0, 0.0, 1.0]) }).unwrap();
    let mut job = caller();
    for _ in 0..64 {
        if cancelled.owners.chunks.has_reserved_slot() { break; }
        job.turn(TURN, |cx| cancelled.advance(&document, None, cx)).unwrap();
    }
    assert!(cancelled.owners.chunks.has_reserved_slot());
    let small = RetainedCloneGrant {
        maximum_copy_bytes: std::mem::size_of::<Chunk>() + 32, maximum_capacity_bytes: 32, ..TURN
    };
    job.turn(small, |cx| cancelled.advance(&document, None, cx)).unwrap();
    assert_eq!(cancelled.owners.chunks.len(), 1);
    assert_eq!(cancelled.backdrop_byte, 32);
    job.cancel().cancel_now();
    assert!(!job.turn(TURN, |cx| cancelled.advance(&document, None, cx)).unwrap());
    assert_eq!(cancelled.owners.chunks.len(), 1);
    assert_eq!(job.receipt(), Default::default());
    retire(cancelled);
    job.retire(STOCK);
}

#[test]
fn empty_document_publishes_zero_canvas_layers() {
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    document.pages.clear();
    let mut work = LayoutRenderWork::new();
    work.prepare(&document, CanvasRenderInput::preview("", [0.0, 0.0, 1.0])).unwrap();
    assert!(work.owners.chunks.is_empty());
    drive(&mut work, &document);
    assert_eq!(work.owners.output, "[]");
    retire(work);
}

#[test]
fn a_render_with_slow_cards_publishes_after_its_turn_budget_and_finishes_over_refreshes() {
    use semio_s_artifact_layout_layout_model::{Frame, LayoutBounds};
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let layer_id = document.pages[0].layers[0].id.clone();
    let markdown = "a\\n\\n".repeat(12_000);
    document.pages[0].frames = vec![Frame::Card { id: "slow".into(), layer_id, bounds: LayoutBounds { x: 0.0, y: 0.0, width: 400.0, height: 4_000.0, rotation: 0.0 }, locked: None, visible: None, card_kind: "text".into(), content: format!("{{\"markdown\":\"{markdown}\"}}"), link_id: None }];
    let page = document.pages[0].id.clone();
    let mut renders = 0;
    loop {
        let mut work = LayoutRenderWork::new();
        work.prepare(&document, CanvasRenderInput::preview(&page, [0.0, 0.0, 1.0])).unwrap();
        drive(&mut work, &document);
        assert!(work.card_turns <= CARD_TURNS_PER_RENDER);
        assert!(work.owners.output.contains("slow.card."), "every render shows the card: {}", work.owners.output.len());
        retire(work);
        renders += 1;
        crate::scene::cards::assign_refresh(1);
        if !crate::scene::cards::take_refresh(1) {
            break;
        }
        assert!(renders < 1_000, "the card never finished");
    }
    assert!(renders > 1, "the card is slower than one render");
}

#[test]
fn the_overset_mark_sits_in_the_turned_lower_right_corner_at_screen_size() {
    let corpus: Value = serde_json::from_str(include_str!("overset.json")).unwrap();
    for case in corpus["cases"].as_array().unwrap() {
        let bounds = std::array::from_fn(|at| case["bounds"][at].as_f64().unwrap());
        let mark: Value = serde_json::from_str(&overset_mark("frame", bounds, case["zoom"].as_f64().unwrap()).unwrap()).unwrap();
        let points: Vec<[f64; 2]> = mark["segments"].as_array().unwrap().iter().filter_map(|segment| Some([segment["to"][0].as_f64()?, segment["to"][1].as_f64()?])).collect();
        for (at, point) in points.iter().take(4).enumerate() {
            let wanted = &case["square"][at];
            assert!((point[0] - wanted[0].as_f64().unwrap()).abs() < 1e-6 && (point[1] - wanted[1].as_f64().unwrap()).abs() < 1e-6, "{}: {point:?}", case["name"]);
        }
        let turns = |ring: &[[f64; 2]]| (0..ring.len()).map(|at| ring[at][0] * ring[(at + 1) % ring.len()][1] - ring[(at + 1) % ring.len()][0] * ring[at][1]).sum::<f64>();
        assert!(turns(&points[..4]) * turns(&points[4..]) < 0.0, "the plus is cut out of the square");
    }
}

#[test]
fn only_the_blueprint_marks_the_last_frame_of_an_overset_story() {
    let mut fitting = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    fitting.stories[0].content = "AB".into();
    fitting.stories[0].style_runs.clear();
    let mut overset = fitting.clone();
    overset.stories[0].content = "Sphinx of black quartz judge my vow. ".repeat(200);
    for (document, blueprint, marked) in [(&fitting, true, false), (&overset, true, true), (&overset, false, false)] {
        let mut work = LayoutRenderWork::new();
        work.prepare(document, CanvasRenderInput { blueprint, ..CanvasRenderInput::preview("", [0.0, 0.0, 1.0]) }).unwrap();
        drive(&mut work, document);
        let layers: Vec<Value> = serde_json::from_str(&work.owners.output).unwrap();
        let marks: Vec<&str> = layers.iter().filter_map(|layer| layer["id"].as_str()).filter(|id| id.ends_with(".overset")).collect();
        assert_eq!(marks, if marked { vec!["frame-text-1.overset"] } else { Vec::new() });
        retire(work);
    }
}
