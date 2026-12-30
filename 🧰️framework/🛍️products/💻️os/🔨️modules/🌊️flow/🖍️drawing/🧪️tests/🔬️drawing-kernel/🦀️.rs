
use super::*;

#[test]
fn rect_exports_svg() {
    let mut store = DrawingStore::new();
    let rect = store.rect(0.0, 0.0, 10.0, 20.0).expect("rect");
    let svg = store.export_svg_sync(&rect).expect("svg");
    assert!(svg.contains("<svg"));
    assert!(svg.contains("10"));
}

#[test]
fn rect_exports_pdf() {
    let mut store = DrawingStore::new();
    let rect = store.rect(0.0, 0.0, 10.0, 20.0).expect("rect");
    let pdf = store.export_pdf_sync(&rect).expect("pdf");
    assert!(pdf.starts_with(b"%PDF"));
}

#[test]
fn group_flattens_children() {
    let mut store = DrawingStore::new();
    let a = store.rect(0.0, 0.0, 5.0, 5.0).unwrap();
    let b = store.circle(10.0, 10.0, 3.0).unwrap();
    let group = store.group(&[a, b]).unwrap();
    let scene = store.flatten_scene_sync(&group).unwrap();
    assert_eq!(scene.nodes.len(), 2);
}

// #region Geometry primitives export
#[test]
fn ellipse_exports_svg_with_cubic_curves() {
    let mut store = DrawingStore::new();
    let ellipse = store.ellipse(5.0, 5.0, 4.0, 2.0).unwrap();
    let svg = store.export_svg_sync(&ellipse).expect("svg");
    assert!(svg.contains("C "));
    assert!(svg.contains("Z"));
}

#[test]
fn line_exports_svg_move_and_line() {
    let mut store = DrawingStore::new();
    let line = store.line(0.0, 0.0, 10.0, 10.0).unwrap();
    let svg = store.export_svg_sync(&line).expect("svg");
    assert!(svg.contains("M 0 0"));
    assert!(svg.contains("L 10 10"));
}

#[test]
fn polygon_exports_closed_svg_path() {
    let mut store = DrawingStore::new();
    let polygon = store.polygon(&[[0.0, 0.0], [4.0, 0.0], [2.0, 4.0]]).unwrap();
    let svg = store.export_svg_sync(&polygon).expect("svg");
    assert!(svg.contains("Z"));
}

#[test]
fn polyline_path_exports_open_path_without_close() {
    let mut store = DrawingStore::new();
    let polyline = store.polyline_path(&[[0.0, 0.0], [4.0, 0.0], [2.0, 4.0]]).unwrap();
    let svg = store.export_svg_sync(&polyline).expect("svg");
    assert!(!svg.contains("Z"));
}

#[test]
fn polygon_errors_on_too_few_points() {
    let mut store = DrawingStore::new();
    let err = store.polygon(&[[0.0, 0.0], [1.0, 1.0]]).unwrap_err();
    assert!(matches!(err, semio_framework_2d::DrawingError::InvalidInput(_)));
}

#[test]
fn polyline_path_errors_on_too_few_points() {
    let mut store = DrawingStore::new();
    let err = store.polyline_path(&[[0.0, 0.0]]).unwrap_err();
    assert!(matches!(err, semio_framework_2d::DrawingError::InvalidInput(_)));
}
// #endregion Geometry primitives export

// #region Style
#[test]
fn set_fill_solid_renders_opaque_hex_color() {
    let mut store = DrawingStore::new();
    let rect = store.rect(0.0, 0.0, 5.0, 5.0).unwrap();
    let filled = store.set_fill(&rect, FillStyle::Solid { color: [1.0, 0.0, 0.0, 1.0] }).unwrap();
    let svg = store.export_svg_sync(&filled).expect("svg");
    assert!(svg.contains(r##"fill="#ff0000""##));
}

#[test]
fn set_fill_with_alpha_renders_rgba() {
    let mut store = DrawingStore::new();
    let rect = store.rect(0.0, 0.0, 5.0, 5.0).unwrap();
    let filled = store.set_fill(&rect, FillStyle::Solid { color: [0.0, 1.0, 0.0, 0.5] }).unwrap();
    let svg = store.export_svg_sync(&filled).expect("svg");
    assert!(svg.contains("rgba(0,255,0,0.500)"));
}

#[test]
fn linear_gradient_fill_renders_gradient_defs() {
    let mut store = DrawingStore::new();
    let rect = store.rect(0.0, 0.0, 5.0, 5.0).unwrap();
    let stops = vec![GradientStop { offset: 0.0, color: [1.0, 1.0, 1.0, 1.0] }, GradientStop { offset: 1.0, color: [0.0, 0.0, 0.0, 1.0] }];
    let filled = store.linear_gradient_fill(&rect, 0.0, 0.0, 5.0, 5.0, &stops).unwrap();
    let svg = store.export_svg_sync(&filled).expect("svg");
    assert!(svg.contains("<linearGradient"));
    assert!(svg.contains("fill=\"url(#lg"));
}

#[test]
fn set_fill_radial_gradient_renders_defs() {
    let mut store = DrawingStore::new();
    let rect = store.rect(0.0, 0.0, 5.0, 5.0).unwrap();
    let stops = vec![GradientStop { offset: 0.0, color: [1.0, 0.0, 0.0, 1.0] }];
    let fill = FillStyle::RadialGradient { cx: 2.5, cy: 2.5, r: 2.0, stops };
    let filled = store.set_fill(&rect, fill).unwrap();
    let svg = store.export_svg_sync(&filled).expect("svg");
    assert!(svg.contains("<radialGradient"));
    assert!(svg.contains("fill=\"url(#rg"));
}

#[test]
fn set_stroke_renders_stroke_attributes() {
    let mut store = DrawingStore::new();
    let rect = store.rect(0.0, 0.0, 5.0, 5.0).unwrap();
    let stroke = StrokeStyle { color: [0.0, 0.0, 1.0, 1.0], width: 2.0, cap: LineCap::Round, join: LineJoin::Round, dash: vec![] };
    let stroked = store.set_stroke(&rect, stroke).unwrap();
    let svg = store.export_svg_sync(&stroked).expect("svg");
    assert!(svg.contains(r##"stroke="#0000ff""##));
    assert!(svg.contains(r#"stroke-width="2""#));
}
// #endregion Style

// #region Transforms
#[test]
fn translate_moves_exported_geometry() {
    let mut store = DrawingStore::new();
    let rect = store.rect(0.0, 0.0, 5.0, 5.0).unwrap();
    let moved = store.translate(&rect, 10.0, 20.0).unwrap();
    let scene = store.flatten_scene_sync(&moved).unwrap();
    assert_eq!(scene.nodes[0].transform.transform_point([0.0, 0.0]), [10.0, 20.0]);
}

#[test]
fn rotate_and_scale_compose_into_transform() {
    let mut store = DrawingStore::new();
    let rect = store.rect(0.0, 0.0, 5.0, 5.0).unwrap();
    let rotated = store.rotate(&rect, std::f64::consts::FRAC_PI_2).unwrap();
    let scaled = store.scale(&rotated, 2.0, 2.0).unwrap();
    let scene = store.flatten_scene_sync(&scaled).unwrap();
    let [x, y] = scene.nodes[0].transform.transform_point([1.0, 0.0]);
    assert!((x - 0.0).abs() < 1e-9);
    assert!((y - 2.0).abs() < 1e-9);
}
// #endregion Transforms

// #region Group and clip
#[test]
fn group_errors_on_empty_children() {
    let mut store = DrawingStore::new();
    let err = store.group(&[]).unwrap_err();
    assert!(matches!(err, semio_framework_2d::DrawingError::InvalidInput(_)));
}

#[test]
fn apply_clip_stores_clip_segments_on_flatten() {
    let mut store = DrawingStore::new();
    let rect = store.rect(0.0, 0.0, 5.0, 5.0).unwrap();
    let circle = store.circle(2.0, 2.0, 1.0).unwrap();
    let clipped = store.apply_clip(&rect, &circle).unwrap();
    let scene = store.flatten_scene_sync(&clipped).unwrap();
    assert!(scene.nodes[0].clip.as_ref().is_some_and(|segments| !segments.is_empty()));
}
// #endregion Group and clip

// #region Text
#[test]
fn text_refuses_unbounded_synchronous_input_and_invalid_size() {
    let mut store = DrawingStore::new();
    assert!(store.text(0.0, 0.0, &"x".repeat(4097), 12.0, DrawingFontFamily::Anta).is_err());
    assert!(store.text(0.0, 0.0, "x", 0.0, DrawingFontFamily::Anta).is_err());
    assert!(DrawingFontFamily::parse("Unknown").is_none());
}

#[test]
fn text_svg_retains_catalog_family_and_affine() {
    let mut store = DrawingStore::new();
    let text = store.text(1.0, 2.0, "Maß & <قطعة>", 12.0, DrawingFontFamily::KellySlab).unwrap();
    let stroked = store.set_stroke(&text, StrokeStyle { color: [1.0, 0.0, 0.0, 1.0], width: 2.0, cap: LineCap::Round, join: LineJoin::Bevel, dash: vec![3.0, 2.0] }).unwrap();
    let moved = store.translate(&stroked, 5.0, 6.0).unwrap();
    let scaled = store.scale(&moved, 2.0, 3.0).unwrap();
    let svg = store.export_svg_sync(&scaled).unwrap();
    assert!(usvg::Tree::from_str(&svg, &usvg::Options::default()).is_ok());
    assert!(svg.contains("font-family=\"Kelly Slab\""));
    assert!(svg.contains("transform=\"matrix(2 0 0 3 10 18)\""));
    assert!(svg.contains("stroke=\"#ff0000\" stroke-width=\"2\""));
    assert!(svg.contains("stroke-linecap=\"round\" stroke-linejoin=\"bevel\" stroke-dasharray=\"3 2\""));
    assert!(svg.contains("Maß &amp; &lt;قطعة&gt;"));
}

#[test]
fn text_svg_uses_canvas_line_baselines_and_preserves_line_breaks() {
    let mut store = DrawingStore::new();
    let text = store.text(1.0, 2.0, "Hello\r\nWelt & <Maß>", 10.0, DrawingFontFamily::Anta).unwrap();
    let svg = store.export_svg_sync(&text).unwrap();
    assert!(usvg::Tree::from_str(&svg, &usvg::Options::default()).is_ok());
    assert!(svg.contains("<tspan x=\"1\" y=\"2\">Hello</tspan>&#13;\n<tspan x=\"1\" y=\"14\">Welt &amp; &lt;Maß&gt;</tspan>"));
}
#[test]
fn text_with_fill_renders_colored_text_element() {
    let mut store = DrawingStore::new();
    let text = store.text(1.0, 2.0, "hi", 12.0, DrawingFontFamily::Anta).unwrap();
    let colored = store.set_fill(&text, FillStyle::Solid { color: [0.0, 0.0, 1.0, 1.0] }).unwrap();
    let svg = store.export_svg_sync(&colored).expect("svg");
    assert!(svg.contains(r##"<text x="1" y="2" font-size="12" font-family="Anta" transform="matrix(1 0 0 1 0 0)" fill="#0000ff">hi</text>"##));
}

#[test]
fn text_without_fill_defaults_to_black() {
    let mut store = DrawingStore::new();
    let text = store.text(0.0, 0.0, "plain", 10.0, DrawingFontFamily::Anta).unwrap();
    let svg = store.export_svg_sync(&text).expect("svg");
    assert!(svg.contains(r##"fill="#000000">plain"##));
}

#[test]
fn svg_export_preserves_authored_text_as_xml_character_data() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/svg-export.json")).unwrap();
    let mut store = DrawingStore::new();
    for row in fixture["textCases"].as_array().unwrap() {
        let text = store.text(1.0, 2.0, row["content"].as_str().unwrap(), 12.0, DrawingFontFamily::Anta).unwrap();
        let svg = store.export_svg_sync(&text).unwrap();
        assert!(usvg::Tree::from_str(&svg, &usvg::Options::default()).is_ok(), "{svg}");
        if row["content"].as_str().unwrap().contains('\r') {
            assert!(svg.contains("line</tspan>&#13;<tspan"), "{svg}");
        } else {
            let expected = format!(">{}</text>", row["xml"].as_str().unwrap());
            assert!(svg.contains(&expected), "{svg}");
        }
    }
}

#[test]
fn text_with_gradient_fill_references_its_gradient_in_svg() {
    let mut store = DrawingStore::new();
    let text = store.text(0.0, 0.0, "grad", 10.0, DrawingFontFamily::Anta).unwrap();
    let stops = vec![GradientStop { offset: 0.0, color: [1.0, 1.0, 1.0, 1.0] }];
    let gradient = store.linear_gradient_fill(&text, 0.0, 0.0, 1.0, 1.0, &stops).unwrap();
    let svg = store.export_svg_sync(&gradient).expect("svg");
    assert!(svg.contains(r#"fill="url(#lg0)">grad"#));
}
// #endregion Text

// #region Boolean operations via kernel trait
#[test]
fn bool_union_via_kernel_trait() {
    let mut store = DrawingStore::new();
    let a = store.rect_path(0.0, 0.0, 10.0, 10.0).unwrap();
    let b = store.rect_path(5.0, 5.0, 10.0, 10.0).unwrap();
    let merged = store.bool_union(&a, &b).unwrap();
    assert_eq!(store.kind(&merged).unwrap(), DrawingKind::Path);
}

#[test]
fn bool_difference_via_kernel_trait() {
    let mut store = DrawingStore::new();
    let a = store.rect_path(0.0, 0.0, 10.0, 10.0).unwrap();
    let b = store.rect_path(5.0, 5.0, 10.0, 10.0).unwrap();
    let diff = store.bool_difference(&a, &b).unwrap();
    let scene = store.flatten_scene_sync(&diff).unwrap();
    assert!(!scene.nodes.is_empty());
}

#[test]
fn bool_intersection_via_kernel_trait() {
    let mut store = DrawingStore::new();
    let a = store.rect_path(0.0, 0.0, 10.0, 10.0).unwrap();
    let b = store.rect_path(5.0, 5.0, 10.0, 10.0).unwrap();
    let intersection = store.bool_intersection(&a, &b).unwrap();
    let scene = store.flatten_scene_sync(&intersection).unwrap();
    assert!(!scene.nodes.is_empty());
}

#[test]
fn bool_xor_via_kernel_trait() {
    let mut store = DrawingStore::new();
    let a = store.rect_path(0.0, 0.0, 10.0, 10.0).unwrap();
    let b = store.rect_path(5.0, 5.0, 10.0, 10.0).unwrap();
    let xor = store.bool_xor(&a, &b).unwrap();
    let scene = store.flatten_scene_sync(&xor).unwrap();
    assert!(!scene.nodes.is_empty());
}

#[test]
fn bool_op_many_single_handle_is_content_addressed() {
    let mut store = DrawingStore::new();
    let rect = store.rect(0.0, 0.0, 5.0, 5.0).unwrap();
    let forked = store.bool_op_many("union", std::slice::from_ref(&rect)).unwrap();
    assert_eq!(forked.as_str(), rect.as_str());
    assert_eq!(store.kind(&forked).unwrap(), DrawingKind::Rect);
}

#[test]
fn bool_op_many_merges_multiple_handles() {
    let mut store = DrawingStore::new();
    let a = store.rect_path(0.0, 0.0, 10.0, 10.0).unwrap();
    let b = store.rect_path(5.0, 0.0, 10.0, 10.0).unwrap();
    let c = store.rect_path(0.0, 5.0, 10.0, 10.0).unwrap();
    let merged = store.bool_op_many("union", &[a, b, c]).unwrap();
    assert_eq!(store.kind(&merged).unwrap(), DrawingKind::Path);
}

#[test]
fn bool_op_many_errors_on_empty_handles() {
    let mut store = DrawingStore::new();
    let err = store.bool_op_many("union", &[]).unwrap_err();
    assert!(matches!(err, semio_framework_2d::DrawingError::InvalidInput(_)));
}

#[test]
fn boolean_segments_trait_delegates_to_booleans_module() {
    let store = DrawingStore::new();
    let a = rect_segments(0.0, 0.0, 10.0, 10.0);
    let b = rect_segments(5.0, 5.0, 10.0, 10.0);
    let merged = store.boolean_segments(&a, &b, "union").expect("union");
    assert!(!merged.is_empty());
}
// #endregion Boolean operations via kernel trait

// #region Trace via kernel trait
// #endregion Trace via kernel trait

// #region Registry lifecycle
#[test]
fn registry_len_tracks_inserted_handles() {
    let mut store = DrawingStore::new();
    assert_eq!(store.registry_len(), 0);
    let rect = store.rect(0.0, 0.0, 5.0, 5.0).unwrap();
    assert_eq!(store.registry_len(), 1);
    store.set_fill(&rect, FillStyle::Solid { color: [1.0, 1.0, 1.0, 1.0] }).unwrap();
    assert_eq!(store.registry_len(), 2);
}

#[test]
fn dispose_sync_removes_handle_from_registry() {
    let mut store = DrawingStore::new();
    let rect = store.rect(0.0, 0.0, 5.0, 5.0).unwrap();
    store.dispose_sync(&rect);
    assert_eq!(store.registry_len(), 0);
    let err = store.kind(&rect).unwrap_err();
    assert!(matches!(err, semio_framework_2d::DrawingError::MissingHandle(_)));
}

#[test]
fn retain_sync_keeps_only_live_handles() {
    let mut store = DrawingStore::new();
    let a = store.rect(0.0, 0.0, 5.0, 5.0).unwrap();
    let b = store.circle(1.0, 1.0, 1.0).unwrap();
    let live: HashSet<String> = [a.as_str().to_string()].into_iter().collect();
    store.retain_sync(&live);
    assert!(store.kind(&a).is_ok());
    assert!(store.kind(&b).is_err());
}

#[test]
fn missing_handle_errors_on_set_fill_and_translate() {
    let mut store = DrawingStore::new();
    let bogus = DrawingHandle("not-valid-hex".to_string());
    let fill_err = store.set_fill(&bogus, FillStyle::Solid { color: [0.0, 0.0, 0.0, 1.0] }).unwrap_err();
    assert!(matches!(fill_err, semio_framework_2d::DrawingError::MissingHandle(_)));
    let translate_err = store.translate(&bogus, 1.0, 1.0).unwrap_err();
    assert!(matches!(translate_err, semio_framework_2d::DrawingError::MissingHandle(_)));
}

#[test]
fn flatten_scene_errors_on_missing_handle() {
    let store = DrawingStore::new();
    let bogus = DrawingHandle("not-valid-hex".to_string());
    let err = store.flatten_scene(&bogus).unwrap_err();
    assert!(matches!(err, semio_framework_2d::DrawingError::MissingHandle(_)));
}

#[test]
fn live_handle_stays_readable_after_the_engine_cache_evicts_its_output() {
    let mut store = DrawingStore::with_engine_cache(semio_framework_2d_compute::EngineCache::new(1));
    let a = store.rect(0.0, 0.0, 5.0, 5.0).unwrap();
    let _b = store.circle(10.0, 10.0, 3.0).unwrap();
    assert!(store.export_svg_sync(&a).expect("evicted cache output must not lose a live node").contains("<svg"));
}

#[test]
fn shared_child_group_chain_is_refused_before_exponential_expansion() {
    let mut store = DrawingStore::new();
    let mut handle = store.rect(0.0, 0.0, 5.0, 5.0).unwrap();
    for _ in 0..40 {
        handle = store.group(&[handle.clone(), handle]).unwrap();
    }
    assert!(matches!(store.flatten_scene_sync(&handle), Err(semio_framework_2d::DrawingError::Operation(_))));
}

#[test]
fn group_of_a_missing_child_is_refused_at_creation() {
    let mut store = DrawingStore::new();
    let bogus = DrawingHandle("not-valid-hex".to_string());
    assert!(matches!(store.group(&[bogus]), Err(semio_framework_2d::DrawingError::MissingHandle(_))));
}
// #endregion Registry lifecycle

// #region Scene bounds
#[test]
fn scene_bounds_grows_to_fit_text_and_shapes() {
    let mut store = DrawingStore::new();
    let rect = store.rect(600.0, 0.0, 10.0, 10.0).unwrap();
    let text = store.text(0.0, 700.0, "wide label", 20.0, DrawingFontFamily::Anta).unwrap();
    let group = store.group(&[rect, text]).unwrap();
    let scene = store.flatten_scene_sync(&group).unwrap();
    assert!(scene.width >= 610.0);
    assert!(scene.height >= 720.0);
}
// #endregion Scene bounds

// #region Engine derive
#[test]
fn drawing_engine_id_matches_os_contract() {
    assert_eq!(DrawingEngine::ENGINE_ID, "framework.2d.drawing");
}

#[test]
fn derive_twice_same_node_is_same_handle() {
    let mut store = DrawingStore::new();
    let first = store.rect(1.0, 2.0, 3.0, 4.0).unwrap();
    let second = store.rect(1.0, 2.0, 3.0, 4.0).unwrap();
    assert_eq!(first.as_str(), second.as_str());
    assert_eq!(store.registry_len(), 1);
}

#[test]
fn handles_are_hex_engine_keys() {
    let mut store = DrawingStore::new();
    let rect = store.rect(0.0, 0.0, 1.0, 1.0).unwrap();
    assert_eq!(rect.as_str().len(), 64);
    assert!(rect.as_str().chars().all(|ch| ch.is_ascii_hexdigit()));
}
// #endregion Engine derive

/// 📐️ Migrated from `🧰️framework/🔨️modules/◻️2d/⚙️engine/🦀️.rs` alongside `Affine2D`
/// itself (ticket 26/08/12/DISSOLVE-KERNELS-AND-MODULES-INTO-EVENT-SOURCED-ARTIFACTS).
#[test]
fn affine_multiplies_identity() {
    let point = [3.0, 4.0];
    let moved = Affine2D::translate(1.0, 2.0).multiply(Affine2D::identity()).transform_point(point);
    assert_eq!(moved, [4.0, 6.0]);
}

/// 🧭️ Follow viewport and transform groups while requiring exactly one painted path.
pub(super) fn single_path(tree: &usvg::Tree) -> &usvg::Path {
    let mut group = tree.root();
    loop {
        match group.children() {
            [usvg::Node::Path(path)] => return path,
            [usvg::Node::Group(child)] => group = child,
            _ => panic!("expected exactly one SVG path"),
        }
    }
}

#[test]
fn svg_export_preserves_small_and_large_polyline_bytes() {
    fn oracle_segments(svg: &str) -> usize {
        let visible = svg.replace("fill=\"none\"", "fill=\"none\" stroke=\"black\"");
        let tree = usvg::Tree::from_str(&visible, &usvg::Options::default()).unwrap();
        single_path(&tree).data().segments().count()
    }
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/svg-export.json")).unwrap();
    let points: Vec<[f64; 2]> = serde_json::from_value(fixture["points"].clone()).unwrap();
    let mut store = DrawingStore::new();
    let handle = store.polyline_path(&points).unwrap();
    let svg = store.export_svg_sync(&handle).unwrap();
    assert_eq!(svg, fixture["expectedSvg"].as_str().unwrap());
    assert_eq!(oracle_segments(&svg), points.len());

    let segments_fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let segments = serde_json::from_value::<Vec<PathSegmentJson>>(segments_fixture["segments"].clone()).unwrap().into_iter().map(Into::into).collect();
    let scene = DrawingScene { width: 512.0, height: 512.0, nodes: vec![SceneNode { transform: Affine2D::identity(), node: DrawingNode::Path { segments }, fill: None, stroke: None, opacity: 1.0, clip: None, fill_rule: None, miter_limit: None }] };
    let svg = serialize_svg(&scene);
    assert_eq!(svg, fixture["allSegmentsSvg"].as_str().unwrap());
    assert!(oracle_segments(&svg) >= 6);

    let count = fixture["largePointCount"].as_u64().unwrap() as usize;
    let points: Vec<_> = (0..count).map(|i| [i as f64, (i % 173) as f64]).collect();
    let handle = store.polyline_path(&points).unwrap();
    let svg = store.export_svg_sync(&handle).unwrap();
    let mut expected = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{0}\" height=\"512\" viewBox=\"0 0 {0} 512\"><path d=\"M 0 0", count - 1);
    for i in 1..count { expected.push_str(&format!(" L {} {}", i, i % 173)); }
    expected.push_str("\" fill=\"none\"/></svg>");
    assert_eq!(svg, expected);
    assert_eq!(oracle_segments(&svg), count);
}



#[test]
fn claims_keep_the_store_bounded_across_parameter_changes() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/claims.json")).unwrap();
    let (owner, other) = (fixture["owner"].as_u64().unwrap(), fixture["inFlightOwner"].as_u64().unwrap());
    let mut store = DrawingStore::new();
    let cached = store.circle(1.0, 1.0, 1.0).unwrap();
    for change in 1..=fixture["changes"].as_u64().unwrap() {
        store.begin_claim_sync(owner);
        let shown = store.rect(0.0, 0.0, change as f64, 5.0).unwrap();
        store.claim_sync(owner, vec![cached.as_str().to_string(), shown.as_str().to_string()]);
        assert!(store.kind(&cached).is_ok() && store.kind(&shown).is_ok());
        assert!(store.registry_len() <= fixture["maximumKept"].as_u64().unwrap() as usize, "change {change}");
    }
    store.begin_claim_sync(other);
    let unfinished = store.circle(2.0, 2.0, 2.0).unwrap();
    store.claim_sync(owner, vec![cached.as_str().to_string()]);
    assert!(store.has_claim(owner) && !store.has_claim(other));
    assert!(store.kind(&unfinished).is_ok(), "a running evaluation keeps what it made");
    store.claim_sync(other, Vec::new());
    store.claim_sync(owner, vec![cached.as_str().to_string()]);
    assert!(store.kind(&unfinished).is_err() && store.kind(&cached).is_ok());
    store.claim_sync(owner, Vec::new());
    assert_eq!(store.registry_len(), 0);
}
