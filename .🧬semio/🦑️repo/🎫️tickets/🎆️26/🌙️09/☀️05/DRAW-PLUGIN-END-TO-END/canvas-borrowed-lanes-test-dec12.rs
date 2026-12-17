#[test]
fn borrowed_canvas_two_lanes_bind_requests_and_preserve_matching_sources() {
    struct Segment { end: usize, digest: u64 }
    impl ScenePageSegment for Segment {
        fn start(&self) -> usize { 0 }
        fn end(&self) -> usize { self.end }
        fn digest(&self) -> u64 { self.digest }
    }
    use semio_ui_scene::Canvas2dSceneLane as Lane;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("canvas.json")).unwrap();
    let id = fixture["rasterAssetId"].as_str().unwrap();
    let layers = serde_json::json!([{"id":"layer","image":{"assetId":id}}]).to_string();
    let sources = serde_json::json!([[id,"data:image/png;base64,QUJD"]]).to_string();
    let build = |text: &str, lane: Lane| {
        let owner = format!("scene/{}/0", lane.body_key());
        let resource = window_resource::WindowResource::new("window", &owner, text).unwrap();
        (Segment { end: text.len(), digest: resource.digest }, resource, u64::from_str_radix(&semio_ui_scene::scene_lane_hash(text), 16).unwrap())
    };
    let (a, ar, ah) = build(&layers, Lane::Layers);
    let (b, br, bh) = build(&sources, Lane::RasterSources);
    let lanes = [BorrowedCanvas2dLane { lane: Lane::Layers, payload: &layers, digest: ah, segments: std::slice::from_ref(&a) }, BorrowedCanvas2dLane { lane: Lane::RasterSources, payload: &sources, digest: bh, segments: std::slice::from_ref(&b) }];
    let blank = || semio_ui_scene::Canvas2dScene::base(0.0, 0.0, 1.0, "[]".into());
    let requests = WindowResourceRequests { window_id: "window", body_key: "body", requests: &[] };
    let both = canvas2d_surface_from_borrowed_lanes("scene", blank(), &lanes, "Drawing", None, &requests).unwrap();
    let Component::Surface(props) = &both.component else { panic!("expected scene surface") };
    let spine: semio_ui_scene::Canvas2dScene = semio_ui_scene::decode(props).unwrap();
    assert_eq!(spine.lanes.iter().map(|lane| lane.lane.as_str()).collect::<Vec<_>>(), ["layers", "rasterSources"]);
    assert_eq!(spine.lanes.iter().map(|lane| lane.hash.clone()).collect::<Vec<_>>(), [format!("{ah:016x}"), format!("{bh:016x}")]);
    assert!(nodes(&both) <= TREE_WINDOW_BODY_NODE_BUDGET);
    for (resource, expected, key) in [(ar, &layers, Lane::Layers.body_key()), (br, &sources, Lane::RasterSources.body_key())] {
        let request = semio_framework::TreeWindowRequest { body_key: "body".into(), node_key: resource.request_key(), open: None, offset: 1, rows: 1 };
        let requests = WindowResourceRequests { window_id: "window", body_key: "body", requests: &[request] };
        let actual = canvas2d_surface_from_borrowed_lanes("scene", blank(), &lanes, "Drawing", None, &requests).unwrap();
        let carrier = actual.children.iter().find(|node| node.key.as_str() == key).unwrap();
        let page = &carrier.children[0];
        let mut text = String::new(); payload(page, &mut text);
        let mut reader = window_resource::WindowResourceReader::new(resource);
        reader.accept(window_resource::WindowResourcePage::parse(page.key.as_str()).unwrap(), &text).unwrap();
        assert_eq!(reader.complete(), Some(expected.as_str()));
    }
    let parsed_layers: serde_json::Value = serde_json::from_str(&layers).unwrap();
    let parsed_sources: serde_json::Value = serde_json::from_str(&sources).unwrap();
    assert_eq!(parsed_layers[0]["image"]["assetId"], parsed_sources[0][0]);
    let duplicate = [BorrowedCanvas2dLane { lane: Lane::Layers, payload: &layers, digest: ah, segments: std::slice::from_ref(&a) }, BorrowedCanvas2dLane { lane: Lane::Layers, payload: &layers, digest: ah, segments: std::slice::from_ref(&a) }];
    assert!(canvas2d_surface_from_borrowed_lanes("scene", blank(), &duplicate, "Drawing", None, &requests).is_err());
    let short = Segment { end: sources.len() - 1, digest: br.digest };
    let malformed = [BorrowedCanvas2dLane { lane: Lane::Layers, payload: &layers, digest: ah, segments: std::slice::from_ref(&a) }, BorrowedCanvas2dLane { lane: Lane::RasterSources, payload: &sources, digest: bh, segments: std::slice::from_ref(&short) }];
    assert!(canvas2d_surface_from_borrowed_lanes("scene", blank(), &malformed, "Drawing", None, &requests).is_err());
    let excess: Vec<_> = (0..=canvas2d_borrowed_page_segment_limit()).map(|_| Segment { end: layers.len(), digest: ar.digest }).collect();
    let oversized = [BorrowedCanvas2dLane { lane: Lane::Layers, payload: &layers, digest: ah, segments: &excess }, BorrowedCanvas2dLane { lane: Lane::RasterSources, payload: &sources, digest: bh, segments: std::slice::from_ref(&b) }];
    assert!(canvas2d_surface_from_borrowed_lanes("scene", blank(), &oversized, "Drawing", None, &requests).is_err());
    let single = canvas2d_surface_from_borrowed_lanes("scene", blank(), &lanes[..1], "Drawing", None, &requests).unwrap();
    let reference = canvas2d_surface_from_borrowed_pages("scene", blank(), Lane::Layers, &layers, ah, std::slice::from_ref(&a), "Drawing", None, &requests).unwrap();
    assert_eq!(shape(&single), shape(&reference));
}
