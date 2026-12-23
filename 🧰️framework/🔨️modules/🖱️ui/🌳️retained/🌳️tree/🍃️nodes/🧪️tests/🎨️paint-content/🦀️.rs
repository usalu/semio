use super::*;
use ui_contract::window_resource::WINDOW_RESOURCE_PAGE_BYTES;

fn fixture() -> Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()
}

fn content(fixture: &Value, picture: &str) -> String {
    serde_json::to_string(fixture["pictures"][picture].as_str().unwrap()).unwrap()
}

fn rows(fixture: &Value, pictures: &[&str]) -> String {
    Value::Object(pictures.iter().map(|picture| ((*picture).to_owned(), serde_json::json!({ "digest": picture, "mime": "image/png", "width": 2, "height": 2, "content": window_content_key(&content(fixture, picture)) }))).collect()).to_string()
}

fn layers(hidden: &str, pictures: &[&str]) -> String {
    serde_json::json!({ "layers": pictures.iter().map(|picture| serde_json::json!({ "kind": "pixel", "id": picture, "imageKey": picture, "visible": *picture != hidden })).collect::<Vec<_>>() }).to_string()
}

fn publish(window: &str, surface: &str, document: &str, assets: &str, carrier: Option<&str>) -> (u32, String) {
    let (mut document, mut assets, mut selection) = (document.to_owned(), assets.to_owned(), None);
    let revision = receive_paint_publication(window, surface, &[], PaintFields { document: &mut document, assets: &mut assets, selection: &mut selection }, carrier);
    (revision, assets)
}

fn ask(window: &str, surface: &str) -> Vec<PaintAsk> {
    let asks = paint_content_asks(window, surface);
    for ask in &asks {
        paint_content_asked(window, surface, ask);
    }
    asks
}

fn frame(resource: WindowResource, index: u32, source: &str) -> String {
    let page = WindowResourcePage { resource, index };
    let text = page.text(source).unwrap();
    format!("{} {}\n{text}", page.key(), text.len())
}

#[test]
fn visible_pictures_come_first_loading_cancels_pushed_pages_count_and_known_digests_are_never_asked_again() {
    let fixture = fixture();
    let (window, surface) = (fixture["window"].as_str().unwrap(), fixture["surface"].as_str().unwrap());
    for (language, german) in [("en", false), ("de", true)] {
        let words = &fixture["status"][language];
        for (name, state) in [("loading", PaintImageState::Loading), ("cancelled", PaintImageState::Cancelled), ("unavailable", PaintImageState::Unavailable)] {
            assert_eq!(words[name].as_str(), Some(paint_image_status(german, state)));
        }
        assert_eq!((words["cancel"].as_str(), words["retry"].as_str()), (Some(paint_loading_action(german, false)), Some(paint_loading_action(german, true))));
    }
    retire_paint_content(window);
    let document = layers("under", &["under", "over"]);
    let assets = rows(&fixture, &["under", "over"]);
    let (first, _) = publish(window, surface, &document, &assets, None);
    let visible = ask(window, surface);
    assert_eq!(visible.len(), 1);
    assert!(visible[0].key.ends_with(&window_content_key(&content(&fixture, "over"))));
    assert_eq!(paint_loading(window, surface).map(|loading| (loading.received, loading.running, loading.cancelled)), Some((0, true, false)));

    assert!(toggle_paint_loading(window, surface));
    assert_eq!(ask(window, surface), vec![PaintAsk { page: 0, ..visible[0].clone() }]);
    let (cancelled, _) = publish(window, surface, &document, &assets, None);
    assert!(cancelled > first && ask(window, surface).is_empty());
    assert!(toggle_paint_loading(window, surface));
    assert_eq!(ask(window, surface), visible);

    let over = WindowResource::parse_request_key(&visible[0].key).unwrap();
    assert!(over.matches_owner(window, &visible[0].owner));
    let (_, marked) = publish(window, surface, &document, &assets, Some(&frame(over, 1, &content(&fixture, "over"))));
    assert!(marked.contains("\"ready\":true"));
    assert!(ask(window, surface).iter().any(|ask| ask.page == 1 && ask.key.ends_with(&window_content_key(&content(&fixture, "under")))));

    let pushed = content(&fixture, "pushed");
    let owner = format!("{surface}/{WINDOW_RESOURCE_CONTENT_BODY_KEY}");
    let unasked = frame(WindowResource::new(window, &owner, &pushed).unwrap(), 1, &pushed);
    publish(window, surface, &layers("", &["over", "pushed"]), &rows(&fixture, &["over", "pushed"]), Some(&unasked));
    assert!(ask(window, surface).iter().all(|ask| ask.page == 0), "a pushed picture is not asked for");
    assert_eq!(paint_asset_content("pushed").as_deref().map(String::as_str), fixture["pictures"]["pushed"].as_str());

    publish(window, surface, &layers("", &["pushed"]), &rows(&fixture, &["pushed"]), None);
    publish(window, surface, &layers("", &["over"]), &rows(&fixture, &["over"]), None);
    assert!(ask(window, surface).is_empty(), "undo asks nothing");
    publish(window, "navigator", &layers("", &["over"]), &rows(&fixture, &["over"]), None);
    assert!(ask(window, "navigator").is_empty(), "another surface asks nothing");
    assert_eq!(paint_loading(window, "navigator"), None);
    retire_paint_content(window);
}

#[test]
fn only_unnamed_contents_leave_the_cache_oldest_first() {
    let mut cache = Cache::default();
    for digest in ["oldest", "named", "newest"] {
        cache.keep(digest, Arc::new("12345678".to_owned()));
    }
    let named = HashSet::from(["named".to_owned()]);
    cache.trim(&named, 8);
    let mut held = cache.held.keys().map(String::as_str).collect::<Vec<_>>();
    held.sort_unstable();
    assert_eq!(held, ["named", "newest"]);
    cache.trim(&named, 0);
    assert_eq!(cache.held.keys().map(String::as_str).collect::<Vec<_>>(), ["named"]);
}

#[test]
fn a_paged_document_lane_is_asked_page_by_page_and_replaces_the_previous_text_only_when_whole() {
    let fixture = fixture();
    let (window, surface) = (fixture["window"].as_str().unwrap(), fixture["surface"].as_str().unwrap());
    retire_paint_content(window);
    let filler = fixture["lane"]["filler"].as_str().unwrap().repeat(fixture["lane"]["fillerBytes"].as_u64().unwrap() as usize);
    let text = serde_json::json!({ "layers": [], "pad": filler }).to_string();
    let body_key = ui_scene::PAINT2D_SCENE_LANE_BODY_KEYS[0];
    let resource = WindowResource::new(window, &format!("{surface}/{body_key}/0"), &text).unwrap();
    assert_eq!(u64::from(resource.pages()), fixture["lane"]["pages"].as_u64().unwrap());
    assert_eq!(resource.pages() as usize, text.len().div_ceil(WINDOW_RESOURCE_PAGE_BYTES));
    let hash = window_content_key(&text).split('.').next().unwrap().to_owned();
    let mut index = 1;
    let mut revisions = Vec::new();
    loop {
        let page = WindowResourcePage { resource, index };
        let lane = PagedPaintLane { body_key, hash: hash.clone(), bytes: text.len(), pages: vec![(page.key(), page.text(&text).unwrap().to_owned())] };
        let (mut document, mut assets, mut selection) = (String::new(), "{}".to_owned(), None);
        revisions.push(receive_paint_publication(window, surface, std::slice::from_ref(&lane), PaintFields { document: &mut document, assets: &mut assets, selection: &mut selection }, None));
        let asks = ask(window, surface);
        if index == resource.pages() {
            assert_eq!(document, text);
            assert!(asks.iter().all(|ask| ask.page == 0));
            assert_eq!(paint_loading(window, surface), None);
            break;
        }
        assert!(document.is_empty());
        index += 1;
        assert_eq!(asks, vec![PaintAsk { key: resource.request_key(), owner: format!("{surface}/{body_key}/0"), page: index }]);
    }
    assert!(revisions.windows(2).all(|pair| pair[0] < pair[1]));
    retire_paint_content(window);
}

#[test]
fn a_transfer_in_progress_finishes_before_the_newest_picture_is_asked_for() {
    let fixture = fixture();
    let repaint = &fixture["repaint"];
    let (window, surface, layer) = (fixture["window"].as_str().unwrap(), "repaint", repaint["layer"].as_str().unwrap());
    retire_paint_content(window);
    let pictures = repaint["pictures"]
        .as_array()
        .unwrap()
        .iter()
        .map(|picture| (picture["digest"].as_str().unwrap(), serde_json::to_string(&picture["filler"].as_str().unwrap().repeat(repaint["bytes"].as_u64().unwrap() as usize)).unwrap()))
        .collect::<Vec<_>>();
    let publication = |index: usize, carrier: Option<&str>| {
        let (digest, text) = &pictures[index];
        let key = format!("{layer}-{digest}");
        let document = serde_json::json!({ "layers": [{ "kind": "pixel", "id": layer, "imageKey": key }] }).to_string();
        let assets = Value::Object([(key.clone(), serde_json::json!({ "digest": digest, "mime": "image/png", "content": window_content_key(text) }))].into_iter().collect()).to_string();
        serde_json::from_str::<Value>(&publish(window, surface, &document, &assets, carrier).1).unwrap()[key].clone()
    };
    publication(0, None);
    let resource = WindowResource::parse_request_key(&ask(window, surface)[0].key).unwrap();
    let pages = repaint["pages"].as_u64().unwrap() as u32;
    assert_eq!(resource.pages(), pages);
    for page in 1..pages {
        let row = publication(if page == 1 { 1 } else { 2 }, Some(&frame(resource, page, &pictures[0].1)));
        assert_eq!(ask(window, surface).iter().map(|ask| (ask.key.clone(), ask.page)).collect::<Vec<_>>(), [(resource.request_key(), page + 1)]);
        assert_eq!(row.get("previous"), None);
    }
    let row = publication(2, Some(&frame(resource, pages, &pictures[0].1)));
    assert_eq!((row["previous"].as_str(), row["ready"].as_bool()), (Some(pictures[0].0), Some(false)));
    assert!(paint_asset_content(pictures[0].0).is_some());
    assert!(ask(window, surface).iter().any(|ask| ask.page == 1 && ask.key.ends_with(&window_content_key(&pictures[2].1))));
    retire_paint_content(window);
}
