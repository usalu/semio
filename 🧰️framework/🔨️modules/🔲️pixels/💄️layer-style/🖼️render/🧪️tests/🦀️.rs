//! 🧪️ The shared layer style cases through the chunked renderer and the shared stack compositor; librsvg checks the same
//! samples in TypeScript.
use super::*;
use semio_framework_pixels::compositing::tiles::CompositeRefresh;
use semio_framework_pixels::compositing::layers::RasterStackMask;
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("fixture parses")
}

fn number(value: &Value) -> u32 {
    value.as_u64().expect("whole number") as u32
}

fn style(value: &Value) -> LayerStyle {
    semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("style decodes")
}

fn solid(key: &str, width: u32, height: u32, color: [u8; 4]) -> (String, RasterSourceLease) {
    (key.into(), RasterSourceLease::Contiguous(RasterLease(Arc::new(RasterImage { width, height, pixels: color.repeat((width * height) as usize) }))))
}

fn layer(id: &str, key: &str) -> RasterStackLayer {
    RasterStackLayer { id: id.into(), visible: true, clipping: false, opacity: 1.0, blend_mode: CompositeBlend::Normal, transform: transform(IDENTITY), mask: None::<RasterStackMask>, content: RasterStackContent::Pixel { width: None, height: None, image_key: Some(key.into()) } }
}

fn input(data: &Value) -> RasterStackInput {
    let color: [u8; 4] = std::array::from_fn(|channel| number(&data["color"][channel]) as u8);
    RasterStackInput { layers: vec![layer("card", "card")], images: vec![solid("card", number(&data["rect"]["width"]), number(&data["rect"]["height"]), color)] }
}

fn styles(value: &Value) -> BTreeMap<String, LayerStyle> {
    BTreeMap::from([("card".to_string(), style(value))])
}

fn composite(input: RasterStackInput) -> Vec<u8> {
    let mut job = RasterStackJob::new(input);
    job.frame([-32.0, -32.0], [64, 64]);
    while !job.advance(TURN, &mut RetainedWorkLedger::new(STOCK), &mut None).expect("composite advances").done {
        assert!(job.last_turn_work() > 0);
    }
    job.into_result(&mut BlockingTurns::new(65536)).expect("composite result").image.pixels
}

fn styled(input: RasterStackInput, styles: BTreeMap<String, LayerStyle>, budget: usize) -> Vec<u8> {
    let mut job = StyledStackJob::new(input, styles, Some([-32.0, -32.0]));
    let mut previous = 0;
    loop {
        let progress = job.advance(budget).expect("styles advance");
        assert!(progress.completed >= previous && progress.completed <= progress.total);
        previous = progress.completed;
        if progress.done {
            break;
        }
    }
    composite(job.take_input().expect("styled stack"))
}

fn pixel(pixels: &[u8], x: usize, y: usize) -> [u8; 4] {
    std::array::from_fn(|channel| pixels[(y * 64 + x) * 4 + channel])
}

#[test]
fn shared_cases_match_their_samples_for_every_budget() {
    let data = fixture();
    for case in data["cases"].as_array().expect("cases") {
        let output = styled(input(&data), styles(&case["style"]), TURN);
        assert_eq!(output, styled(input(&data), styles(&case["style"]), 97), "{}", case["name"]);
        for sample in case["samples"].as_array().expect("samples") {
            let row: Vec<u32> = sample.as_array().expect("sample").iter().map(number).collect();
            let actual = pixel(&output, row[0] as usize, row[1] as usize);
            assert!(actual.iter().zip(&row[2..]).all(|(a, b)| u32::from(*a).abs_diff(*b) <= 1), "{} at {},{}: {actual:?}", case["name"], row[0], row[1]);
        }
    }
}

#[test]
fn refused_styles_are_refused() {
    for refused in fixture()["refused"].as_array().expect("refused") {
        assert!(style(refused).validate().is_err(), "{refused}");
    }
}

#[test]
fn an_unstyled_stack_is_untouched() {
    let data = fixture();
    assert_eq!(styled(input(&data), BTreeMap::new(), 1), composite(input(&data)));
}

#[test]
fn clipped_layers_stay_inside_the_content_of_a_styled_base() {
    let data = fixture();
    let mut stack = input(&data);
    let mut paint = layer("paint", "paint");
    paint.clipping = true;
    stack.layers.push(paint);
    stack.images.push(solid("paint", 64, 64, [0, 255, 0, 255]));
    let output = styled(stack, styles(&data["cases"][2]["style"]), TURN);
    assert_eq!(pixel(&output, 32, 32), [0, 255, 0, 255]);
    assert_eq!(pixel(&output, 18, 32), [0, 0, 255, 255]);
}

#[test]
fn the_outline_width_is_measured_on_the_canvas_of_a_scaled_group() {
    let data = fixture();
    let mut stack = input(&data);
    let children = std::mem::take(&mut stack.layers);
    stack.layers.push(group("frame".into(), transform([2.0, 0.0, 0.0, 2.0, 0.0, 0.0]), children));
    let output = styled(stack, styles(&data["cases"][2]["style"]), TURN);
    assert_eq!(pixel(&output, 4, 32), [0, 0, 255, 255]);
    assert_eq!(pixel(&output, 3, 32), [0, 0, 0, 0]);
}

#[test]
fn cancelling_stops_before_anything_is_published() {
    let data = fixture();
    let mut job = StyledStackJob::new(input(&data), styles(&data["cases"][1]["style"]), None);
    assert!(!job.advance(1).expect("one turn").done);
    job.cancel();
    assert_eq!(job.advance(1), Err(PixelEditError::Cancelled));
    assert!(job.take_input().is_err());
}

/// 🩹️ Painting at the edge of a layer with a shadow forty pixels off: the composite refreshed from the shown picture, told
/// that the layer's image changed only inside the painted rectangle, equals the composite made from nothing.
#[test]
fn a_shortcut_refresh_over_a_styled_layer_equals_a_whole_composite() {
    let style = style(&serde_json::json!({"dropShadow":{"color":"#000000","opacity":0.6,"offsetX":40.0,"offsetY":40.0,"blur":12.0},"outline":{"color":"#ff0000ff","width":5.0,"position":"outside"}}));
    let ground = solid("ground", 1024, 1024, [200, 210, 220, 255]);
    let picture = |paint: bool| {
        let mut pixels = vec![0_u8; 200 * 200 * 4];
        for y in 40..160_usize { for x in 40..160_usize { pixels[(y * 200 + x) * 4..(y * 200 + x) * 4 + 4].copy_from_slice(&[10, 120, 60, 255]); } }
        if paint { for y in 150..180_usize { for x in 150..180_usize { pixels[(y * 200 + x) * 4..(y * 200 + x) * 4 + 4].copy_from_slice(&[220, 30, 30, 255]); } } }
        Arc::new(RasterImage { width: 200, height: 200, pixels })
    };
    let (before, after) = (picture(false), picture(true));
    let job = |card: &Arc<RasterImage>| {
        let input = RasterStackInput { layers: vec![layer("ground", "ground"), layer("card", "card")], images: vec![ground.clone(), ("card".into(), RasterSourceLease::Contiguous(RasterLease(Arc::clone(card))))] };
        let input = styled_input(input, BTreeMap::from([("card".to_string(), style.clone())]), None).expect("styled stack");
        let mut job = RasterStackJob::new(input);
        job.frame([-512.0, -512.0], [1024, 1024]);
        job
    };
    let run = |job: &mut RasterStackJob| while !job.advance(TURN, &mut RetainedWorkLedger::new(STOCK), &mut None).expect("composite advances").done {};
    let result = |job: RasterStackJob| job.into_result(&mut BlockingTurns::new(65536)).expect("composite result").image.pixels;
    let mut shown = job(&before);
    run(&mut shown);
    let plan = shown.composite().expect("composite").plan();
    let canvas = result(shown);
    let mut refreshed = job(&after);
    refreshed.refresh(CompositeRefresh { plan: Some(plan), stale: Vec::new(), view: None, canvas, changed: Some((Arc::as_ptr(&after) as usize, [150, 150, 180, 180])) });
    run(&mut refreshed);
    assert!(refreshed.composite().expect("composite").tiles() < 16, "only the reachable tiles are composited again");
    let mut whole = job(&after);
    run(&mut whole);
    assert_eq!(result(refreshed), result(whole));
}

/// 🧱️ A square of `side` pixels, opaque inside `from..to` on both axes, with a dot of another colour at `dot`.
fn card(side: u32, from: u32, to: u32, dot: u32) -> RasterStackInput {
    let mut pixels = vec![0; (side * side * 4) as usize];
    for y in from..to {
        for x in from..to {
            let at = ((y * side + x) * 4) as usize;
            pixels[at..at + 4].copy_from_slice(&if x == dot && y == dot { [220, 30, 30, 255] } else { [10, 120, 60, 255] });
        }
    }
    let image = RasterImage { width: side, height: side, pixels };
    RasterStackInput { layers: vec![layer("card", "card")], images: vec![("card".into(), RasterSourceLease::Contiguous(RasterLease(Arc::new(image))))] }
}

fn run(input: RasterStackInput, styles: &BTreeMap<String, LayerStyle>, cache: StyleCache) -> (Vec<u8>, StyleCache, usize) {
    let mut job = StyledStackJob::new(input, styles.clone(), Some([-32.0, -32.0])).reusing(cache);
    let mut turns = 0;
    while !job.advance(64).expect("styles advance").done {
        turns += 1;
    }
    let cache = job.take_cache();
    let mut whole = RasterStackJob::new(job.take_input().expect("styled stack"));
    whole.frame([-180.0, -180.0], [360, 360]);
    while !whole.advance(TURN, &mut RetainedWorkLedger::new(STOCK), &mut None).expect("composite advances").done {}
    (whole.into_result(&mut BlockingTurns::new(65536)).expect("composite result").image.pixels, cache, turns)
}

#[test]
fn a_cached_repaint_equals_a_fresh_one_and_an_untouched_layer_is_not_rendered() {
    let all = BTreeMap::from([("card".to_string(), style(&serde_json::json!({"dropShadow":{"color":"#000000","opacity":0.6,"offsetX":6,"offsetY":4,"blur":6},"outline":{"color":"#ff0000ff","width":2,"position":"center"},"innerGlow":{"color":"#ffffbe","opacity":0.8,"size":5},"gradientOverlay":{"from":"#000000ff","to":"#ffffff40","angle":30}})))]);
    let original = card(300, 20, 280, 0);
    let image = original.images[0].clone();
    let layers = original.layers.clone();
    let (first, cache, full) = run(original, &all, StyleCache::default());
    let (again, cache, untouched) = run(RasterStackInput { layers: layers.clone(), images: vec![image] }, &all, cache);
    assert_eq!(first, again);
    assert!(untouched < full / 8, "an unchanged layer must not render again: {untouched} of {full}");
    let (patched, _, partial) = run(card(300, 20, 280, 40), &all, cache);
    let (fresh, _, _) = run(card(300, 20, 280, 40), &all, StyleCache::default());
    assert_eq!(patched, fresh);
    assert!(partial < full, "a dot repaints only the tiles within reach: {partial} of {full}");
}

