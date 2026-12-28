//! 🧪️ The chain fixture, cancel at every step, blobs that never arrive, witnesses, selections, a 2 GiB
//! document under a memory ceiling, and the time of each kind of edit.
use super::*;
use semio_framework_pixels::editing::{fill_in_place, flood_selection, stroke_bounds, PixelEditJob, StrokeSweep};
use semio_framework_pixels::RasterImage;
use semio_framework_pixels_adjust::{apply_effect, BrushJob, BrushWindow, SmudgeStroke};
use semio_framework_pixels_resample::{drop_floating, Rect as Window, ResizeJob, SampleKind, TransformJob};
use semio_framework_pixels_tiles::{EncodeJob, ReadJob, Rect, TileBlobs};
use semio_framework_trace::{peak_heap_bytes_on_this_thread, reset_heap_peak_on_this_thread, retained_heap_bytes_on_this_thread};
use semio_framework_trace_memory_testing::observe_backing;
use semio_framework_value_testing_allocator as _;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::Instant;

type Blobs = BTreeMap<TileHash, Vec<u8>>;

const CACHE: usize = 4 * 1024 * 1024;

#[derive(Default)]
struct Shelf {
    blobs: Blobs,
    hidden: BTreeSet<TileHash>,
}

impl BlobHost for Shelf {
    fn load(&mut self, hash: &TileHash) -> Option<Vec<u8>> {
        self.blobs.get(hash).filter(|_| !self.hidden.contains(hash)).cloned()
    }
    fn store(&mut self, hash: TileHash, bytes: Vec<u8>) {
        self.blobs.entry(hash).or_insert(bytes);
    }
}

fn fixture() -> Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("fixture")
}

fn number(value: &Value) -> u32 {
    u32::try_from(value.as_u64().expect("number")).expect("u32")
}

fn byte(value: &Value) -> u8 {
    u8::try_from(number(value)).expect("byte")
}

fn color(value: &Value) -> [u8; 4] {
    std::array::from_fn(|channel| byte(&value[channel]))
}

fn hex(bytes: [u8; 32]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn operation(value: &Value) -> PixelOperation {
    let float = |name: &str| value[name].as_f64().expect("float");
    let points = || value["points"].as_array().expect("points").iter().map(|point| [point[0].as_f64().expect("x"), point[1].as_f64().expect("y")]).collect();
    match value["kind"].as_str().expect("kind") {
        "fill" => PixelOperation::Fill(color(&value["color"])),
        "alphaFill" => PixelOperation::AlphaFill { alpha: byte(&value["alpha"]), opacity: float("opacity") },
        "stroke" => PixelOperation::Stroke(PixelBrush { pen: None, points: points(), size: float("size"), opacity: float("opacity"), hardness: float("hardness"), color: color(&value["color"]), erase: value["erase"].as_bool().expect("erase") }),
        "alphaStroke" => PixelOperation::AlphaStroke(PixelAlphaBrush { pen: None, points: points(), size: float("size"), opacity: float("opacity"), hardness: float("hardness"), alpha: byte(&value["alpha"]) }),
        "blur" => PixelOperation::Blur(byte(&value["value"])),
        "sharpen" => PixelOperation::Sharpen(float("value")),
        "brightness" => PixelOperation::Brightness(float("value")),
        "invert" => PixelOperation::Invert,
        "rotateClockwise" => PixelOperation::RotateClockwise,
        "rotateCounterclockwise" => PixelOperation::RotateCounterclockwise,
        "flipHorizontal" => PixelOperation::FlipHorizontal,
        "flipVertical" => PixelOperation::FlipVertical,
        "crop" => PixelOperation::Crop { x: number(&value["x"]), y: number(&value["y"]), width: number(&value["width"]), height: number(&value["height"]) },
        other => panic!("unknown operation {other}"),
    }
}

fn intent(step: &Value) -> Intent {
    let operation = operation(&step["operation"]);
    match step.get("flood") {
        Some(flood) => Intent::flood(number(&flood["x"]), number(&flood["y"]), byte(&flood["tolerance"]), operation),
        None => Intent::operation(operation),
    }
}

fn encode(image: &RasterImage, blobs: &mut Blobs) -> TiledImageRef {
    let mut job = EncodeJob::new(image.width, image.height).expect("extent");
    job.step(&image.pixels, blobs, usize::MAX).expect("pixels");
    job.result().expect("done")
}

fn base(shelf: &mut Shelf) -> LayerImage {
    let base = &fixture()["base"];
    let (width, height) = (number(&base["width"]), number(&base["height"]));
    let mut image = RasterImage { width, height, pixels: color(&base["background"]).repeat((width * height) as usize) };
    for fill in base["fills"].as_array().expect("fills") {
        for y in number(&fill["y"])..number(&fill["y"]) + number(&fill["height"]) {
            for x in number(&fill["x"])..number(&fill["x"]) + number(&fill["width"]) {
                let at = ((y * width + x) * 4) as usize;
                image.pixels[at..at + 4].copy_from_slice(&color(&fill["color"]));
            }
        }
    }
    LayerImage::Stored(encode(&image, &mut shelf.blobs))
}

fn chain(shelf: &mut Shelf) -> Vec<LayerImage> {
    let mut image = base(shelf);
    fixture()["steps"]
        .as_array()
        .expect("steps")
        .iter()
        .map(|step| {
            image = image.edit(intent(step), None).expect("intent");
            image.clone()
        })
        .collect()
}

fn finish(materializer: &mut Materializer, job: &mut Job, host: &mut dyn BlobHost) -> TiledImageRef {
    loop {
        match materializer.step(job, host, 7).expect("step") {
            Status::Running => {}
            Status::Pending(hash) => panic!("pending {}", hex(hash)),
            Status::Done(image) => return image,
        }
    }
}

fn materialize(materializer: &mut Materializer, image: &LayerImage, host: &mut dyn BlobHost) -> TiledImageRef {
    let mut job = materializer.start(image, false).expect("job");
    let result = finish(materializer, &mut job, host);
    assert_eq!(job.progress().completed, job.progress().total);
    result
}

fn read(shelf: &Shelf, image: TiledImageRef, rect: Rect) -> Vec<u8> {
    let mut pixels = vec![0; (rect.width * rect.height) as usize * 4];
    ReadJob::new(image, rect).expect("region").step(&mut pixels, &shelf.blobs, usize::MAX).expect("tiles");
    pixels
}

fn whole(shelf: &Shelf, image: TiledImageRef) -> Vec<u8> {
    read(shelf, image, Rect { x: 0, y: 0, width: image.width, height: image.height })
}

#[test]
fn the_fixture_chain_has_the_same_ids_and_roots_with_an_empty_and_a_full_cache() {
    let mut shelf = Shelf::default();
    let chain = chain(&mut shelf);
    let expected = fixture()["expected"].clone();
    let mut warm = Materializer::new(CACHE);
    for (image, expected) in chain.iter().zip(expected.as_array().expect("expected")) {
        assert_eq!(hex(image.id()), expected["id"].as_str().expect("id"));
        assert_eq!(image.extent(), (number(&expected["width"]), number(&expected["height"])));
        for materializer in [&mut Materializer::new(CACHE), &mut warm] {
            assert_eq!(hex(materialize(materializer, image, &mut shelf).root), expected["root"].as_str().expect("root"));
        }
        assert_eq!(warm.known(image), Some(materialize(&mut warm, image, &mut shelf)));
    }
}

#[test]
fn cancel_at_every_step_then_resume_gives_the_same_root() {
    let mut shelf = Shelf::default();
    let image = chain(&mut shelf).pop().expect("chain");
    let expected = materialize(&mut Materializer::new(CACHE), &image, &mut shelf);
    for units in 0.. {
        let mut materializer = Materializer::new(CACHE);
        let mut job = materializer.start(&image, false).expect("job");
        let mut before = 0;
        for _ in 0..units {
            materializer.step(&mut job, &mut shelf, 1).expect("step");
            assert!(job.progress().completed >= before && job.progress().completed <= job.progress().total);
            before = job.progress().completed;
        }
        let done = job.progress().done;
        drop(job);
        assert_eq!(materialize(&mut materializer, &image, &mut shelf), expected, "cancelled after {units} steps");
        if done {
            break;
        }
    }
}

#[test]
fn a_blob_that_never_arrives_leaves_the_job_pending_until_it_does() {
    let mut shelf = Shelf::default();
    let images = chain(&mut shelf);
    let image = images.last().expect("chain");
    let expected = materialize(&mut Materializer::new(CACHE), image, &mut shelf);
    let mut fresh = Shelf::default();
    let stored = base(&mut fresh).stored().expect("stored");
    let hidden = *fresh.blobs.keys().find(|hash| **hash != stored.root).expect("tile or node");
    fresh.hidden.insert(hidden);
    let mut materializer = Materializer::new(CACHE);
    let mut job = materializer.start(image, false).expect("job");
    for _ in 0..3 {
        let status = loop {
            let status = materializer.step(&mut job, &mut fresh, 1).expect("step");
            if status != Status::Running {
                break status;
            }
        };
        assert_eq!(status, Status::Pending(hidden));
    }
    let stuck = job.progress();
    assert!(!stuck.done && stuck.completed < stuck.total);
    fresh.hidden.clear();
    assert_eq!(finish(&mut materializer, &mut job, &mut fresh), expected);
}

#[test]
fn tiled_strokes_and_flood_fills_equal_the_whole_image_kernels() {
    let mut state = 7_u32;
    let mut noise = move || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        state >> 24
    };
    let (width, height) = (420_u32, 310_u32);
    let pixels = (0..width * height).flat_map(|_| if noise() < 150 { [10, 10, 10, 255] } else { [200, 0, 0, 255] }).collect();
    let image = RasterImage { width, height, pixels };
    let mut shelf = Shelf::default();
    let stored = LayerImage::Stored(encode(&image, &mut shelf.blobs));
    for (x, y) in [(0, 0), (210, 150), (419, 309), (128, 128)] {
        let paint = PixelOperation::Fill([0, 255, 0, 255]);
        let mut expected = image.clone();
        let mask = flood_selection(&image, x, y, 5, None).expect("flood");
        fill_in_place(&mut expected, &paint, &mask).expect("fill");
        let value = stored.edit(Intent::flood(x, y, 5, paint), None).expect("intent");
        let result = materialize(&mut Materializer::new(CACHE), &value, &mut shelf);
        assert_eq!(whole(&shelf, result), expected.pixels, "seed {x} {y}");
    }
    let stroke = PixelOperation::Stroke(PixelBrush { pen: None, points: vec![[3.5, 7.25], [401.0, 290.5], [30.0, 280.0]], size: 41.0, opacity: 0.7, hardness: 0.3, color: [0, 40, 255, 200], erase: false });
    let mut job = PixelEditJob::new(image, stroke.clone(), None).expect("job");
    while !job.advance(65_536).expect("advance").done {}
    let value = stored.edit(Intent::operation(stroke), None).expect("intent");
    let result = materialize(&mut Materializer::new(CACHE), &value, &mut shelf);
    assert_eq!(whole(&shelf, result), job.into_result().expect("result").pixels);
}

#[test]
fn a_witness_is_the_value_and_the_next_edit_collapses_concurrent_ones() {
    let mut shelf = Shelf::default();
    let start = base(&mut shelf);
    let steps = fixture()["steps"].clone();
    let (first, second, third) = (intent(&steps[1]), intent(&steps[2]), intent(&steps[5]));
    let mut author = Materializer::new(CACHE);
    let mut witnessed = |input: &LayerImage, intent: &Intent, shelf: &mut Shelf| {
        let value = input.edit(intent.clone(), None).expect("intent");
        Witness { input: input.id(), result: materialize(&mut author, &value, shelf) }
    };
    let from_first = witnessed(&start, &first, &mut shelf);
    let from_second = witnessed(&start, &second, &mut shelf);
    let after_first = start.edit(first.clone(), Some(from_first)).expect("first");
    assert_eq!(after_first, LayerImage::Stored(from_first.result));
    let both = after_first.edit(second.clone(), Some(from_second)).expect("second");
    assert!(both.stored().is_none(), "the concurrent witness does not fit");
    let next = witnessed(&both, &third, &mut shelf);
    assert_eq!(both.edit(third.clone(), Some(next)).expect("third"), LayerImage::Stored(next.result));
    let merged = witnessed(&after_first, &second, &mut shelf);
    assert_ne!(merged.result, from_second.result, "both strokes are kept");
    assert_eq!(materialize(&mut Materializer::new(CACHE), &both, &mut shelf), merged.result);
}

#[test]
fn a_witness_that_disagrees_with_a_recomputation_is_reported_and_stays_the_value() {
    let mut shelf = Shelf::default();
    let start = base(&mut shelf);
    let stored = start.stored().expect("stored");
    let steps = fixture()["steps"].clone();
    let computed = materialize(&mut Materializer::new(CACHE), &start.edit(intent(&steps[1]), None).expect("intent"), &mut shelf);
    let wrong = Witness { input: stored.root, result: stored };
    let value = Derived { witness: Some(wrong), ..match start.edit(intent(&steps[1]), None).expect("intent") {
        LayerImage::Derived(node) => (*node).clone(),
        LayerImage::Stored(_) => unreachable!("no witness"),
    } };
    let value = LayerImage::Derived(Arc::new(value));
    let mut materializer = Materializer::new(CACHE);
    assert_eq!(materialize(&mut materializer, &value, &mut shelf), stored);
    let mut job = materializer.start(&value, true).expect("job");
    assert_eq!(finish(&mut materializer, &mut job, &mut shelf), stored);
    assert_eq!(job.mismatches(), [Mismatch { id: value.id(), recorded: stored, computed }]);
}

/// 🧵️ The runs of equal non-zero coverage of a whole-image selection; runs cross row ends.
fn spans(dense: &[u8]) -> Arc<[Span]> {
    let mut runs: Vec<Span> = Vec::new();
    for (at, coverage) in dense.iter().enumerate().filter(|(_, coverage)| **coverage > 0) {
        match runs.last_mut() {
            Some(run) if run.coverage == *coverage && (run.start + run.length) as usize == at => run.length += 1,
            _ => runs.push(Span { start: at as u32, length: 1, coverage: *coverage }),
        }
    }
    runs.into()
}

fn masked(width: u32, height: u32, runs: Arc<[Span]>, host: &mut dyn BlobHost) -> Selection {
    let mut job = MaskJob::new(width, height, runs).expect("mask");
    loop {
        if let Some(mask) = job.step(host, 3).expect("mask") {
            assert_eq!(job.progress().completed, job.progress().total);
            return Selection::Mask(mask);
        }
    }
}

fn whole_image(image: &RasterImage, intent: &Intent, dense: &[u8]) -> Vec<u8> {
    match &intent.action {
        Action::Operation(operation) => {
            let mut job = PixelEditJob::new(image.clone(), operation.clone(), Some(dense.to_vec())).expect("job");
            while !job.advance(65_536).expect("advance").done {}
            job.into_result().expect("result").pixels
        }
        Action::Flood { x, y, tolerance, operation } => {
            let mask = flood_selection(image, *x, *y, *tolerance, Some(dense)).expect("flood");
            let mut filled = image.clone();
            fill_in_place(&mut filled, operation, &mask).expect("fill");
            filled.pixels
        }
        _ => panic!("an operation or a flood"),
    }
}

#[test]
fn selected_paint_fills_and_filters_equal_the_whole_image_kernels() {
    let mut state = 11_u32;
    let mut noise = move || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        state >> 24
    };
    let (width, height) = (420_u32, 310_u32);
    let pixels = (0..width * height).flat_map(|_| if noise() < 150 { [10, 10, 10, 255] } else { [200, 40, 0, 180] }).collect();
    let image = RasterImage { width, height, pixels };
    let mut shelf = Shelf::default();
    let stored = LayerImage::Stored(encode(&image, &mut shelf.blobs));
    let dense = |coverage: &dyn Fn(u32, u32) -> u8| -> Vec<u8> { (0..width * height).map(|at| coverage(at % width, at / width)).collect() };
    let soft_disc = dense(&|x, y| (((150.0 - (f64::from(x) - 200.0).hypot(f64::from(y) - 150.0)) / 40.0).clamp(0.0, 1.0) * 255.0).round() as u8);
    let soft_band = dense(&|x, y| if !(100..150).contains(&y) { 0 } else if (120..140).contains(&x) || (260..300).contains(&x) { 64 } else if (140..260).contains(&x) { 255 } else { 0 });
    let selections = [soft_disc, soft_band, dense(&|_, _| 0), dense(&|_, _| 255), dense(&|_, _| 100), dense(&|x, y| u8::from((y * width + x).wrapping_sub(127 * width + 400) < 1000) * 200)];
    let brush = PixelBrush { pen: None, points: vec![[3.5, 7.25], [401.0, 290.5], [30.0, 280.0]], size: 61.0, opacity: 0.7, hardness: 0.3, color: [0, 40, 255, 200], erase: false };
    let intents = [
        Intent::operation(PixelOperation::Stroke(brush.clone())),
        Intent::operation(PixelOperation::Stroke(PixelBrush { erase: true, ..brush.clone() })),
        Intent::operation(PixelOperation::AlphaStroke(PixelAlphaBrush { pen: None, points: brush.points.clone(), size: 61.0, opacity: 0.6, hardness: 0.5, alpha: 12 })),
        Intent::operation(PixelOperation::Fill([0, 255, 0, 128])),
        Intent::operation(PixelOperation::AlphaFill { alpha: 40, opacity: 0.8 }),
        Intent::operation(PixelOperation::Invert),
        Intent::operation(PixelOperation::Grayscale),
        Intent::operation(PixelOperation::Clear),
        Intent::operation(PixelOperation::Brightness(0.2)),
        Intent::operation(PixelOperation::Contrast(0.4)),
        Intent::operation(PixelOperation::Threshold(90.0)),
        Intent::operation(PixelOperation::Posterize(3)),
        Intent::operation(PixelOperation::Blur(3)),
        Intent::operation(PixelOperation::Sharpen(1.0)),
        Intent::flood(210, 125, 5, PixelOperation::Fill([0, 255, 0, 255])),
        Intent::flood(0, 0, 255, PixelOperation::AlphaFill { alpha: 0, opacity: 1.0 }),
    ];
    let mut masks = 0;
    for (number, coverage) in selections.iter().enumerate() {
        let runs = spans(coverage);
        let mut forms = vec![masked(width, height, runs.clone(), &mut shelf)];
        if runs.len() <= MAXIMUM_INLINE_SPANS {
            forms.push(Selection::Spans(runs));
        } else {
            masks += 1;
            assert!(stored.edit(Intent::operation(PixelOperation::Invert).within(Selection::Spans(runs)), None).is_err(), "too many spans for an edit");
        }
        for intent in &intents {
            let expected = whole_image(&image, intent, coverage);
            let mut ids = BTreeSet::new();
            for form in &forms {
                let value = stored.edit(intent.clone().within(form.clone()), None).expect("intent");
                ids.insert(value.id());
                let result = materialize(&mut Materializer::new(CACHE), &value, &mut shelf);
                assert_eq!(whole(&shelf, result), expected, "selection {number} {intent:?}");
            }
            assert_eq!(ids.len(), forms.len(), "spans and mask are different recorded edits");
        }
    }
    assert!(masks > 0, "one selection needs a mask");
}

#[test]
fn a_selection_outside_the_image_or_on_geometry_is_refused_and_a_missing_mask_is_waited_for() {
    let mut shelf = Shelf::default();
    let start = base(&mut shelf);
    let (width, height) = start.extent();
    let invert = Intent::operation(PixelOperation::Invert);
    let run = |start: u32, length: u32| Span { start, length, coverage: 255 };
    let within = |runs: Vec<Span>| start.edit(invert.clone().within(Selection::Spans(runs.into())), None);
    assert!(within(vec![run(width * height - 1, 1)]).is_ok());
    for outside in [vec![run(width * height - 1, 2)], vec![run(width * height, 1)], vec![run(u32::MAX, u32::MAX)], vec![run(10, 5), run(12, 1)]] {
        assert!(matches!(within(outside), Err(MaterializeError::Pixels(_))));
    }
    assert!(matches!(MaskJob::new(width, height, vec![run(width * height, 1)].into()), Err(MaterializeError::Pixels(_))));
    let whole_canvas: Arc<[Span]> = vec![run(0, width * height)].into();
    let smaller = masked(width, height - 1, vec![run(0, width)].into(), &mut shelf);
    assert!(matches!(start.edit(invert.clone().within(smaller), None), Err(MaterializeError::Pixels(_))));
    for geometry in [PixelOperation::RotateClockwise, PixelOperation::FlipVertical, PixelOperation::Crop { x: 0, y: 0, width: 1, height: 1 }] {
        assert!(matches!(start.edit(Intent::operation(geometry).within(Selection::Spans(whole_canvas.clone())), None), Err(MaterializeError::Pixels(_))));
    }
    let nothing = start.edit(invert.clone().within(Selection::Spans(Vec::new().into())), None).expect("empty");
    assert_eq!(materialize(&mut Materializer::new(CACHE), &nothing, &mut shelf), start.stored().expect("stored"));
    let mask = masked(width, height, whole_canvas, &mut shelf);
    let Selection::Mask(image) = mask.clone() else { unreachable!("masked") };
    let value = start.edit(invert.within(mask), None).expect("intent");
    shelf.hidden.insert(image.root);
    let mut materializer = Materializer::new(CACHE);
    let mut job = materializer.start(&value, false).expect("job");
    assert_eq!(materializer.step(&mut job, &mut shelf, usize::MAX).expect("step"), Status::Pending(image.root));
    shelf.hidden.clear();
    finish(&mut materializer, &mut job, &mut shelf);
}

#[test]
fn the_selected_fixture_edits_have_the_expected_ids_and_roots() {
    let mut shelf = Shelf::default();
    let mut image = base(&mut shelf);
    let fixture = fixture();
    for (step, expected) in fixture["selected"].as_array().expect("selected").iter().zip(fixture["expectedSelected"].as_array().expect("expected")) {
        let (width, height) = image.extent();
        let runs: Arc<[Span]> = step["selection"].as_array().expect("selection").iter().map(|run| Span { start: number(&run[0]), length: number(&run[1]), coverage: byte(&run[2]) }).collect();
        let selection = if step["mask"] == true { masked(width, height, runs, &mut shelf) } else { Selection::Spans(runs) };
        image = image.edit(intent(step).within(selection), None).expect("intent");
        assert_eq!(hex(image.id()), expected["id"].as_str().expect("id"));
        assert_eq!(hex(materialize(&mut Materializer::new(CACHE), &image, &mut shelf).root), expected["root"].as_str().expect("root"));
    }
}

#[test]
fn each_kind_of_edit_prints_its_time() {
    let side: u32 = if cfg!(debug_assertions) { 1024 } else { 4096 };
    let pixels = (0..side * side).flat_map(|at| {
        let (x, y) = (at % side, at / side);
        [(x / 7) as u8, (y / 5) as u8, ((x + y) / 11) as u8, 255]
    }).collect();
    let mut shelf = Shelf::default();
    let base = LayerImage::Stored(encode(&RasterImage { width: side, height: side, pixels }, &mut shelf.blobs));
    let far = f64::from(side - 1);
    let brush = PixelBrush { pen: None, points: vec![[0.0, 0.0], [far, far]], size: 40.0, opacity: 0.8, hardness: 0.5, color: [255, 0, 0, 255], erase: false };
    let dab = PixelBrush { points: vec![[300.0, 300.0], [320.0, 310.0]], ..brush.clone() };
    let band: Arc<[Span]> = (side / 4..side / 4 + 400).map(|row| Span { start: row * side + side / 4, length: side / 2, coverage: 200 }).collect();
    let started = Instant::now();
    let mask = masked(side, side, (0..side).map(|row| Span { start: row * side, length: side / 2 + row % 64, coverage: 160 }).collect(), &mut shelf);
    println!("TIMING materialize {side}x{side} selection mask encode={:?}", started.elapsed());
    let fill = || PixelOperation::Fill([0, 255, 0, 255]);
    let kinds = [
        ("dab", Intent::operation(PixelOperation::Stroke(dab.clone()))),
        ("diagonal stroke", Intent::operation(PixelOperation::Stroke(brush.clone()))),
        ("eraser stroke", Intent::operation(PixelOperation::Stroke(PixelBrush { erase: true, ..brush.clone() }))),
        ("selected stroke spans", Intent::operation(PixelOperation::Stroke(brush.clone())).within(Selection::Spans(band.clone()))),
        ("selected stroke mask", Intent::operation(PixelOperation::Stroke(brush)).within(mask.clone())),
        ("fill whole", Intent::operation(fill())),
        ("selected fill spans", Intent::operation(fill()).within(Selection::Spans(band.clone()))),
        ("selected fill mask", Intent::operation(fill()).within(mask.clone())),
        ("flood fill", Intent::flood(0, 0, 255, fill())),
        ("selected flood fill mask", Intent::flood(0, 0, 255, fill()).within(mask.clone())),
        ("invert", Intent::operation(PixelOperation::Invert)),
        ("selected invert spans", Intent::operation(PixelOperation::Invert).within(Selection::Spans(band))),
        ("brightness", Intent::operation(PixelOperation::Brightness(0.1))),
        ("contrast", Intent::operation(PixelOperation::Contrast(0.3))),
        ("blur 1", Intent::operation(PixelOperation::Blur(1))),
        ("blur 4", Intent::operation(PixelOperation::Blur(4))),
        ("blur 16", Intent::operation(PixelOperation::Blur(16))),
        ("selected blur 4 mask", Intent::operation(PixelOperation::Blur(4)).within(mask)),
        ("sharpen", Intent::operation(PixelOperation::Sharpen(1.0))),
        ("crop half", Intent::operation(PixelOperation::Crop { x: 17, y: 17, width: side / 2, height: side / 2 })),
        ("rotate", Intent::operation(PixelOperation::RotateClockwise)),
        ("flip", Intent::operation(PixelOperation::FlipHorizontal)),
    ];
    for (name, intent) in kinds {
        let value = base.edit(intent, None).expect("intent");
        let started = Instant::now();
        materialize(&mut Materializer::new(CACHE), &value, &mut shelf);
        println!("TIMING materialize {side}x{side} {name}={:?}", started.elapsed());
    }
}

const LAYERS: u32 = 11;
const WIDTH: u32 = 8192;
const HEIGHT: u32 = 6144;
const PATTERNS: u32 = 64;
const PLAIN: [u8; 4] = [10, 20, 30, 255];

fn pattern_of(column: u32, row: u32) -> u32 {
    (column * 7 + row * 13) % PATTERNS
}

fn pattern(layer: u32, index: u32) -> Vec<u8> {
    let mut tile = PLAIN.repeat(128 * 128);
    for y in 20 + index % 8..60 {
        for x in 30..90 + index % 16 {
            let at = ((y * 128 + x) * 4) as usize;
            tile[at..at + 4].copy_from_slice(&[200, (index * 3) as u8, (layer * 20) as u8, 255]);
        }
    }
    tile
}

/// 🏭️ A document whose pattern tiles exist only while somebody asks for them.
#[derive(Default)]
struct Generated {
    kept: Blobs,
    kept_bytes: usize,
    patterns: BTreeMap<TileHash, (u32, u32)>,
    touched: BTreeSet<u32>,
    withheld: Option<u32>,
}

impl BlobHost for Generated {
    fn load(&mut self, hash: &TileHash) -> Option<Vec<u8>> {
        if let Some(bytes) = self.kept.get(hash) {
            return Some(bytes.clone());
        }
        let &(layer, index) = self.patterns.get(hash)?;
        if self.withheld == Some(layer) {
            return None;
        }
        self.touched.insert(layer);
        Some(pattern(layer, index))
    }
    fn store(&mut self, hash: TileHash, bytes: Vec<u8>) {
        if !self.patterns.contains_key(&hash) && !self.kept.contains_key(&hash) {
            self.kept_bytes += bytes.len();
            self.kept.insert(hash, bytes);
        }
    }
}

impl Generated {
    fn file(&mut self, bytes: Vec<u8>) -> TileHash {
        let hash = *semio_framework_hash::hash(&bytes).as_bytes();
        self.store(hash, bytes);
        hash
    }

    /// 🌲️ The root of one layer, written by the format's own rules without any tile being held.
    fn layer(&mut self, layer: u32) -> LayerImage {
        let hashes: Vec<TileHash> = (0..PATTERNS)
            .map(|index| {
                let hash = *semio_framework_hash::hash(&pattern(layer, index)).as_bytes();
                self.patterns.insert(hash, (layer, index));
                hash
            })
            .collect();
        let mut root = b"SMTR\x01".to_vec();
        root.extend_from_slice(&WIDTH.to_le_bytes());
        root.extend_from_slice(&HEIGHT.to_le_bytes());
        root.push(1);
        for top in (0..HEIGHT / 128).step_by(16) {
            for left in (0..WIDTH / 128).step_by(16) {
                let mut node = b"SMTN\x01".to_vec();
                for row in top..top + 16 {
                    for column in left..left + 16 {
                        node.push(2);
                        node.extend_from_slice(&hashes[pattern_of(column, row) as usize]);
                    }
                }
                let node = self.file(node);
                root.push(2);
                root.extend_from_slice(&node);
            }
        }
        LayerImage::Stored(TiledImageRef { width: WIDTH, height: HEIGHT, root: self.file(root) })
    }

    fn tile(&mut self, image: TiledImageRef, column: u32, row: u32) -> Vec<u8> {
        let rect = Rect { x: column * 128, y: row * 128, width: 128, height: 128 };
        let mut pixels = vec![0; 128 * 128 * 4];
        let mut blobs = Blobs::new();
        loop {
            match ReadJob::new(image, rect).expect("region").step(&mut pixels, &blobs, usize::MAX) {
                Ok(_) => return pixels,
                Err(TileError::MissingBlob(hash)) => {
                    let bytes = self.load(&hash).expect("blob");
                    blobs.put(hash, bytes);
                }
                Err(error) => panic!("{error:?}"),
            }
        }
    }
}

struct Meter {
    live: i64,
    peak: i64,
}

impl Meter {
    /// 📏️ Steps one unit and adds what it allocated; the host's kept blobs stand for the disk and are not counted.
    fn step(&mut self, materializer: &mut Materializer, job: &mut Job, host: &mut Generated) -> Status {
        let disk = host.kept_bytes;
        let (status, requested, released) = observe_backing(|| materializer.step(job, host, 1).expect("step"));
        self.peak = self.peak.max(self.live + requested as i64 - (host.kept_bytes - disk) as i64);
        self.live += requested as i64 - released as i64 - (host.kept_bytes - disk) as i64;
        status
    }

    /// 🎭️ Encodes a selection mask under the same meter.
    fn mask(&mut self, job: &mut MaskJob, host: &mut Generated) -> TiledImageRef {
        loop {
            let disk = host.kept_bytes;
            let (mask, requested, released) = observe_backing(|| job.step(host, 1).expect("mask"));
            self.peak = self.peak.max(self.live + requested as i64 - (host.kept_bytes - disk) as i64);
            self.live += requested as i64 - released as i64 - (host.kept_bytes - disk) as i64;
            if let Some(mask) = mask {
                return mask;
            }
        }
    }

    fn finish(&mut self, materializer: &mut Materializer, job: &mut Job, host: &mut Generated) -> TiledImageRef {
        loop {
            if let Status::Done(image) = self.step(materializer, job, host) {
                return image;
            }
        }
    }
}

#[test]
fn a_two_gibibyte_document_materializes_under_its_memory_ceiling() {
    const CEILING: i64 = 24 * 1024 * 1024;
    let mut host = Generated::default();
    let layers: Vec<LayerImage> = (0..LAYERS).map(|layer| host.layer(layer)).collect();
    assert!(u64::from(LAYERS) * u64::from(WIDTH) * u64::from(HEIGHT) * 4 >= 2 << 30);
    let stroke = |y: f64, color: [u8; 4]| Intent::operation(PixelOperation::Stroke(PixelBrush { pen: None, points: vec![[0.0, y], [8191.0, y]], size: 40.0, opacity: 0.8, hardness: 0.5, color, erase: false }));
    let painted = [(100.0, [255, 0, 0, 255]), (3000.0, [0, 255, 0, 255]), (3010.0, [0, 0, 255, 128]), (6100.0, [9, 9, 9, 255])].into_iter().fold(layers[0].clone(), |image, (y, color)| image.edit(stroke(y, color), None).expect("paint"));
    let fill = [250, 250, 0, 255];
    let flooded = layers[1].edit(Intent::flood(0, 0, 0, PixelOperation::Fill(fill)), None).expect("fill");
    let filtered = layers[2].edit(Intent::operation(PixelOperation::Invert), None).expect("filter");
    let cropped = layers[3].edit(Intent::operation(PixelOperation::Crop { x: 64, y: 64, width: 640, height: 640 }), None).expect("crop");
    let blurred = cropped.edit(Intent::operation(PixelOperation::Blur(4)), None).expect("blur");
    let rotated = layers[4].edit(Intent::operation(PixelOperation::RotateClockwise), None).expect("rotate");
    assert_eq!(rotated.extent(), (HEIGHT, WIDTH));
    let mut materializer = Materializer::new(CACHE);
    let mut meter = Meter { live: 0, peak: 0 };
    let row = |y: u32, x: u32, length: u32, coverage: u8| Span { start: y * WIDTH + x, length, coverage };
    let paint_spans: Arc<[Span]> = (90..110).map(|y| row(y, 0, WIDTH, 128)).collect();
    let fill_spans: Arc<[Span]> = (0..HEIGHT).flat_map(|y| [row(y, 0, 4096, 255), row(y, 4096, 100, 128)]).collect();
    let filter_spans: Arc<[Span]> = (200..210).map(|y| row(y, 300, 300, 77)).collect();
    let mut encoding = MaskJob::new(WIDTH, HEIGHT, fill_spans).expect("mask");
    let fill_mask = Selection::Mask(meter.mask(&mut encoding, &mut host));
    let selected_paint = layers[5].edit(stroke(100.0, [255, 0, 0, 255]).within(Selection::Spans(paint_spans)), None).expect("selected paint");
    let selected_fill = layers[6].edit(Intent::operation(PixelOperation::Fill(fill)).within(fill_mask), None).expect("selected fill");
    let selected_filter = layers[7].edit(Intent::operation(PixelOperation::Invert).within(Selection::Spans(filter_spans)), None).expect("selected filter");
    let results: Vec<TiledImageRef> = [&painted, &flooded, &filtered, &blurred, &rotated, &selected_paint, &selected_fill, &selected_filter]
        .into_iter()
        .map(|image| {
            for stop in [1, 40, 900] {
                let mut job = materializer.start(image, false).expect("job");
                for _ in 0..stop {
                    if job.progress().done {
                        break;
                    }
                    meter.step(&mut materializer, &mut job, &mut host);
                }
                let (_, _, released) = observe_backing(|| drop(job));
                meter.live -= released as i64;
            }
            let mut job = materializer.start(image, false).expect("job");
            if job.progress().done {
                return materializer.known(image).expect("memo");
            }
            let result = meter.finish(&mut materializer, &mut job, &mut host);
            assert_eq!(job.progress().completed, job.progress().total);
            result
        })
        .collect();
    assert!(meter.peak > CACHE as i64 / 2, "the meter saw the work: {}", meter.peak);
    assert!(meter.peak <= CEILING, "peak {} bytes", meter.peak);
    assert!(materializer.cache_peak() <= CACHE);
    assert_eq!(host.touched, BTreeSet::from([0, 1, 2, 3, 4, 5, 6, 7]), "untouched layers are never generated");

    let [painted_result, flooded_result, filtered_result, blurred_result, rotated_result, painted_within, filled_within, filtered_within] = results[..] else { panic!("eight results") };
    let tile_of = |layer: u32, column: u32, row: u32| RasterImage { width: 128, height: 128, pixels: pattern(layer, pattern_of(column, row)) };
    let dense = |coverage: &dyn Fn(u32, u32) -> u8| -> Vec<u8> { (0..128 * 128).map(|at| coverage(at % 128, at / 128)).collect() };
    let expected = whole_image(&tile_of(5, 0, 0), &stroke(100.0, [255, 0, 0, 255]), &dense(&|_, y| if (90..110).contains(&y) { 128 } else { 0 }));
    assert_eq!(host.tile(painted_within, 0, 0), expected);
    assert_ne!(expected, tile_of(5, 0, 0).pixels);
    assert_eq!(host.tile(painted_within, 3, 5), tile_of(5, 3, 5).pixels);
    let paint_fill = Intent::operation(PixelOperation::Fill(fill));
    assert_eq!(host.tile(filled_within, 0, 47), fill.repeat(128 * 128));
    assert_eq!(host.tile(filled_within, 32, 9), whole_image(&tile_of(6, 32, 9), &paint_fill, &dense(&|x, _| if x < 100 { 128 } else { 0 })));
    assert_eq!(host.tile(filled_within, 63, 0), tile_of(6, 63, 0).pixels);
    let expected = whole_image(&tile_of(7, 2, 1), &Intent::operation(PixelOperation::Invert), &dense(&|x, y| if (72..82).contains(&y) && x >= 44 { 77 } else { 0 }));
    assert_eq!(host.tile(filtered_within, 2, 1), expected);
    assert_eq!(host.tile(filtered_within, 5, 10), tile_of(7, 5, 10).pixels);
    assert_ne!(host.tile(painted_result, 5, 23), pattern(0, pattern_of(5, 23)));
    assert_eq!(host.tile(painted_result, 5, 10), pattern(0, pattern_of(5, 10)));
    for (column, row) in [(0, 0), (63, 0), (31, 24), (0, 47), (63, 47)] {
        let expected: Vec<u8> = pattern(1, pattern_of(column, row)).chunks_exact(4).flat_map(|pixel| if pixel == PLAIN { fill } else { [pixel[0], pixel[1], pixel[2], pixel[3]] }).collect();
        assert_eq!(host.tile(flooded_result, column, row), expected, "flood tile {column} {row}");
    }
    let inverted: Vec<u8> = pattern(2, pattern_of(9, 9)).chunks_exact(4).flat_map(|pixel| [255 - pixel[0], 255 - pixel[1], 255 - pixel[2], pixel[3]]).collect();
    assert_eq!(host.tile(filtered_result, 9, 9), inverted);
    assert_eq!((blurred_result.width, blurred_result.height), (640, 640));
    let source = pattern(4, pattern_of(0, 47));
    let turned: Vec<u8> = (0..128 * 128).flat_map(|at| {
        let (x, y) = (at % 128, at / 128);
        let from = ((127 - x) * 128 + y) * 4;
        source[from..from + 4].to_vec()
    }).collect();
    assert_eq!(host.tile(rotated_result, 0, 0), turned);

    let mut late = Materializer::new(CACHE);
    host.withheld = Some(1);
    let mut job = late.start(&flooded, false).expect("job");
    assert!(matches!(late.step(&mut job, &mut host, usize::MAX).expect("step"), Status::Pending(_)));
    host.withheld = None;
    assert_eq!(meter.finish(&mut late, &mut job, &mut host), flooded_result, "an empty cache gives the same root");
}

fn filter(value: &Value) -> Filter {
    match value.as_str().expect("filter") {
        "nearest" => Filter::Nearest,
        "bilinear" => Filter::Bilinear,
        "bicubic" => Filter::Bicubic,
        "lanczos3" => Filter::Lanczos3,
        other => panic!("unknown filter {other}"),
    }
}

fn signed(value: &Value) -> i32 {
    i32::try_from(value.as_i64().expect("integer")).expect("i32")
}

fn pair(value: &Value) -> [i32; 2] {
    [signed(&value[0]), signed(&value[1])]
}

fn effect(value: &Value) -> Effect {
    match value["kind"].as_str().expect("kind") {
        "levels" => Effect::Levels { channel: Channel::Rgb, input_black: byte(&value["inputBlack"]), input_white: byte(&value["inputWhite"]), gamma: number(&value["gamma"]), output_black: byte(&value["outputBlack"]), output_white: byte(&value["outputWhite"]) },
        "noise" => Effect::Noise { seed: number(&value["seed"]), amount: byte(&value["amount"]), distribution: Distribution::Gaussian, monochrome: value["monochrome"].as_bool().expect("monochrome") },
        "gradient" => Effect::Gradient {
            shape: if value["shape"] == "radial" { Shape::Radial } else { Shape::Linear },
            start: pair(&value["start"]),
            end: pair(&value["end"]),
            stops: value["stops"].as_array().expect("stops").iter().map(|stop| GradientStop { at: number(&stop["at"]), color: color(&stop["color"]) }).collect(),
            dither: value["dither"].as_bool().expect("dither"),
            opacity: byte(&value["opacity"]),
        },
        other => panic!("unknown effect {other}"),
    }
}

fn added_intent(step: &Value) -> Intent {
    let size = |value: &Value| (number(&value["width"]), number(&value["height"]), filter(&value["filter"]));
    let matrix = |value: &Value| std::array::from_fn(|at| value["matrix"][at].as_f64().expect("matrix"));
    let action = if let Some(value) = step.get("resize") {
        let (width, height, filter) = size(value);
        Action::Resize { width, height, filter }
    } else if let Some(value) = step.get("transform") {
        let (width, height, filter) = size(value);
        Action::Transform { width, height, matrix: matrix(value), filter }
    } else if let Some(value) = step.get("transformSelection") {
        let (width, height, filter) = size(value);
        Action::TransformSelection { x: signed(&value["x"]), y: signed(&value["y"]), width, height, matrix: matrix(value), filter }
    } else if let Some(value) = step.get("effect") {
        Action::Effect(effect(value))
    } else {
        let (brush, stroke) = (&step["retouch"], &step["stroke"]);
        let range = || match brush["range"].as_str().expect("range") {
            "midtones" => TonalRange::Midtones,
            "all" => TonalRange::All,
            other => panic!("unknown range {other}"),
        };
        let retouch = match brush["kind"].as_str().expect("kind") {
            "clone" => Retouch::Clone { offset: pair(&brush["offset"]) },
            "smudge" => Retouch::Smudge,
            "heal" => Retouch::Heal { offset: pair(&brush["offset"]) },
            "dodge" => Retouch::Dodge { range: range() },
            "burn" => Retouch::Burn { range: range() },
            other => panic!("unknown brush {other}"),
        };
        let points = stroke["points"].as_array().expect("points").iter().map(pair).collect();
        Action::Retouch { retouch, stroke: Stroke { points, size: number(&stroke["size"]), hardness: byte(&stroke["hardness"]), strength: byte(&stroke["strength"]) } }
    };
    let intent = Intent::new(action);
    match step.get("selection") {
        Some(spans) => intent.within(Selection::Spans(spans.as_array().expect("spans").iter().map(|span| Span { start: number(&span[0]), length: number(&span[1]), coverage: byte(&span[2]) }).collect())),
        None => intent,
    }
}

#[test]
fn every_added_edit_of_the_fixture_has_the_expected_id_extent_and_root_after_any_cancel() {
    let mut shelf = Shelf::default();
    let mut image = base(&mut shelf);
    let (steps, expected) = (fixture()["added"].clone(), fixture()["expectedAdded"].clone());
    let (steps, expected) = (steps.as_array().expect("added"), expected.as_array().expect("expected"));
    assert_eq!(steps.len(), expected.len());
    let mut warm = Materializer::new(CACHE);
    for (step, expected) in steps.iter().zip(expected) {
        image = image.edit(added_intent(step), None).expect("intent");
        assert_eq!(hex(image.id()), expected["id"].as_str().expect("id"), "{step}");
        assert_eq!(image.extent(), (number(&expected["width"]), number(&expected["height"])));
        for materializer in [&mut Materializer::new(CACHE), &mut warm] {
            assert_eq!(hex(materialize(materializer, &image, &mut shelf).root), expected["root"].as_str().expect("root"), "{step}");
        }
    }
    let last = warm.known(&image).expect("memo");
    for units in (0..).step_by(7) {
        let mut materializer = Materializer::new(CACHE);
        let mut job = materializer.start(&image, false).expect("job");
        materializer.step(&mut job, &mut shelf, units).expect("step");
        let done = job.progress().done;
        drop(job);
        assert_eq!(materialize(&mut materializer, &image, &mut shelf), last, "cancelled after {units} steps");
        if done {
            break;
        }
    }
}

const LARGE: u32 = 4096;

/// 🔲️ The whole-image result of a new action, by the jobs of the adjust and resample modules.
fn whole_added(image: &RasterImage, action: &Action, dense: Option<&[u8]>) -> RasterImage {
    let extent = (image.width, image.height);
    let all = semio_framework_pixels_tiles::Rect { x: 0, y: 0, width: image.width, height: image.height };
    let cut = |samples: &[u8], channels: usize, x: i32, y: i32, width: u32, height: u32| {
        let mut out = vec![0; width as usize * height as usize * channels];
        for row in 0..height as i32 {
            let (from, to) = ((-x).max(0), (image.width as i32 - x).min(width as i32));
            if y + row >= 0 && y + row < image.height as i32 && to > from {
                let source = ((y + row) as usize * image.width as usize + (x + from) as usize) * channels;
                let target = (row as usize * width as usize + from as usize) * channels;
                let length = (to - from) as usize * channels;
                out[target..target + length].copy_from_slice(&samples[source..source + length]);
            }
        }
        out
    };
    let transformed = |matrix: Matrix, filter: Filter, window: Window, dense: Option<&[u8]>| {
        let mut job = TransformJob::new(extent, matrix, filter, SampleKind::Pixels, window).expect("transform");
        let (source, mask) = job.source_rect().map_or((Vec::new(), Vec::new()), |from| (cut(&image.pixels, 4, from.x, from.y, from.width, from.height), dense.map_or_else(Vec::new, |dense| cut(dense, 1, from.x, from.y, from.width, from.height))));
        let mut output = vec![0; window.width as usize * window.height as usize * 4];
        job.step(&source, &mask, &mut output, usize::MAX).expect("pixels");
        output
    };
    let same = |pixels| RasterImage { width: image.width, height: image.height, pixels };
    match action {
        Action::Resize { width, height, filter } => {
            let mut job = ResizeJob::new(extent, (*width, *height), *filter, Window { x: 0, y: 0, width: *width, height: *height }).expect("resize");
            let mut output = vec![0; *width as usize * *height as usize * 4];
            job.step(&image.pixels, &mut output, usize::MAX).expect("pixels");
            RasterImage { width: *width, height: *height, pixels: output }
        }
        Action::Transform { width, height, matrix, filter } => RasterImage { width: *width, height: *height, pixels: transformed(*matrix, *filter, Window { x: 0, y: 0, width: *width, height: *height }, None) },
        Action::TransformSelection { x, y, width, height, matrix, filter } => {
            let dense = dense.expect("selection");
            let mut floating = transformed(*matrix, *filter, Window { x: *x, y: *y, width: *width, height: *height }, Some(dense));
            drop_floating(&cut(&image.pixels, 4, *x, *y, *width, *height), &cut(dense, 1, *x, *y, *width, *height), &mut floating).expect("drop");
            RasterImage { width: *width, height: *height, pixels: floating }
        }
        Action::Effect(effect) => same(apply_effect(effect, all, image.pixels.clone(), dense.map(<[u8]>::to_vec)).expect("effect")),
        Action::Retouch { retouch: Retouch::Smudge, stroke } => {
            let smudge = SmudgeStroke::new(stroke, extent).expect("smudge");
            let mut pixels = image.pixels.clone();
            for step in 0..smudge.steps() {
                let Some(window) = smudge.window(step) else { continue };
                let (x, y) = (window.x as i32, window.y as i32);
                let mut part = cut(&pixels, 4, x, y, window.width, window.height);
                let selected = dense.map(|dense| cut(dense, 1, x, y, window.width, window.height));
                smudge.apply(step, &mut part, selected.as_deref()).expect("stamp");
                for (row, line) in part.chunks_exact(window.width as usize * 4).enumerate() {
                    let at = ((window.y as usize + row) * image.width as usize + window.x as usize) * 4;
                    pixels[at..at + line.len()].copy_from_slice(line);
                }
            }
            same(pixels)
        }
        Action::Retouch { retouch, stroke } => {
            let source = match retouch {
                Retouch::Clone { offset } | Retouch::Heal { offset } => Some(cut(&image.pixels, 4, offset[0], offset[1], image.width, image.height)),
                _ => None,
            };
            let window = BrushWindow { rect: all, pixels: image.pixels.clone(), source, selection: dense.map(<[u8]>::to_vec) };
            let mut job = BrushJob::new(*retouch, stroke, extent, window).expect("brush");
            while !job.advance(usize::MAX).done {}
            same(job.into_result().expect("done"))
        }
        _ => panic!("not an added action"),
    }
}

/// 💽️ A shelf whose kept bytes stand for the disk, so the meter does not count them.
#[derive(Default)]
struct Disk {
    shelf: Shelf,
    kept: usize,
}

impl BlobHost for Disk {
    fn load(&mut self, hash: &TileHash) -> Option<Vec<u8>> {
        self.shelf.load(hash)
    }
    fn store(&mut self, hash: TileHash, bytes: Vec<u8>) {
        if !self.shelf.blobs.contains_key(&hash) {
            self.kept += bytes.len();
            self.shelf.blobs.insert(hash, bytes);
        }
    }
}

#[test]
fn the_added_edits_of_a_large_layer_equal_their_whole_image_results_under_the_memory_ceiling() {
    const CEILING: i64 = 24 * 1024 * 1024;
    let mut disk = Disk::default();
    let pixels: Vec<u8> = (0..LARGE).flat_map(|y| (0..LARGE).flat_map(move |x| [(x / 7) as u8 ^ (y / 5) as u8, (x / 3 + y / 11) as u8, (y / 13) as u8, if (x / 97 + y / 89) % 9 == 0 { 120 } else { 255 }])).collect();
    let image = RasterImage { width: LARGE, height: LARGE, pixels };
    let layer = LayerImage::Stored(encode(&image, &mut disk.shelf.blobs));
    let rows = |x: u32, y: u32, width: u32, height: u32, coverage: u8| -> Arc<[Span]> { (y..y + height).map(|row| Span { start: row * LARGE + x, length: width, coverage }).collect() };
    let dense = |spans: &[Span]| {
        let mut dense = vec![0; (LARGE * LARGE) as usize];
        spans.iter().for_each(|span| dense[span.start as usize..(span.start + span.length) as usize].fill(span.coverage));
        dense
    };
    let stroke = |points: Vec<[i32; 2]>, size: u32| Stroke { points: points.iter().map(|[x, y]| [x * 16, y * 16]).collect(), size: size * 16, hardness: 128, strength: 200 };
    let (lifted, masked, clipped) = (rows(1000, 900, 500, 500, 255), rows(600, 1900, 3000, 400, 180), rows(100, 2000, 3900, 300, 255));
    let mut encoding = MaskJob::new(LARGE, LARGE, masked.clone()).expect("mask");
    let mask = loop {
        if let Some(mask) = encoding.step(&mut disk, usize::MAX).expect("mask") {
            break mask;
        }
    };
    let (cos, sin) = (0.8660254037844387, 0.5);
    let cases: Vec<(&str, Action, Option<(Selection, Arc<[Span]>)>)> = vec![
        ("resize to 64", Action::Resize { width: 64, height: 64, filter: Filter::Lanczos3 }, None),
        ("resize to 512", Action::Resize { width: 512, height: 512, filter: Filter::Bicubic }, None),
        ("resize to 5000x3000", Action::Resize { width: 5000, height: 3000, filter: Filter::Bilinear }, None),
        ("rotate 30", Action::Transform { width: 4096, height: 4096, matrix: [cos, sin, -sin, cos, 1024.0, -512.0], filter: Filter::Bilinear }, None),
        ("rotate and shrink to a sixteenth", Action::Transform { width: 320, height: 320, matrix: [cos / 16.0, sin / 16.0, -sin / 16.0, cos / 16.0, 100.0, 10.0], filter: Filter::Lanczos3 }, None),
        ("move a selection", Action::TransformSelection { x: -100, y: 0, width: 4196, height: 4096, matrix: [1.0, 0.0, 0.0, 1.0, 700.0, 300.0], filter: Filter::Nearest }, Some((Selection::Spans(lifted.clone()), lifted.clone()))),
        ("hue", Action::Effect(Effect::HueSaturation { hue: 90, saturation: 20, lightness: 0 }), None),
        ("clone", Action::Retouch { retouch: Retouch::Clone { offset: [-300, 200] }, stroke: stroke(vec![[500, 500], [3500, 3000]], 256) }, None),
        ("heal", Action::Retouch { retouch: Retouch::Heal { offset: [-300, 200] }, stroke: stroke(vec![[700, 900], [3300, 2600]], 512) }, None),
        ("dodge", Action::Retouch { retouch: Retouch::Dodge { range: TonalRange::Midtones }, stroke: stroke(vec![[200, 3600], [3800, 3600]], 200) }, None),
        ("smudge", Action::Retouch { retouch: Retouch::Smudge, stroke: stroke(vec![[300, 300], [3700, 800], [500, 2100], [3700, 3700]], 256) }, None),
        ("smudge within a mask", Action::Retouch { retouch: Retouch::Smudge, stroke: stroke(vec![[700, 2000], [3400, 2200]], 512) }, Some((Selection::Mask(mask), masked.clone()))),
        ("smudge within spans", Action::Retouch { retouch: Retouch::Smudge, stroke: stroke(vec![[200, 2100], [3900, 2200]], 128) }, Some((Selection::Spans(clipped.clone()), clipped.clone()))),
    ];
    for (name, action, selection) in cases {
        let dense = selection.as_ref().map(|(_, spans)| dense(spans));
        let expected = whole_added(&image, &action, dense.as_deref());
        let intent = Intent::new(action);
        let intent = match selection {
            Some((selection, _)) => intent.within(selection),
            None => intent,
        };
        let edited = layer.edit(intent, None).expect("edit");
        let mut materializer = Materializer::new(CACHE);
        let (mut live, mut peak, mut units, mut longest) = (0_i64, 0_i64, 0, 0_u128);
        let started = Instant::now();
        let mut job = materializer.start(&edited, false).expect("job");
        let result = loop {
            let (kept, unit) = (disk.kept, Instant::now());
            let before = retained_heap_bytes_on_this_thread();
            reset_heap_peak_on_this_thread();
            let status = materializer.step(&mut job, &mut disk, 1).expect("step");
            longest = longest.max(unit.elapsed().as_micros());
            units += 1;
            peak = peak.max(live + (peak_heap_bytes_on_this_thread() - before) as i64);
            live += (retained_heap_bytes_on_this_thread() - before) as i64 - (disk.kept - kept) as i64;
            if let Status::Done(result) = status {
                break result;
            }
        };
        println!("{name}: {} ms, {units} steps, longest step {longest} us, peak {peak} bytes", started.elapsed().as_millis());
        assert_eq!(job.progress().completed, job.progress().total, "{name}");
        assert_eq!(result, encode(&expected, &mut Blobs::new()), "{name}");
        assert!(peak <= CEILING, "{name}: peak {peak} bytes");
    }
}

/// 🧶️ The points of a generated stroke: `x` runs `span` pixels back and forth while `y` sinks one pixel every 64 points.
fn long_points(value: &Value) -> Vec<[f64; 2]> {
    let (count, x, y, span) = (number(&value["count"]), number(&value["x"]), number(&value["y"]), number(&value["span"]));
    (0..count).map(|at| {
        let along = at % (2 * span);
        [f64::from(x + if along <= span { along } else { 2 * span - along }), f64::from(y) + f64::from(at) / 64.0]
    }).collect()
}

fn with_points(operation: PixelOperation, points: Vec<[f64; 2]>) -> PixelOperation {
    match operation {
        PixelOperation::Stroke(brush) => PixelOperation::Stroke(PixelBrush { points, ..brush }),
        PixelOperation::AlphaStroke(brush) => PixelOperation::AlphaStroke(PixelAlphaBrush { points, ..brush }),
        _ => panic!("a stroke"),
    }
}

/// 🖌️ The stroke of a gap step, its generated points filled in.
fn authored(step: &Value, value: &Value) -> PixelOperation {
    let mut value = value.clone();
    if let Some(long) = step.get("long") {
        value["points"] = long_points(long).iter().map(|point| serde_json::json!(point)).collect();
    }
    operation(&value)
}

fn selection_of(step: &Value) -> Option<Selection> {
    step.get("selection").map(|runs| Selection::Spans(runs.as_array().expect("selection").iter().map(|run| Span { start: number(&run[0]), length: number(&run[1]), coverage: byte(&run[2]) }).collect()))
}

fn pixel_write(value: &Value) -> PixelWrite {
    PixelWrite {
        x: number(&value["x"]),
        y: number(&value["y"]),
        width: number(&value["width"]),
        height: number(&value["height"]),
        runs: value["runs"].as_array().expect("runs").iter().map(|run| Run { start: number(&run["start"]), length: number(&run["length"]) }).collect(),
        samples: value["samples"].as_array().expect("samples").iter().map(byte).collect(),
    }
}

/// 🧩️ The values of the gap chain, the base first, so that step `k` is at `k + 1`; blank layers stay without blobs.
fn gaps(shelf: &mut Shelf) -> Vec<LayerImage> {
    let mut values = vec![base(shelf)];
    for step in fixture()["gaps"].as_array().expect("gaps") {
        let held = |index: &Value| values[usize::try_from(index.as_i64().expect("index") + 1).expect("index")].clone();
        if let Some(blank) = step.get("blank") {
            let (image, _) = blank_image(number(&blank["width"]), number(&blank["height"]), color(&blank["pixel"])).expect("blank");
            values.push(LayerImage::Stored(image));
            continue;
        }
        let action = if step["normaliseMask"] == true {
            Action::NormaliseMask
        } else if let Some(value) = step.get("maskGradient") {
            Action::MaskGradient(effect(value))
        } else if let Some(value) = step.get("write") {
            Action::Write(pixel_write(value))
        } else if let Some(part) = step.get("strokePart") {
            Action::StrokePart { operation: authored(step, &part["operation"]), original: held(&part["original"]) }
        } else if let Some(flood) = step.get("flood") {
            Action::Flood { x: number(&flood["x"]), y: number(&flood["y"]), tolerance: byte(&flood["tolerance"]), operation: operation(&step["operation"]) }
        } else {
            Action::Operation(authored(step, &step["operation"]))
        };
        let intent = Intent { action, selection: selection_of(step) };
        let next = values.last().expect("base").edit(intent, None).expect("intent");
        values.push(next);
    }
    values
}

#[test]
fn split_strokes_mask_edits_writes_and_blank_layers_have_the_expected_ids_and_roots() {
    let mut shelf = Shelf::default();
    let values = gaps(&mut shelf);
    let (steps, expected) = (fixture()["gaps"].clone(), fixture()["expectedGaps"].clone());
    let (steps, expected) = (steps.as_array().expect("gaps"), expected.as_array().expect("expected"));
    assert_eq!(steps.len(), expected.len());
    let mut warm = Materializer::new(CACHE);
    for ((image, step), expected) in values[1..].iter().zip(steps).zip(expected) {
        assert_eq!(hex(image.id()), expected["id"].as_str().expect("id"));
        assert_eq!(image.extent(), (number(&expected["width"]), number(&expected["height"])));
        assert_eq!(hex(materialize(&mut warm, image, &mut shelf).root), expected["root"].as_str().expect("root"));
        if let Some(unsplit) = step.get("unsplit") {
            let original = &values[usize::try_from(unsplit["original"].as_i64().expect("index") + 1).expect("index")];
            let points = unsplit["points"].as_array().expect("points").iter().map(|point| [point[0].as_f64().expect("x"), point[1].as_f64().expect("y")]).collect();
            let operation = with_points(operation(step.get("strokePart").map_or(&step["operation"], |part| &part["operation"])), points);
            let whole_stroke = original.edit(Intent { action: Action::Operation(operation), selection: selection_of(step) }, None).expect("intent");
            assert_eq!(materialize(&mut warm, &whole_stroke, &mut shelf), materialize(&mut warm, image, &mut shelf), "{unsplit}");
        }
    }
}

#[test]
fn a_blank_input_nobody_stored_is_made_again_and_any_other_missing_root_is_waited_for() {
    for pixel in [[0; 4], [255; 4]] {
        let (image, blobs) = blank_image(300, 200, pixel).expect("blank");
        assert_eq!(blobs.len(), 1);
        assert!(blobs.contains_key(&image.root));
        let value = LayerImage::Stored(image).edit(Intent::operation(PixelOperation::Invert), None).expect("intent");
        let mut shelf = Shelf::default();
        let result = materialize(&mut Materializer::new(CACHE), &value, &mut shelf);
        assert_eq!(whole(&shelf, result), [255 - pixel[0], 255 - pixel[1], 255 - pixel[2], pixel[3]].repeat(300 * 200));
    }
    let (image, _) = blank_image(300, 200, [1, 2, 3, 4]).expect("uniform");
    let value = LayerImage::Stored(image).edit(Intent::operation(PixelOperation::Invert), None).expect("intent");
    let mut materializer = Materializer::new(CACHE);
    let mut job = materializer.start(&value, false).expect("job");
    for _ in 0..2 {
        assert_eq!(materializer.step(&mut job, &mut Shelf::default(), usize::MAX).expect("step"), Status::Pending(image.root));
    }
}

fn noise_image(width: u32, height: u32) -> RasterImage {
    let mut state = 23_u32;
    let mut noise = move || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (state >> 24) as u8
    };
    RasterImage { width, height, pixels: (0..width * height * 4).map(|_| noise()).collect() }
}

#[test]
fn a_stroke_of_many_chunks_equals_one_unbroken_sweep_and_can_be_cancelled_between_chunks() {
    let image = noise_image(300, 200);
    let mut shelf = Shelf::default();
    let stored = LayerImage::Stored(encode(&image, &mut shelf.blobs));
    let points = long_points(&serde_json::json!({ "count": 5000, "x": 10, "y": 20, "span": 270 }));
    let brush = PixelBrush { pen: None, points: points.clone(), size: 11.0, opacity: 0.35, hardness: 0.3, color: [0, 40, 255, 200], erase: false };
    let strokes = [
        PixelOperation::Stroke(brush.clone()),
        PixelOperation::Stroke(PixelBrush { erase: true, ..brush.clone() }),
        PixelOperation::AlphaStroke(PixelAlphaBrush { pen: None, points: points.clone(), size: 11.0, opacity: 0.35, hardness: 0.3, alpha: 7 }),
    ];
    for operation in strokes {
        let mut expected = image.clone();
        let bounds = stroke_bounds(&points, 11.0, 300, 200).expect("bounds");
        let mut segments = Vec::with_capacity(points.len());
        StrokeSweep::new(bounds).advance(&mut expected, None, &operation, &|_| 255, &mut segments, usize::MAX, usize::MAX, &mut || false);
        let value = stored.edit(Intent::operation(operation), None).expect("intent");
        let mut materializer = Materializer::new(CACHE);
        let mut job = materializer.start(&value, false).expect("job");
        assert_eq!(job.progress().total, 3 * 3 + 4, "three chunks on three tiles, the block, the root twice");
        materializer.step(&mut job, &mut shelf, 4).expect("step");
        assert!(!job.progress().done);
        drop(job);
        let result = materialize(&mut materializer, &value, &mut shelf);
        assert_eq!(whole(&shelf, result), expected.pixels);
    }
}

#[test]
fn cancel_at_every_step_of_a_split_stroke_then_resume_gives_the_same_root() {
    let mut shelf = Shelf::default();
    let image = gaps(&mut shelf)[14].clone();
    let expected = materialize(&mut Materializer::new(CACHE), &image, &mut shelf);
    for units in 0.. {
        let mut materializer = Materializer::new(CACHE);
        let mut job = materializer.start(&image, false).expect("job");
        for _ in 0..units {
            materializer.step(&mut job, &mut shelf, 1).expect("step");
        }
        let done = job.progress().done;
        drop(job);
        assert_eq!(materialize(&mut materializer, &image, &mut shelf), expected, "cancelled after {units} steps");
        if done {
            break;
        }
    }
}

#[test]
fn the_new_actions_refuse_what_they_cannot_compute() {
    let mut shelf = Shelf::default();
    let start = base(&mut shelf);
    let (width, height) = start.extent();
    let everything = || Selection::Spans(vec![Span { start: 0, length: width, coverage: 255 }].into());
    let write = |x: u32, width: u32, runs: Vec<Run>, samples: usize| Action::Write(PixelWrite { x, y: 0, width, height: 2, runs: runs.into(), samples: vec![0; samples].into() });
    let stroke = PixelOperation::Stroke(PixelBrush { pen: None, points: vec![[1.0, 1.0]], size: 4.0, opacity: 1.0, hardness: 1.0, color: [0; 4], erase: false });
    let long = with_points(stroke.clone(), vec![[1.0, 1.0]; MAXIMUM_PAINT_POINTS + 1]);
    let (small, _) = blank_image(width, height - 1, [0; 4]).expect("blank");
    let refused = [
        Intent::new(Action::NormaliseMask).within(everything()),
        Intent::new(Action::MaskGradient(Effect::Threshold { level: 1 })),
        Intent::new(write(width - 1, 2, Vec::new(), 16)),
        Intent::new(write(0, 2, Vec::new(), 12)),
        Intent::new(write(0, 2, vec![Run { start: 1, length: 1 }, Run { start: 0, length: 1 }], 8)),
        Intent::new(write(0, 2, vec![Run { start: 3, length: 2 }], 8)),
        Intent::new(write(0, 2, Vec::new(), 16)).within(everything()),
        Intent::new(Action::StrokePart { operation: PixelOperation::Invert, original: start.clone() }),
        Intent::new(Action::StrokePart { operation: stroke.clone(), original: LayerImage::Stored(small) }),
        Intent::operation(long),
    ];
    for intent in refused {
        assert!(start.edit(intent.clone(), None).is_err(), "{:?}", intent.selection);
    }
    assert!(start.edit(Intent::new(write(0, 2, vec![Run { start: 3, length: 1 }], 4)), None).is_ok());
}
