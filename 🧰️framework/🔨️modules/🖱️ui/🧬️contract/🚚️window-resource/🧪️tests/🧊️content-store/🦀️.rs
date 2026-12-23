use super::*;

fn number(fixture: &str, name: &str) -> usize {
    let after = &fixture[fixture.find(&format!("\"{name}\"")).unwrap() + name.len() + 2..];
    after.chars().skip_while(|c| !c.is_ascii_digit()).take_while(char::is_ascii_digit).collect::<String>().parse().unwrap()
}

fn body(chunk: usize, records: usize, value: usize) -> String {
    (0..records).map(|record| format!("layer-{chunk}-{record}={value}")).collect::<Vec<_>>().join("\n")
}

fn frame(store: &SceneContentStore<Vec<String>>, request: &str, page: u32, source: &str) -> String {
    let page = WindowResourcePage { resource: WindowResource::parse_request_key(request).unwrap(), index: page };
    assert_eq!(page.resource.owner, store.owner);
    let text = page.text(source).unwrap();
    format!("{} {}\n{text}", page.key(), text.len())
}

fn parse(text: &str) -> Option<Vec<String>> {
    Some(text.lines().map(str::to_owned).collect())
}

#[test]
fn a_gone_answer_is_asked_again_a_bounded_number_of_times_and_a_held_body_is_not_asked_for() {
    let large = ["a", "b"].map(|fill| fill.repeat(800 * 1024));
    let mut store = SceneContentStore::<String>::new("window", "surface");
    store.want(large.iter().enumerate().map(|(index, body)| ContentEntry { name: index.to_string(), reference: window_content_key(body) }).collect());
    assert_eq!(store.progress(), (0, 1600 * 1024));
    store.hold(&window_content_key(&large[1]), std::sync::Arc::new(large[1].clone()));
    assert_eq!((store.batch().len(), store.progress()), (1, (800 * 1024, 1600 * 1024)));
    let request = store.batch()[0].0.clone();
    let gone = format!("{request} gone\n");
    for _ in 0..2 {
        store.accept(&gone, |text| Some(text.to_owned()));
        assert!(store.batch().iter().all(|(key, _)| *key != request));
        assert!(!store.exhausted(&window_content_key(&large[0]), 2));
        store.retry_gone(2);
        assert!(store.batch().iter().any(|(key, _)| *key == request));
    }
    store.accept(&gone, |text| Some(text.to_owned()));
    store.retry_gone(2);
    assert!(store.batch().iter().all(|(key, _)| *key != request));
    assert!(store.exhausted(&window_content_key(&large[0]), 2));
    assert!(store.body(&window_content_key(&large[0])).is_none());
}

#[test]
fn manifests_load_in_batches_keep_stale_chunks_and_parse_each_body_once() {
    let fixture = include_str!("../../../../🎬️scene/🧪️tests/🧫️fixtures/🗺️canvas2d-manifest/🔣️.json");
    let per = number(fixture, "recordsPerChunk");
    for layers in [1024_usize, 10_000, 50_000] {
        let mut bodies = (0..layers.div_ceil(per)).map(|chunk| body(chunk, per.min(layers - chunk * per), 0)).collect::<Vec<_>>();
        let entry = |chunk: usize, body: &str| ContentEntry { name: format!("c{chunk}"), reference: window_content_key(body) };
        let mut entries = bodies.iter().enumerate().map(|(chunk, body)| entry(chunk, body)).collect::<Vec<_>>();
        let mut store = SceneContentStore::<Vec<String>>::new("window", "surface");
        store.want(entries.clone());
        assert_eq!(store.picture().missing, entries.len());
        let count = |picture: &ContentPicture<Vec<String>>| picture.chunks.iter().map(|chunk| chunk.len()).sum::<usize>();
        let mut shown = 0;
        let parses = std::cell::Cell::new(0);
        loop {
            let batch = store.batch();
            if batch.is_empty() { break; }
            assert!(batch.len() <= WINDOW_RESOURCE_CONTENT_BATCH_RESOURCES);
            let carrier = batch.iter().map(|(request, page)| {
                let source = bodies.iter().find(|body| request.ends_with(&window_content_key(body))).unwrap();
                frame(&store, request, *page, source)
            }).collect::<String>();
            let counted = |text: &str| { parses.set(parses.get() + 1); parse(text) };
            store.accept(&carrier, counted);
            store.accept(&carrier, counted);
            let picture = store.picture();
            assert!(count(&picture) > shown);
            shown = count(&picture);
        }
        assert_eq!(shown, layers);
        assert_eq!(parses.get(), entries.len(), "each body is parsed once");

        bodies[1] = body(1, per, 1);
        entries[1] = entry(1, &bodies[1]);
        store.want(entries.clone());
        let loading = store.picture();
        assert_eq!((loading.missing, count(&loading)), (1, layers), "the changed chunk shows its old body");
        let batch = store.batch();
        assert_eq!(batch.len(), 1);
        store.accept(&format!("{} gone\n", batch[0].0), parse);
        assert!(store.batch().is_empty(), "a gone resource is not asked again");
        let carrier = frame(&store, &batch[0].0, 1, &bodies[1]);
        store.accept(&carrier[..carrier.len() - 1], parse);
        assert_eq!(store.picture().missing, 1, "a cut off frame is ignored");
        store.accept(&carrier, parse);
        let after = store.picture();
        assert_eq!((after.missing, count(&after)), (0, layers));
        assert_eq!(after.chunks[1][0], "layer-1-0=1");
    }
}
