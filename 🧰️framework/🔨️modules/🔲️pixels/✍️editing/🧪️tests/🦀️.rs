//! 🧪️ The same JSON cases run against the native pixel implementation and image crate oracle.
use super::*;

#[test]
fn refused_pixel_admission_preserves_the_original_source_operation_and_selection() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/job-storage.json")).unwrap();
    let pixels: Vec<u8> = fixture["pixels"].as_array().unwrap().iter().map(|byte|byte.as_u64().unwrap() as u8).collect();
    let mut source = Some(RasterImage {width:2,height:1,pixels:pixels.clone()});
    let pointer = source.as_ref().unwrap().pixels.as_ptr();
    let mut operation = Some(PixelOperation::Invert);
    let mut selection = Some(vec![255]);
    assert!(PixelEditJob::admit(&mut source,&mut operation,&mut selection).is_err());
    assert_eq!(source.as_ref().unwrap().pixels.as_ptr(),pointer);
    assert_eq!(source.as_ref().unwrap().pixels,pixels);
    assert_eq!(operation,Some(PixelOperation::Invert));
    assert_eq!(selection,Some(vec![255]));
}

#[test]
fn retained_flood_uses_soft_selection_and_stops_at_an_unselected_barrier() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/flood-clipped.json")).unwrap();
    let bytes = |name: &str| fixture[name].as_array().unwrap().iter().map(|byte| byte.as_u64().unwrap() as u8).collect::<Vec<_>>();
    let width = fixture["width"].as_u64().unwrap() as u32;
    let height = fixture["height"].as_u64().unwrap() as u32;
    let source = std::sync::Arc::new(RasterImage { width,height,pixels:bytes("pixel").repeat(width as usize * height as usize) });
    let selection = bytes("selection");
    let mut job = PixelFloodSelectionJob::new(source,0,0,0).unwrap();
    assert_eq!(job.reserve_queue().unwrap(),width as usize * height as usize * 4);
    for turn in 0..100 {
        let progress = job.advance_selected(1,Some(&selection)).unwrap();
        if progress.done { break; }
        assert!(turn < 99);
    }
    assert_eq!(job.result().unwrap(),bytes("coverage"));
}

#[test]
fn a_partial_pixel_job_hands_every_storage_owner_to_explicit_retirement() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/job-storage.json")).unwrap();
    let pixels: Vec<u8> = fixture["pixels"].as_array().unwrap().iter().map(|byte| byte.as_u64().unwrap() as u8).collect();
    let mut job = PixelEditJob::new(RasterImage { width: fixture["width"].as_u64().unwrap() as u32, height: fixture["height"].as_u64().unwrap() as u32, pixels: pixels.clone() }, PixelOperation::Invert, Some(vec![255,255])).unwrap();
    let progress = job.advance(fixture["grant"].as_u64().unwrap() as usize).unwrap();
    assert_eq!(progress.completed, fixture["completed"].as_u64().unwrap() as usize);
    assert!(!progress.done);
    assert!(job.result().is_err());
    let storage = job.into_storage();
    assert_eq!(storage.source.pixels, pixels);
    assert_eq!(storage.output.pixels, fixture["partial"].as_array().unwrap().iter().map(|byte| byte.as_u64().unwrap() as u8).collect::<Vec<_>>());
    assert_eq!(storage.selection, Some(vec![255,255]));
    assert!(storage.points.is_empty());
    assert!(storage.scratch.is_empty());
}
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(crate::text("✍️editing/🧪️tests/🧫️fixtures/🔣️.json")).unwrap()
}

fn bytes(value: &Value) -> Vec<u8> {
    value.as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u8).collect()
}

fn operation(value: &Value) -> PixelOperation {
    let amount = value["value"].as_f64().unwrap_or(0.0);
    match value["kind"].as_str().unwrap() {
        "invert" => PixelOperation::Invert,
        "grayscale" => PixelOperation::Grayscale,
        "blur" => PixelOperation::Blur(amount as u8),
        "sharpen" => PixelOperation::Sharpen(amount),
        "flipHorizontal" => PixelOperation::FlipHorizontal,
        "flipVertical" => PixelOperation::FlipVertical,
        "rotateClockwise" => PixelOperation::RotateClockwise,
        "rotateCounterclockwise" => PixelOperation::RotateCounterclockwise,
        "clear" => PixelOperation::Clear,
        "contrast" => PixelOperation::Contrast(amount),
        "gamma" => PixelOperation::Gamma(amount),
        "threshold" => PixelOperation::Threshold(amount),
        "fill" => PixelOperation::Fill(bytes(&value["color"]).try_into().unwrap()),
        "alphaFill" => PixelOperation::AlphaFill {alpha:value["alpha"].as_u64().unwrap() as u8,opacity:value["opacity"].as_f64().unwrap()},
        "alphaStroke" => PixelOperation::AlphaStroke(PixelAlphaBrush { pen: None,
            points: value["points"].as_array().unwrap().iter().map(|point| [point[0].as_f64().unwrap(),point[1].as_f64().unwrap()]).collect(),
            size:value["size"].as_f64().unwrap(),opacity:value["opacity"].as_f64().unwrap(),hardness:value["hardness"].as_f64().unwrap(),alpha:value["alpha"].as_u64().unwrap() as u8,
        }),
        "stroke" => PixelOperation::Stroke(PixelBrush { pen: None,
            points: value["points"].as_array().unwrap().iter().map(|point| [point[0].as_f64().unwrap(), point[1].as_f64().unwrap()]).collect(),
            size: value["size"].as_f64().unwrap(), opacity: value["opacity"].as_f64().unwrap(), hardness: value["hardness"].as_f64().unwrap(),
            color: bytes(&value["color"]).try_into().unwrap(), erase: value["erase"].as_bool().unwrap(),
        }),
        "crop" => PixelOperation::Crop { x: value["x"].as_u64().unwrap() as u32, y: value["y"].as_u64().unwrap() as u32, width: value["width"].as_u64().unwrap() as u32, height: value["height"].as_u64().unwrap() as u32 },
        other => panic!("unhandled fixture operation {other}"),
    }
}

#[test]
fn pixel_editing_language_neutral_cases() {
    let fixture = fixture();
    for case in fixture["cases"].as_array().unwrap() {
        let image=case.get("image").unwrap_or(&fixture["image"]);
        let source=RasterImage {width:image["width"].as_u64().unwrap() as u32,height:image["height"].as_u64().unwrap() as u32,pixels:bytes(&image["pixels"])};
        let mask = case.get("selection").map(bytes);
        let mut job = PixelEditJob::new(source.clone(), operation(&case["operation"]), mask).unwrap();
        while !job.advance(1).unwrap().done {}
        assert_eq!(job.result().unwrap().pixels, bytes(&case["expected"]), "{}", case["name"]);
        if let Some(width)=case.get("width") {assert_eq!((job.result().unwrap().width,job.result().unwrap().height),(width.as_u64().unwrap() as u32,case["height"].as_u64().unwrap() as u32));}
    }
}

#[test]
fn kernel_jobs_reach_the_same_pixels_under_every_work_budget() {
    let fixture = fixture();
    let cases = fixture["cases"].as_array().unwrap().iter().filter(|case| matches!(case["operation"]["kind"].as_str(), Some("blur" | "sharpen")));
    for case in cases {
        let source = RasterImage { width: case["image"]["width"].as_u64().unwrap() as u32, height: case["image"]["height"].as_u64().unwrap() as u32, pixels: bytes(&case["image"]["pixels"]) };
        for budget in [1, 7, 65_536] {
            let mut job = PixelEditJob::new(source.clone(), operation(&case["operation"]), case.get("selection").map(bytes)).unwrap();
            while !job.advance_controlled(65_536, 65_536, budget, || false).unwrap().done {
                assert!(job.last_work_units() <= budget);
            }
            assert_eq!(job.result().unwrap().pixels, bytes(&case["expected"]), "{} budget {budget}", case["name"]);
        }
    }
}

#[test]
fn the_work_of_a_blur_does_not_grow_with_its_radius() {
    let work = |radius| {
        let mut job = PixelEditJob::new(RasterImage::new(256, 256), PixelOperation::Blur(radius), None).unwrap();
        let mut units = 0;
        loop {
            let progress = job.advance_controlled(65_536, usize::MAX, 65_536, || false).unwrap();
            units += job.last_work_units();
            if progress.done { break units; }
        }
    };
    assert!(work(16) * 4 < work(1) * 5);
}

#[test]
fn pixel_editing_image_crate_oracle() {
    let source = RasterImage { width: 2, height: 2, pixels: bytes(&fixture()["image"]["pixels"]) };
    let oracle = image::RgbaImage::from_raw(2, 2, source.pixels.clone()).unwrap();
    for (operation, expected) in [
        (PixelOperation::FlipHorizontal, image::imageops::flip_horizontal(&oracle)),
        (PixelOperation::FlipVertical, image::imageops::flip_vertical(&oracle)),
        (PixelOperation::RotateClockwise, image::imageops::rotate90(&oracle)),
        (PixelOperation::RotateCounterclockwise, image::imageops::rotate270(&oracle)),
    ] {
        let mut job = PixelEditJob::new(source.clone(), operation, None).unwrap();
        assert!(job.advance(4).unwrap().done);
        assert_eq!(job.result().unwrap().pixels, expected.into_raw());
    }
}

#[test]
fn pixel_editing_jobs_cancel_without_publication() {
    let mut job = PixelEditJob::new(RasterImage::new(2, 2), PixelOperation::Invert, None).unwrap();
    assert_eq!(job.advance(1).unwrap().completed, 1);
    assert!(job.result().is_err());
    job.cancel();
    assert!(job.advance(1).is_err());
    assert!(job.result().is_err());
}

#[test]
fn pixel_editing_rejects_invalid_inputs() {
    assert!(PixelEditJob::new(RasterImage { width: 2, height: 2, pixels: vec![0] }, PixelOperation::Invert, None).is_err());
    assert!(PixelEditJob::new(RasterImage::new(2, 2), PixelOperation::Gamma(0.0), None).is_err());
    assert!(PixelEditJob::new(RasterImage::new(2, 2), PixelOperation::Threshold(127.5), None).is_err());
    assert!(PixelEditJob::new(RasterImage::new(2, 2), PixelOperation::Invert, Some(vec![255])).is_err());
    assert!(validate_extent(u32::MAX, u32::MAX).is_err());
}

#[test]
fn pixel_editing_selection_language_neutral_cases() {
    for case in fixture()["selections"].as_array().unwrap() {
        let shape = &case["shape"];
        let selection = if shape["kind"] == "polygon" {
            SelectionShape::Polygon(shape["points"].as_array().unwrap().iter().map(|p| [p[0].as_f64().unwrap(), p[1].as_f64().unwrap()]).collect())
        } else {
            SelectionShape::Box { ellipse: shape["kind"] == "ellipse", x: shape["x"].as_f64().unwrap(), y: shape["y"].as_f64().unwrap(), width: shape["width"].as_f64().unwrap(), height: shape["height"].as_f64().unwrap() }
        };
        assert_eq!(selection_mask(case["width"].as_u64().unwrap_or(2) as u32, case["height"].as_u64().unwrap_or(2) as u32, &selection).unwrap(), bytes(&case["expected"]), "{}", case["name"]);
    }
}

#[test]
fn pixel_editing_bilinear_uses_premultiplied_alpha() {
    let source = RasterImage { width: 2, height: 1, pixels: vec![255,0,0,255,0,0,255,0] };
    let mut job = PixelEditJob::new(source, PixelOperation::Resize { width: 3, height: 1, bilinear: true }, None).unwrap();
    job.advance(3).unwrap();
    assert_eq!(&job.result().unwrap().pixels[4..8], &[255,0,0,128]);
}

#[test]
fn pixel_editing_stroke_interpolates_without_opacity_buildup() {
    let brush = PixelBrush { pen: None, points: vec![[0.5,0.5],[4.5,0.5]], size: 1.0, opacity: 0.5, hardness: 1.0, color: [255,0,0,255], erase: false };
    let mut job = PixelEditJob::new(RasterImage::new(5,1), PixelOperation::Stroke(brush), None).unwrap();
    assert!(job.advance(5).unwrap().done);
    assert_eq!(job.result().unwrap().pixels, [255,0,0,128].repeat(5));
}

#[test]
fn alpha_brush_jobs_are_bounded_and_cancellable() {
    let mut brush=PixelAlphaBrush { pen: None,points:vec![[0.5,0.5]],size:2.0,opacity:1.0,hardness:1.0,alpha:255};
    let mut job=PixelEditJob::new(RasterImage::new(2,2),PixelOperation::AlphaStroke(brush.clone()),None).unwrap();
    assert_eq!(job.recommended_grant(),256);
    assert_eq!(job.advance(1).unwrap().completed,1);
    assert!(job.result().is_err());
    job.cancel();assert!(job.result().is_err());assert!(job.advance(1).is_err());
    brush.opacity=f64::NAN;
    assert!(PixelEditJob::new(RasterImage::new(2,2),PixelOperation::AlphaStroke(brush),None).is_err());
}

#[test]
fn output_initialization_follows_pixel_grants() {
    let fixture=fixture();let case=&fixture["outputGrants"];
    let width=case["width"].as_u64().unwrap() as u32;let height=case["height"].as_u64().unwrap() as u32;
    let source=RasterImage {width,height,pixels:bytes(&case["sourcePixel"]).repeat((width*height) as usize)};
    let mut oracle=image::RgbaImage::from_raw(width,height,source.pixels.clone()).unwrap();
    image::imageops::invert(&mut oracle);
    let mut job=PixelEditJob::new(source,operation(&case["operation"]),None).unwrap();
    assert!(job.output.pixels.is_empty());assert!(job.result().is_err());
    for (grant,completed) in case["grants"].as_array().unwrap().iter().zip(case["completed"].as_array().unwrap()) {
        let expected=completed.as_u64().unwrap() as usize;
        let progress=job.advance(grant.as_u64().unwrap() as usize).unwrap();
        assert_eq!(progress.completed,expected);assert_eq!(progress.total,(width*height) as usize);
        assert_eq!(job.output.pixels.len(),expected*4);
        assert_eq!(progress.done,expected==(width*height) as usize);
        if !progress.done {assert!(job.result().is_err());}
    }
    assert_eq!(job.result().unwrap().pixels,bytes(&case["expectedPixel"]).repeat((width*height) as usize));
    assert_eq!(job.result().unwrap().pixels,oracle.into_raw());
}

#[test]
fn selection_combination_neutral_cases_and_bounded_cancellation() {
    let fixture=fixture();
    for row in fixture["selectionCombinations"].as_array().unwrap() {
        let current=row.get("current").map(bytes);let next=bytes(&row["next"]);
        let mode=match row["mode"].as_str().unwrap() {"replace"=>SelectionMerge::Replace,"add"=>SelectionMerge::Add,"subtract"=>SelectionMerge::Subtract,"intersect"=>SelectionMerge::Intersect,_=>unreachable!()};
        let mut job=SelectionCombineJob::new(current.as_deref(),&next,mode).unwrap();assert_eq!(job.result(),Err(PixelEditError::Incomplete));assert_eq!(job.advance(0).unwrap().completed,0);
        while !job.advance(1).unwrap().done {}assert_eq!(job.into_result().unwrap(),bytes(&row["expected"]));
    }
    let work=&fixture["selectionCombinationWork"];let next=vec![128;work["length"].as_u64().unwrap() as usize];let current=vec![200;next.len()];
    let mut job=SelectionCombineJob::new(Some(&current),&next,SelectionMerge::Subtract).unwrap();
    for expected in work["completed"].as_array().unwrap() {assert_eq!(job.advance(usize::MAX).unwrap().completed,expected.as_u64().unwrap() as usize);}
    assert!(job.result().unwrap().iter().all(|&value|value==72));job.cancel();assert_eq!(job.result(),Err(PixelEditError::Cancelled));assert_eq!(job.advance(1),Err(PixelEditError::Cancelled));
    let mut job=SelectionCombineJob::new(None,&next,SelectionMerge::Add).unwrap();job.advance(1).unwrap();job.cancel();assert_eq!(job.into_result(),Err(PixelEditError::Cancelled));
    assert!(SelectionCombineJob::new(None,&[],SelectionMerge::Add).is_err());assert!(SelectionCombineJob::new(Some(&[0]),&next,SelectionMerge::Add).is_err());
    let oversized=vec![0;MAX_IMAGE_PIXELS+1];assert!(SelectionCombineJob::new(None,&oversized,SelectionMerge::Add).is_err());
    assert!(current.iter().all(|&value|value==200));assert!(next.iter().all(|&value|value==128));
}

#[test]
fn selection_rasterization_is_bounded_and_cancellable(){
    let fixture=fixture();let case=&fixture["selectionRasterization"];let width=case["width"].as_u64().unwrap() as u32;let height=case["height"].as_u64().unwrap() as u32;
    let shape=SelectionShape::Polygon(case["shape"]["points"].as_array().unwrap().iter().map(|point|[point[0].as_f64().unwrap(),point[1].as_f64().unwrap()]).collect());
    let mut job=PixelSelectionJob::new(width,height,shape.clone()).unwrap();assert_eq!(job.result(),Err(PixelEditError::Incomplete));
    for (grant,completed) in case["grants"].as_array().unwrap().iter().zip(case["completed"].as_array().unwrap()){
        let progress=job.advance(grant.as_u64().unwrap() as usize).unwrap();assert_eq!(job.mask.len(),progress.completed*width as usize);assert_eq!(progress,PixelProgress{completed:completed.as_u64().unwrap() as usize,total:height as usize,done:completed.as_u64().unwrap()==u64::from(height)});if !progress.done{assert_eq!(job.result(),Err(PixelEditError::Incomplete));}
    }
    assert_eq!(job.into_result().unwrap(),bytes(&case["expected"]));
    for rows in case["cancelAfterRows"].as_array().unwrap(){let mut job=PixelSelectionJob::new(width,height,shape.clone()).unwrap();if rows.as_u64().unwrap()>0{job.advance(rows.as_u64().unwrap() as usize).unwrap();}job.cancel();assert_eq!(job.result(),Err(PixelEditError::Cancelled));assert_eq!(job.advance(1),Err(PixelEditError::Cancelled));}
    for rows in case["invalidGrants"].as_array().unwrap(){let mut job=PixelSelectionJob::new(width,height,shape.clone()).unwrap();assert!(job.advance(rows.as_u64().unwrap() as usize).is_err());assert_eq!(job.advance(1).unwrap().completed,1);}
}

/// 🔲️ The stroke reach the in-place painter walks agrees with the shared contract (and so with the TypeScript twin).
#[test]
fn stroke_bounds_language_neutral_cases() {
    let fixture = fixture();
    for row in fixture["strokeBounds"].as_array().unwrap() {
        let points: Vec<[f64; 2]> = row["points"].as_array().unwrap().iter().map(|point| [point[0].as_f64().unwrap(), point[1].as_f64().unwrap()]).collect();
        let expected = row["expected"].as_object().map(|rect| PixelRect { x: rect["x"].as_u64().unwrap() as u32, y: rect["y"].as_u64().unwrap() as u32, width: rect["width"].as_u64().unwrap() as u32, height: rect["height"].as_u64().unwrap() as u32 });
        assert_eq!(stroke_bounds(&points, row["size"].as_f64().unwrap(), row["width"].as_u64().unwrap() as u32, row["height"].as_u64().unwrap() as u32), expected, "{}", row["name"]);
    }
}

#[test]
fn bounded_selection_initialization_sort_and_fill_match_neutral_coverage(){
    let budget:Value=serde_json::from_str(include_str!("⏳️selection-budget.json")).unwrap();let work=budget["maximumWork"].as_u64().unwrap()as usize;let writes=budget["maximumWrites"].as_u64().unwrap()as usize;
    let data=fixture();let case=&data["selectionRasterization"];let width=case["width"].as_u64().unwrap()as u32;let height=case["height"].as_u64().unwrap()as u32;
    let shape=SelectionShape::Polygon(case["shape"]["points"].as_array().unwrap().iter().map(|point|[point[0].as_f64().unwrap(),point[1].as_f64().unwrap()]).collect());
    let mut job=PixelSelectionJob::begin(width,height,shape).unwrap();let mut done=false;
    for _ in 0..100000{let progress=job.advance_budget(work,writes).unwrap();assert!(job.last_work_units()<=work);assert!(job.last_write_bytes()<=writes);if progress.done{done=true;break;}assert_eq!(job.result(),Err(PixelEditError::Incomplete));}
    assert!(done);assert_eq!(job.result().unwrap(),bytes(&case["expected"]));
    let mut wide=PixelSelectionJob::new(16384,1,SelectionShape::Box{ellipse:false,x:0.0,y:0.0,width:16384.0,height:1.0}).unwrap();
    assert!(!wide.advance_budget(1024,32768).unwrap().done);assert_eq!(wide.mask.len(),1024);wide.cancel();assert_eq!(wide.result(),Err(PixelEditError::Cancelled));
}

#[test]
fn polygon_finite_validation_is_bounded_before_initializing_coverage(){
    let budget:Value=serde_json::from_str(include_str!("⏳️selection-budget.json")).unwrap();let maximum=budget["maximumWork"].as_u64().unwrap()as usize;
    let mut points=vec![[0.0,0.0];budget["polygonValidation"]["maximumPoints"].as_u64().unwrap()as usize];points[budget["polygonValidation"]["invalidPoint"].as_u64().unwrap()as usize][1]=f64::NAN;
    let mut job=PixelSelectionJob::begin(16384,1,SelectionShape::Polygon(points)).unwrap();
    for _ in 0..1024{let progress=job.advance_budget(maximum,0);assert!(job.last_work_units()<=maximum);assert_eq!(job.last_write_bytes(),0);assert_eq!(job.mask.len(),budget["polygonValidation"]["initialCoverageBytes"].as_u64().unwrap()as usize);if let Err(error)=progress{assert!(matches!(error,PixelEditError::Invalid(_)));return;}}
    panic!("the final invalid original polygon point was not visited");
}

/// 🖌️ The in-place painter is byte-identical to the whole-image job: on every brush case of the shared corpus (selected
/// or not), and on a generated image whose brushes reach past every edge under a graded selection.
#[test]
fn the_in_place_painter_equals_the_whole_image_job() {
    let fixture = fixture();
    for case in fixture["cases"].as_array().unwrap().iter().filter(|case| matches!(case["operation"]["kind"].as_str(), Some("stroke" | "alphaStroke"))) {
        let image = case.get("image").unwrap_or(&fixture["image"]);
        let mut painted = RasterImage { width: image["width"].as_u64().unwrap() as u32, height: image["height"].as_u64().unwrap() as u32, pixels: bytes(&image["pixels"]) };
        let selection = case.get("selection").map(bytes);
        paint_stroke_in_place(&mut painted, &operation(&case["operation"]), selection.as_deref()).unwrap();
        assert_eq!(painted.pixels, bytes(&case["expected"]), "{}", case["name"]);
    }
    let (width, height) = (23_u32, 17_u32);
    let source = RasterImage { width, height, pixels: (0..width * height * 4).map(|index| ((index * 37 + index / 7) % 256) as u8).collect() };
    let points = vec![[-4.0, 3.5], [6.25, 9.75], [12.5, 2.0], [26.0, 15.5], [11.0, 18.5]];
    for operation in [
        PixelOperation::Stroke(PixelBrush { pen: None, points: points.clone(), size: 5.0, opacity: 0.7, hardness: 0.35, color: [200, 30, 90, 180], erase: false }),
        PixelOperation::Stroke(PixelBrush { pen: None, points: points.clone(), size: 3.5, opacity: 1.0, hardness: 1.0, color: [0, 0, 0, 255], erase: true }),
        PixelOperation::AlphaStroke(PixelAlphaBrush { pen: None, points: points.clone(), size: 7.0, opacity: 0.5, hardness: 0.0, alpha: 40 }),
    ] {
        let graded: Vec<u8> = (0..width * height).map(|index| [0, 64, 255, 128, 255][(index % 5) as usize]).collect();
        for selection in [None, Some(graded)] {
            let mut job = PixelEditJob::new(source.clone(), operation.clone(), selection.clone()).unwrap();
            while !job.advance(4096).unwrap().done {}
            let mut painted = source.clone();
            assert!(paint_stroke_in_place(&mut painted, &operation, selection.as_deref()).unwrap().is_some());
            assert_eq!(painted, job.into_result().unwrap(), "{operation:?} selected={}", selection.is_some());
        }
    }
    assert!(paint_stroke_in_place(&mut source.clone(), &PixelOperation::Invert, None).is_err(), "only a brush paints in place");
    assert!(paint_stroke_in_place(&mut source.clone(), &PixelOperation::AlphaStroke(PixelAlphaBrush { pen: None, points: vec![[1.0, 1.0]], size: 2.0, opacity: 1.0, hardness: 1.0, alpha: 0 }), Some(&[255; 3])).is_err(), "a selection covers the image exactly");
    let mut untouched = source.clone();
    assert_eq!(paint_stroke_in_place(&mut untouched, &PixelOperation::Stroke(PixelBrush { pen: None, points: vec![[90.0, 90.0]], size: 2.0, opacity: 1.0, hardness: 1.0, color: [1, 2, 3, 255], erase: false }), None).unwrap(), None);
    assert_eq!(untouched, source, "a stroke out of reach changes nothing");
}

/// 🪣️ The flood region agrees with the shared contract — the Python BFS oracle that wrote it and the TypeScript twin — and
/// refuses a seed outside the image or a selection of another extent.
#[test]
fn flood_selection_language_neutral_cases() {
    let fixture = fixture();
    for row in fixture["floodSelections"].as_array().unwrap() {
        let image = RasterImage { width: row["image"]["width"].as_u64().unwrap() as u32, height: row["image"]["height"].as_u64().unwrap() as u32, pixels: bytes(&row["image"]["pixels"]) };
        let selection = row.get("selection").map(bytes);
        let seed = (row["seed"][0].as_u64().unwrap() as u32, row["seed"][1].as_u64().unwrap() as u32);
        let mask = flood_selection(&image, seed.0, seed.1, row["tolerance"].as_u64().unwrap() as u8, selection.as_deref()).unwrap();
        assert_eq!(mask, bytes(&row["expected"]), "{}", row["name"]);
        if selection.is_none(){
            let mut job=PixelFloodSelectionJob::new(std::sync::Arc::new(image.clone()),seed.0,seed.1,row["tolerance"].as_u64().unwrap() as u8).unwrap();
            assert!(job.result().is_err());let mut completed=0;
            loop{let progress=job.advance(1).unwrap();assert!(progress.completed>=completed);completed=progress.completed;if progress.done{break;}}
            assert_eq!(job.result().unwrap(),mask);job.cancel();assert!(job.advance(1).is_err());assert!(job.result().is_err());
        }
    }
    let image = RasterImage { width: 2, height: 1, pixels: vec![0; 8] };
    assert!(flood_selection(&image, 2, 0, 0, None).is_err(), "a seed outside the image");
    assert!(flood_selection(&image, 0, 0, 0, Some(&[255])).is_err(), "a selection of another extent");
}

/// 🖼️ The in-place region filler is byte-identical to the whole-image job under the same coverage: a colour fill and an
/// alpha fill over a flood region and over a graded coverage; a coverage of another extent and a non-fill are refused.
#[test]
fn the_in_place_filler_equals_the_whole_image_job() {
    let (width, height) = (19_u32, 13_u32);
    let source = RasterImage { width, height, pixels: (0..width * height * 4).map(|index| ((index * 53 + index / 5) % 256) as u8).collect() };
    let flood = flood_selection(&source, 4, 6, 120, None).unwrap();
    let graded: Vec<u8> = (0..width * height).map(|index| [0, 64, 255, 128, 255, 0, 17][(index % 7) as usize]).collect();
    for operation in [PixelOperation::Fill([200, 30, 90, 180]), PixelOperation::Fill([0, 0, 0, 255]), PixelOperation::AlphaFill { alpha: 40, opacity: 0.6 }] {
        for coverage in [&flood, &graded] {
            let mut job = PixelEditJob::new(source.clone(), operation.clone(), Some(coverage.clone())).unwrap();
            while !job.advance(4096).unwrap().done {}
            let mut filled = source.clone();
            assert!(fill_in_place(&mut filled, &operation, coverage).unwrap());
            assert_eq!(filled, job.into_result().unwrap(), "{operation:?}");
        }
    }
    assert!(fill_in_place(&mut source.clone(), &PixelOperation::Invert, &graded).is_err(), "only a fill fills in place");
    assert!(fill_in_place(&mut source.clone(), &PixelOperation::Fill([1, 2, 3, 255]), &[255; 3]).is_err(), "a coverage covers the image exactly");
    let mut untouched = source.clone();
    assert!(!fill_in_place(&mut untouched, &PixelOperation::Fill([1, 2, 3, 255]), &vec![0; (width * height) as usize]).unwrap());
    assert_eq!(untouched, source, "an empty region changes nothing");
}

/// ⏱️ A stroke sweep never spends more work than the budget of its turn — its pixel's own unit included — and still equals the in-place painter at every budget (ticket 26/09/05/RASTER-PLUGIN-END-TO-END: one unit over the 256-unit apply quote refused every Brush stroke).
#[test]
fn the_stroke_sweep_stays_within_every_turn_budget_and_equals_the_in_place_painter() {
    let fixture = &fixture()["strokeSweepBudget"].clone();
    let (width, height) = (fixture["width"].as_u64().unwrap() as u32, fixture["height"].as_u64().unwrap() as u32);
    let source = RasterImage { width, height, pixels: (0..width * height * 4).map(|index| ((index * 37 + index / 7) % 256) as u8).collect() };
    let number = |value: &serde_json::Value| value.as_f64().unwrap();
    for brush in fixture["brushes"].as_array().unwrap() {
        let color = brush["color"].as_array().unwrap();
        let operation = PixelOperation::Stroke(PixelBrush { pen: None,
            points: brush["points"].as_array().unwrap().iter().map(|point| [number(&point[0]), number(&point[1])]).collect(),
            size: number(&brush["size"]), opacity: number(&brush["opacity"]), hardness: number(&brush["hardness"]),
            color: [0, 1, 2, 3].map(|channel| color[channel].as_u64().unwrap() as u8), erase: brush["erase"].as_bool().unwrap(),
        });
        let mut expected = source.clone();
        paint_stroke_in_place(&mut expected, &operation, None).unwrap();
        for budget in fixture["budgets"].as_array().unwrap().iter().map(|budget| budget.as_u64().unwrap() as usize) {
            let (mut painted, mut segments) = (source.clone(), Vec::new());
            let (sweep, _) = StrokeSweep::begin(&painted, &operation, number(&brush["size"]), 0, false, &mut segments).unwrap();
            let mut sweep = sweep.expect("the stroke reaches the image");
            let mut turns = 0_usize;
            while !sweep.advance(&mut painted, None, &operation, &|_| 255, &mut segments, budget, 1 << 20, &mut || false) {
                assert!(sweep.last_work_units() <= budget, "{} budget {budget}: {} units", brush["name"], sweep.last_work_units());
                turns += 1;
                assert!(turns < 4_000_000, "{} budget {budget} stalls", brush["name"]);
            }
            assert!(sweep.last_work_units() <= budget, "{} budget {budget}: final turn {} units", brush["name"], sweep.last_work_units());
            assert_eq!(painted, expected, "{} budget {budget}", brush["name"]);
        }
    }
}
