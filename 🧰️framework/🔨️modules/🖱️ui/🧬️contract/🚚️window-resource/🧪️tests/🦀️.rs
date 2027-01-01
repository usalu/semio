use super::*;

#[test]
fn window_resource_addresses_have_distinct_request_and_response_keys() {
    let resource = WindowResource::new("world", "mesh/0", "scene").unwrap();
    let request = resource.request_key();
    let response = WindowResourcePage { resource, index: 1 };
    assert_eq!(WindowResource::parse_request_key(&request), Some(resource));
    assert_eq!(WindowResource::parse_request_key(&response.key()), None);
    assert_eq!(WindowResourcePage::parse(&request), None);
    assert_eq!(WindowResourcePage::parse(&response.key()), Some(response));
    assert_eq!(WindowResourcePage::parse(&format!("{request}.0")), None);
    assert_eq!(WindowResourcePage::parse(&format!("{request}.2")), None);
    assert_eq!(WindowResource::parse_request_key(&request.to_uppercase()), None);
    let schema = include_str!("../🧬️schema/🔣️.json");
    assert!(schema.contains(&format!("\"requestAction\": \"{WINDOW_RESOURCE_REQUEST_ACTION_ID}\"")));
    assert!(schema.contains(&format!("\"requestOwnerArgument\": \"{WINDOW_RESOURCE_REQUEST_OWNER_ARG}\"")));
    assert!(schema.contains(&format!("\"contentBodyKey\": \"{WINDOW_RESOURCE_CONTENT_BODY_KEY}\"")));
    assert!(schema.contains(&format!("\"contentBatchBytes\": {WINDOW_RESOURCE_CONTENT_BATCH_BYTES}")));
    assert!(schema.contains(&format!("\"contentBatchResources\": {WINDOW_RESOURCE_CONTENT_BATCH_RESOURCES}")));
    assert!(schema.contains(&format!("\"contentSupportOffset\": {WINDOW_RESOURCE_CONTENT_SUPPORT_OFFSET}")));
}

#[test]
fn retry_page_keys_keep_the_stable_resource_separate_from_the_attempt() {
    let source = "a".repeat(WINDOW_RESOURCE_PAGE_BYTES + 1);
    let resource = WindowResource::new("world", "mesh/0", &source).unwrap();
    for generation in [0, 1, u32::MAX] {
        let attempt = WindowResourceAttempt { resource, generation };
        let request = attempt.request_key();
        let response = attempt.page_key(2);
        let page = WindowResourcePage { resource, index: 2 };
        assert_eq!(WindowResourceAttempt::parse_request_key(&request), Some(attempt));
        assert_eq!(WindowResourceAttempt::parse_page_key(&response), Some((attempt, page)));
        assert_eq!(WindowResourcePage::parse(&response), (generation == 0).then_some(page));
        assert_eq!(WindowResourceAttempt::parse_page_key(&request), None);
    }
    let base = resource.request_key();
    for suffix in [".g0", ".g01", ".g4294967296", ".g1.g2", ".g1\n"] {
        assert_eq!(WindowResourceAttempt::parse_request_key(&format!("{base}{suffix}")), None);
    }
    let schema = include_str!("../🧬️schema/🔣️.json");
    assert!(schema.contains(&format!("\"attemptSeparator\": \"{ATTEMPT_SEPARATOR}\"")));
    assert!(schema.contains(&format!("\"maximumGeneration\": {}", u32::MAX)));
    assert!(schema.contains(&format!("\"scenePageSealPrefix\": \"{WINDOW_RESOURCE_SCENE_PAGE_SEAL_PREFIX}\"")));
}

#[test]
fn rejected_resource_page_leaves_the_witness_at_the_same_position() {
    let text = "a".repeat(WINDOW_RESOURCE_PAGE_BYTES) + "ä";
    let resource = WindowResource::new("bim-edit-world", "world/framework.scene.world3d.meshes/0", &text).unwrap();
    assert_eq!(resource.owner, 0xe159_a086_1f80_21dd);
    assert_eq!(resource.digest, 0xd6c4_b1a6_8d12_1582);
    let first = WindowResourcePage { resource, index: 1 };
    let second = WindowResourcePage { resource, index: 2 };
    let mut witness = WindowResourceWitness::new(resource);
    assert_eq!(witness.accept(second, "ä"), Err(WindowResourceRefusal::Sequence));
    witness.accept(first, first.text(&text).unwrap()).unwrap();
    assert_eq!(witness.accept(second, "è"), Err(WindowResourceRefusal::Digest));
    assert_eq!(witness.next(), Some(2));
    witness.accept(second, "ä").unwrap();
    assert_eq!(witness.next(), None);
}

#[test]
fn chunked_utf8_pages_commit_only_after_extent_and_digest_verification() {
    let text = "a".repeat(WINDOW_RESOURCE_PAGE_BYTES - 1) + "🔑ä";
    let resource = WindowResource::new("world", "mesh/0", &text).unwrap();
    assert_eq!(resource.owner, 0xf4ee_5c09_f3c0_bcd7);
    assert_eq!(resource.digest, 0x08fa_f3a6_d8d0_77cf);
    let first = WindowResourcePage { resource, index: 1 };
    let second = WindowResourcePage { resource, index: 2 };
    let mut witness = WindowResourceWitness::new(resource);
    assert_eq!(
        first.text_range(text.len(), |offset| text.is_char_boundary(offset)),
        Some(0..WINDOW_RESOURCE_PAGE_BYTES - 1)
    );
    assert_eq!(
        second.text_range(text.len(), |offset| text.is_char_boundary(offset)),
        Some(WINDOW_RESOURCE_PAGE_BYTES - 1..text.len())
    );
    assert_eq!(first.text_range(text.len(), |_| false), None);
    assert_eq!(first.text_range(text.len() - 1, |offset| text.is_char_boundary(offset)), None);
    let mut short = witness.begin(first).unwrap();
    short.append("a").unwrap();
    assert_eq!(short.finish(&mut witness), Err(WindowResourceRefusal::Extent));
    let mut exact = witness.begin(first).unwrap();
    let mut stale = witness.begin(first).unwrap();
    for chunk in first.text(&text).unwrap().as_bytes().chunks(4096) {
        let chunk = std::str::from_utf8(chunk).unwrap();
        exact.append(chunk).unwrap();
        stale.append(chunk).unwrap();
    }
    exact.finish(&mut witness).unwrap();
    assert_eq!(stale.finish(&mut witness), Err(WindowResourceRefusal::Sequence));
    let mut corrupt = witness.begin(second).unwrap();
    corrupt.append("🔑").unwrap();
    corrupt.append("è").unwrap();
    assert_eq!(corrupt.finish(&mut witness), Err(WindowResourceRefusal::Digest));
    assert_eq!(witness.next(), Some(2));
    let mut exact = witness.begin(second).unwrap();
    assert_eq!(exact.append("🔑äa"), Err(WindowResourceRefusal::Extent));
    exact.append("🔑").unwrap();
    exact.append("ä").unwrap();
    exact.finish(&mut witness).unwrap();
    assert_eq!(witness.next(), None);
}
