#[test]
fn captured_viewer_reuses_one_request_for_every_reference() {
    let source = std::env::var("DRAW_REUSE_RASTER_URL").unwrap();
    let asset = std::env::var("DRAW_REUSE_RASTER_KEY").unwrap();
    let references: usize = std::env::var("DRAW_REUSE_REFERENCE_COUNT").unwrap().parse().unwrap();
    assert_eq!(references, 256);
    let bytes = "surface".len() + asset.len() + source.len();
    let mut requests = CanvasRasterRequests::new(1, bytes);
    let key = requests.collect_asset("surface", &asset, &source).unwrap().as_ptr();
    for _ in 1..references {
        assert_eq!(requests.collect_asset("surface", &asset, &source).unwrap().as_ptr(), key);
    }
    assert_eq!(requests.requests.len(), 1);
    assert_eq!(requests.source_bytes, bytes);
    let request = requests.take_next_owned().unwrap();
    assert_eq!(request.source, source);
    assert_eq!(request.layer_id, asset);
    assert_eq!(request.key.as_ptr(), key);
    assert_eq!(requests.source_bytes, 0);
    assert!(!requests.has_requests());
}

#[test]
fn asset_scope_separates_inline_keys_and_refuses_a_rebound_source() {
    let source = String::from("data:image/png;base64,abc");
    let other = source.clone();
    let mut requests = CanvasRasterRequests::new(3, 1024);
    let asset = requests.collect_asset("ab", "c", &source).unwrap().to_string();
    let split = requests.collect_asset("a", "bc", &source).unwrap().to_string();
    assert_ne!(asset, split);
    assert_eq!(requests.collect("ab", "c", &source).unwrap(), "canvas-image:ab:c");
    assert_eq!(requests.collect_asset("ab", "c", &other), Err(CanvasRasterRequestError::DuplicateKey));
    assert_eq!(requests.requests.len(), 3);
    assert_eq!(requests.collect_asset("ab", "c", &source).unwrap(), asset);
}

#[test]
fn refused_asset_birth_retains_the_existing_frame_collection() {
    let source = "data:image/png;base64,abc";
    let mut requests = CanvasRasterRequests::new(1, 0);
    assert_eq!(requests.collect_asset("surface", "asset", source), Err(CanvasRasterRequestError::Capacity));
    assert_eq!(requests.collect_asset("surface", "", source), Err(CanvasRasterRequestError::Invalid));
    assert_eq!(requests.source_bytes, 0);
    assert!(!requests.has_requests());
}
