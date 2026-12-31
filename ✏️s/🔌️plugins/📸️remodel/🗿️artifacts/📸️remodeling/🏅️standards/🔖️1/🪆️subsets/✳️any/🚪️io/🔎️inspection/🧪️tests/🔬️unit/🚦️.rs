//! 🔎️ Public inspection encoding and view laws.

use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::inspection::*;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::default_remodeling_scene;
#[path = "🧰️support.rs"]
mod support;
use support::*;

#[test]
fn the_point_quality_keeps_the_published_prefix() {
    let fixture = fixture();
    let quality = &fixture["quality"];
    let points: Vec<(f32, u16)> = quality["points"].as_array().unwrap().iter().map(|row| (row[0].as_f64().unwrap() as f32, row[1].as_u64().unwrap() as u16)).collect();
    let published = quality["publishedPoints"].as_u64().unwrap() as usize;
    let decoded = decode_point_quality(&point_quality_text(points.clone(), published).expect("text")).expect("decodes");
    assert_eq!(decoded, points[..published]);
    let errors: Vec<[u8; 3]> = decoded.iter().map(|row| QUALITY_COLOURS[error_class(row.0)]).collect();
    let views: Vec<[u8; 3]> = decoded.iter().map(|row| QUALITY_COLOURS[views_class(row.1)]).collect();
    assert_eq!(errors, colours(&quality["errorColours"]));
    assert_eq!(views, colours(&quality["viewColours"]));
    let counts = |key: &str| -> Vec<usize> { quality[key].as_array().unwrap().iter().map(|count| count.as_u64().unwrap() as usize).collect() };
    assert_eq!(class_counts(&decoded, false).to_vec(), counts("errorCounts"));
    assert_eq!(class_counts(&decoded, true).to_vec(), counts("viewCounts"));
    assert_eq!(point_colours(&decoded, false), errors.concat());
    assert!(point_quality_text(Vec::new(), 3).is_none());
}

#[test]
fn the_ramp_passes_its_stops() {
    let fixture = fixture();
    let shown: Vec<[u8; 3]> = floats(&fixture["ramp"]["at"]).into_iter().map(ramp).collect();
    assert_eq!(shown, colours(&fixture["ramp"]["colours"]));
}

#[test]
fn a_dense_view_becomes_two_pictures() {
    let fixture = fixture();
    let view = &fixture["depth"];
    let mut builder = DepthViewsBuilder::default();
    let (width, height) = (view["width"].as_u64().unwrap() as u32, view["height"].as_u64().unwrap() as u32);
    let ids = streams(&view["streamIds"]);
    assert!(!builder.push(view["frame"].as_u64().unwrap(), 0, 0, &[], Vec::new(), &ids));
    assert!(builder.push(view["frame"].as_u64().unwrap(), width, height, &floats(&view["depth"]), floats(&view["confidence"]), &ids));
    let stored: DepthViews = semio_framework_pack_json::from_json_str(&builder.finish().expect("text"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("decodes");
    let picture = &stored.views[0];
    assert_eq!((picture.stream_id.as_str(), u64::from(picture.frame_index)), (view["streamId"].as_str().unwrap(), view["frameIndex"].as_u64().unwrap()));
    assert_eq!((f64::from(picture.nearest), f64::from(picture.farthest)), (view["nearest"].as_f64().unwrap(), view["farthest"].as_f64().unwrap()));
    assert_eq!(pixels(&picture.depth_png), colours(&view["depthPixels"]));
    assert_eq!(pixels(&picture.confidence_png), colours(&view["confidencePixels"]));
}

#[test]
fn pictures_stay_within_the_longest_edge() {
    for row in fixture()["extents"].as_array().unwrap() {
        let side = |value: &serde_json::Value, at: usize| value[at].as_u64().unwrap() as u32;
        assert_eq!(picture_extent(side(&row["from"], 0), side(&row["from"], 1)), [side(&row["to"], 0), side(&row["to"], 1)], "{row}");
    }
}

#[test]
fn correspondences_join_two_pictures_side_by_side() {
    let fixture = fixture();
    let pairs = &fixture["pairs"];
    let extent = |value: &serde_json::Value| [value[0].as_u64().unwrap() as u32, value[1].as_u64().unwrap() as u32];
    let rows: Vec<[f32; 4]> = pairs["pixels"].as_array().unwrap().iter().map(|row| std::array::from_fn(|at| row[at].as_f64().unwrap() as f32)).collect();
    let mut builder = MatchPairsBuilder::default();
    assert!(builder.push(pairs["first"].as_u64().unwrap(), pairs["second"].as_u64().unwrap(), &rows, extent(&pairs["firstExtent"]), extent(&pairs["secondExtent"]), &streams(&pairs["streamIds"])));
    let stored: MatchPairs = semio_framework_pack_json::from_json_str(&builder.finish().expect("text"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("decodes");
    let size = |value: &serde_json::Value| extent(value).map(f64::from);
    assert_eq!(stored.pairs[0].pixels, floats(&pairs["stored"]));
    let segments: Vec<[f64; 2]> = pairs["segments"].as_array().unwrap().iter().map(|point| [point[0].as_f64().unwrap(), point[1].as_f64().unwrap()]).collect();
    let drawn = match_segments(&stored.pairs[0], size(&pairs["firstExtent"]), size(&pairs["secondExtent"]), pairs["gap"].as_f64().unwrap());
    assert_eq!(drawn.len(), segments.len());
    assert!(drawn.iter().zip(&segments).all(|(drawn, expected)| (drawn[0] - expected[0]).abs() < 1e-4 && (drawn[1] - expected[1]).abs() < 1e-4), "{drawn:?}");
}

#[test]
fn a_document_without_a_reconstruction_has_nothing_to_inspect() {
    let scene = default_remodeling_scene();
    assert!(point_quality(&scene).is_none());
    assert!(depth_views(&scene).is_none());
    assert!(match_pairs(&scene).is_none());
}

#[test]
fn a_zoom_window_stays_inside_the_picture() {
    for row in fixture()["crops"].as_array().unwrap() {
        let side = |key: &str| row[key].as_u64().unwrap() as u32;
        assert_eq!(crop_origin(row["centre"].as_f64().unwrap() as f32, side("side"), side("edge")), side("origin"), "{row}");
    }
}

#[test]
fn the_choice_takes_only_known_values() {
    let fixture = fixture();
    let mut choice = InspectionChoice::default();
    for row in fixture["choices"].as_array().unwrap() {
        assert_eq!(choice.choose(row["field"].as_str().unwrap(), row["value"].as_str().unwrap()), row["accepted"].as_bool().unwrap(), "{row}");
    }
    let chosen = &fixture["chosen"];
    let number = |key: &str| chosen[key].as_u64().unwrap() as u32;
    assert_eq!(choice, InspectionChoice { point_colours: chosen["pointColours"].as_str().unwrap().into(), picture: chosen["picture"].as_str().unwrap().into(), view: number("view"), pair: number("pair"), match_number: number("match") });
}

#[test]
fn point_quality_encoding_is_resumable_and_matches_the_neutral_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🎯️point-quality.json")).unwrap();
    let rows: Vec<(f32, u16)> = fixture["rows"].as_array().unwrap().iter().map(|row| (row[0].as_f64().unwrap() as f32, row[1].as_u64().unwrap() as u16)).collect();
    let expected = fixture["canonical"].as_str().unwrap();
    assert!(PointQualityEncoding::new(0).is_none());
    for grant in [1, 2, 3, 4, 7, 17, 4096] {
        let mut encoder = PointQualityEncoding::new(rows.len()).unwrap();
        assert!(encoder.advance(0, |i| rows[i]).is_empty());
        let mut bytes = Vec::new();
        while !encoder.is_complete() {
            let part = encoder.advance(grant, |i| rows[i]);
            assert!(!part.is_empty() && part.len() <= grant);
            bytes.extend(part);
        }
        assert_eq!(bytes, expected.as_bytes());
        assert!(encoder.advance(grant, |i| rows[i]).is_empty());
    }
    assert_eq!(point_quality_text(rows, usize::MAX).as_deref(), Some(expected));
}

#[test]
fn point_quality_encoding_matches_authored_schema_across_many_pages() {
    let rows: Vec<(f32, u16)> = (0..4097).map(|i| (i as f32 / 7.0, (i % 65536) as u16)).collect();
    let errors: Vec<u8> = rows.iter().flat_map(|row| row.0.to_le_bytes()).collect();
    let views: Vec<u8> = rows.iter().flat_map(|row| row.1.to_le_bytes()).collect();
    let reference = semio_framework_pack_json::to_json_string(&PointQualityAsset { count: rows.len() as u32, reprojection_error_px: base64_codec::base64_standard_encode(errors), view_count: base64_codec::base64_standard_encode(views) });
    let mut encoder = PointQualityEncoding::new(rows.len()).unwrap();
    let mut bytes = Vec::new();
    while !encoder.is_complete() { bytes.extend(encoder.advance(113, |i| rows[i])); }
    assert_eq!(bytes, reference.as_bytes());
}
