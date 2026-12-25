use super::*;
use semio_s_artifact_layout_layout_editor::unit_tests::context::{layout_app, render as render_body};
use semio_ui_locale::AppLabels;

fn checked(document: &LayoutSnapshot, labels: &LayoutLabels) -> Vec<PreflightIssue> {
    for _ in 0..100_000 {
        let issues = run_layout_preflight(document, labels);
        if issues.iter().all(|issue| issue.code != "text.checking") {
            return issues;
        }
    }
    panic!("preflight never finished checking the text")
}

#[test]
fn preflight_reports_text_that_has_no_room_in_its_frames() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../../../../⚙️engine/🚩️text-fit/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for case in corpus["cases"].as_array().unwrap() {
        let document = overset_case(&corpus, case);
        let expected: Vec<&str> = case["overset"].as_array().unwrap().iter().map(|id| id.as_str().unwrap()).collect();
        for locale in [semio_ui_locale::Locale::En, semio_ui_locale::Locale::De] {
            let issues = checked(&document, LayoutLabels::labels(locale, semio_ui_locale::Terminology::Native));
            let found: Vec<&str> = issues.iter().filter(|issue| issue.code == "text.overset").map(|issue| issue.object_id.as_deref().unwrap()).collect();
            assert_eq!(found, expected, "{}", case["name"]);
        }
    }
}

#[test]
fn a_parent_page_story_shown_on_several_pages_gets_one_row_per_page() {
    use crate::focus_preflight_issue::{issue_target, FocusPreflightIssue};
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::parse_dsl(include_str!("../../../../../🖼️assets/📖️brochure/🗣️.dsl.semio")).unwrap();
    for frame in document.parent_pages.iter_mut().flat_map(|page| &mut page.frames) {
        if let Frame::Text { bounds, inset, .. } = frame {
            (bounds.height, inset.height) = (4.0, 4.0);
        }
    }
    let rows = preflight_rows(checked(&document, LayoutLabels::labels(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)));
    let footers: Vec<_> = rows.iter().filter(|(_, issue)| issue.code == "text.overset" && issue.object_id.as_deref() == Some("footer-left")).collect();
    assert_eq!(footers.iter().map(|(_, issue)| issue.page_id.as_deref().unwrap()).collect::<Vec<_>>(), ["idea-english", "place", "back"]);
    let keys: std::collections::HashSet<&str> = rows.iter().map(|(key, _)| key.as_str()).collect();
    assert_eq!(keys.len(), rows.len());
    for (_, issue) in footers {
        let (page, bounds) = issue_target(&document, &FocusPreflightIssue { object_id: issue.object_id.clone(), page_id: issue.page_id.clone() }).unwrap();
        assert_eq!((Some(page.as_str()), bounds[1]), (issue.page_id.as_deref(), 806.0));
    }
}

#[test]
fn findings_of_one_code_on_one_frame_are_numbered() {
    let issue = |message: &str| PreflightIssue { severity: "error".into(), code: "font.missing".into(), message: message.into(), object_id: Some("frame".into()), page_id: Some("page".into()) };
    let keys: Vec<String> = preflight_rows(vec![issue("a"), issue("b")]).into_iter().map(|(key, _)| key).collect();
    assert_eq!(keys, ["layout-preflight.font.missing.frame.page", "layout-preflight.font.missing.frame.page#1"]);
}

fn overset_case(corpus: &serde_json::Value, case: &serde_json::Value) -> LayoutSnapshot {
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    document.stories[0].content = case["content"].as_str().unwrap().into();
    document.stories[0].style_runs.clear();
    let bounds = |value: &serde_json::Value| semio_s_artifact_layout_layout_model::LayoutBounds { x: value[0].as_f64().unwrap(), y: value[1].as_f64().unwrap(), width: value[2].as_f64().unwrap(), height: value[3].as_f64().unwrap(), rotation: 0.0 };
    let text = document.pages[0].frames.iter().find(|frame| frame.id() == "frame-text-1").unwrap().clone();
    let Frame::Text { layer_id, .. } = text.clone() else { panic!("demo text frame") };
    document.pages[0].frames.clear();
    for row in case["frames"].as_array().unwrap() {
        let mut frame = text.clone();
        let Frame::Text { id, bounds: placed, inset, thread_next, wrap_mode, .. } = &mut frame else { unreachable!() };
        *id = row["id"].as_str().unwrap().into();
        *placed = bounds(&row["bounds"]);
        (inset.x, inset.y, inset.width, inset.height) = (0.0, 0.0, placed.width, placed.height);
        *thread_next = row["next"].as_str().map(str::to_owned);
        *wrap_mode = corpus["wrapMode"].as_str().unwrap().into();
        document.pages[0].frames.push(frame);
    }
    for (at, row) in case["covers"].as_array().unwrap().iter().enumerate() {
        document.pages[0].frames.push(Frame::Rect { id: format!("cover-{at}"), layer_id: layer_id.clone(), bounds: bounds(row), locked: None, visible: None, fill: None, stroke: None });
    }
    document
}

#[semio_framework_async_macros::async_test]
async fn preflight_finds_missing_asset() {
    let issues = run_layout_preflight(&semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document(), LayoutLabels::labels(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native));
    assert!(issues.iter().any(|issue| issue.code == "asset.missing"));
    let mut app = layout_app().await;
    let json = render_body(&mut app, LAYOUT_PLAY_BODY_PREFLIGHT).await;
    assert!(json.contains("asset.missing") || json.contains("Linked asset missing"));
}

#[semio_framework_async_macros::async_test]
async fn preflight_reports_all_expected_issue_codes() {
    let json = r#"{
            "schema": "layout.layout",
            "name": "Preflight Fixture",
            "grid": {"baselineGrid":12,"baselineOffset":0,"snapToBaseline":false},
            "paragraphStyles": [{"id":"paragraph.body","name":"Body","fontFamily":"Layout Sans","fontSize":12,"fontWeight":400,"leading":14.4,"tracking":0,"alignment":"left"}],
            "characterStyles": [
                {"id":"character.small","fontFamily":"Layout Sans","fontSize":6},
                {"id":"character.exotic","fontFamily":"Comic Sans","fontSize":10}
            ],
            "stories": [
                {"id":"story-small","content":"Small caption text.","styleRuns":[{"start":0,"end":10,"paragraphStyleId":"paragraph.body","characterStyleId":"character.small"}]},
                {"id":"story-exotic","content":"Exotic font text.","styleRuns":[{"start":0,"end":10,"paragraphStyleId":"paragraph.body","characterStyleId":"character.exotic"}]},
                {"id":"story-overset","content":"placeholder","styleRuns":[]}
            ],
            "links": [
                {"id":"link-missing","path":"a.png","hash":"sha256:missing","width":100,"height":100,"dpi":300,"state":"missing"},
                {"id":"link-modified","path":"b.png","hash":"sha256:abc","width":100,"height":100,"dpi":300,"state":"modified"},
                {"id":"link-lowres","path":"c.png","hash":"sha256:def","width":100,"height":100,"dpi":72},
                {"id":"link-rgb","path":"d.png","hash":"sha256:ghi","width":100,"height":100,"dpi":300,"colorProfile":"RGB"}
            ],
            "parentPages": [],
            "spreads": [{"id":"spread-1","name":"Spread 1","pageIds":["page-1"]}],
            "pages": [{
                "id":"page-1","name":"Page 1","spreadId":"spread-1","width":200,"height":200,
                "margins":{"top":0,"right":0,"bottom":0,"left":0},"columns":{"count":1,"gutter":0},
                "guides":[], "layerIds":["layer-1"],
                "layers":[{"id":"layer-1","name":"Content","visible":true,"locked":false,"objectIds":["frame-oob","frame-missing","frame-modified","frame-lowres","frame-no-story","frame-small","frame-exotic","frame-overset"]}],
                "frames":[
                    {"id":"frame-oob","layerId":"layer-1","kind":"rect","bounds":{"x":150,"y":150,"w":100,"h":100,"rotation":0},"fill":[0,0,0,1]},
                    {"id":"frame-missing","layerId":"layer-1","kind":"image","bounds":{"x":0,"y":0,"w":20,"h":20,"rotation":0},"linkId":"link-missing"},
                    {"id":"frame-modified","layerId":"layer-1","kind":"image","bounds":{"x":20,"y":0,"w":20,"h":20,"rotation":0},"linkId":"link-modified"},
                    {"id":"frame-lowres","layerId":"layer-1","kind":"image","bounds":{"x":40,"y":0,"w":20,"h":20,"rotation":0},"linkId":"link-lowres"},
                    {"id":"frame-no-story","layerId":"layer-1","kind":"text","bounds":{"x":0,"y":40,"w":50,"h":20,"rotation":0},"storyId":"story-absent","columns":1,"inset":{"x":0,"y":0,"w":50,"h":20},"wrapMode":"none"},
                    {"id":"frame-small","layerId":"layer-1","kind":"text","bounds":{"x":0,"y":60,"w":50,"h":20,"rotation":0},"storyId":"story-small","columns":1,"inset":{"x":0,"y":0,"w":50,"h":20},"wrapMode":"none"},
                    {"id":"frame-exotic","layerId":"layer-1","kind":"text","bounds":{"x":0,"y":80,"w":50,"h":20,"rotation":0},"storyId":"story-exotic","columns":1,"inset":{"x":0,"y":0,"w":50,"h":20},"wrapMode":"none"},
                    {"id":"frame-overset","layerId":"layer-1","kind":"text","bounds":{"x":0,"y":100,"w":50,"h":20,"rotation":0},"storyId":"story-overset","columns":1,"inset":{"x":0,"y":0,"w":50,"h":20},"wrapMode":"none"}
                ],
                "overrides":[]
            }],
            "printTarget":"print"
        }"#;
    let mut doc: LayoutSnapshot = semio_framework_pack_json::from_json_str(json, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("preflight fixture");
    if let Some(story) = doc.stories.iter_mut().find(|story| story.id == "story-overset") {
        story.content = "a".repeat(450);
    }
    let issues = checked(&doc, LayoutLabels::labels(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native));
    let codes: Vec<&str> = issues.iter().map(|issue| issue.code.as_str()).collect();
    for expected in ["object.out_of_bounds", "asset.missing", "asset.modified", "asset.low_resolution", "image.empty_frame", "text.missing_story", "text.below_minimum_size", "font.missing", "text.overset", "asset.rgb_in_print"] {
        assert!(codes.contains(&expected), "missing preflight code: {expected}");
    }
}

#[semio_framework_async_macros::async_test]
async fn definition_binds_the_preflight_tab_to_this_body_key() {
    let definition = definition();
    assert_eq!(definition.id(), LAYOUT_PLAY_PREFLIGHT_TAB_ID);
    assert_eq!(definition.body_key.as_deref(), Some(LAYOUT_PLAY_BODY_PREFLIGHT));
}

#[test]
fn preflight_stays_linear_in_the_document_size() {
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let (link, story) = (document.links[0].clone(), document.stories[0].clone());
    let frames: Vec<_> = document.pages[0].frames.clone();
    for index in 0..2_000 {
        let (mut link, mut story) = (link.clone(), story.clone());
        (link.id, story.id) = (format!("link-{index}"), format!("story-{index}"));
        document.links.push(link);
        document.stories.push(story);
    }
    for index in 0..6_000 {
        let mut frame = frames[index % frames.len()].clone();
        let (Frame::Rect { id, .. } | Frame::Text { id, .. } | Frame::Image { id, .. } | Frame::Card { id, .. }) = &mut frame;
        *id = format!("frame-{index}");
        document.pages[0].frames.push(frame);
    }
    let started = std::time::Instant::now();
    let issues = run_layout_preflight(&document, LayoutLabels::labels(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native));
    let elapsed = started.elapsed();
    eprintln!("preflight over {} frames, {} links, {} stories: {} issues in {elapsed:?}", document.pages[0].frames.len(), document.links.len(), document.stories.len(), issues.len());
    assert!(elapsed < std::time::Duration::from_secs(2), "preflight is no longer linear: {elapsed:?}");
}

#[test]
fn preflight_reports_card_problems_in_both_languages() {
    use semio_s_artifact_layout_layout_editor_commands::cards;
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let bounds = semio_s_artifact_layout_layout_model::LayoutBounds { x: 1.0, y: 1.0, width: 20.0, height: 20.0, rotation: 0.0 };
    let card = |id: &str, kind: &str, content: &str| Frame::Card { id: id.into(), layer_id: "layer-1".into(), bounds: bounds.clone(), locked: None, visible: None, card_kind: kind.into(), content: content.into(), link_id: None };
    document.pages[0].frames.push(card("card-unknown", "circle", "{}"));
    for row in cards::entries() {
        document.pages[0].frames.push(card(&format!("card-invalid-{}", row.descriptor.kind), row.descriptor.kind, "{\"nonsense\":1}"));
        if !row.descriptor.media.is_empty() {
            document.pages[0].frames.push(card(&format!("card-empty-{}", row.descriptor.kind), row.descriptor.kind, "{}"));
        }
    }
    for (locale, word) in [(semio_ui_locale::Locale::En, "unknown kind"), (semio_ui_locale::Locale::De, "unbekannte Art")] {
        let issues = run_layout_preflight(&document, LayoutLabels::labels(locale, semio_ui_locale::Terminology::Native));
        let codes = |id: &str| issues.iter().filter(|issue| issue.object_id.as_deref() == Some(id)).map(|issue| issue.code.as_str()).collect::<Vec<_>>();
        assert_eq!(codes("card-unknown"), ["card.unknown_kind"]);
        assert!(issues.iter().any(|issue| issue.message.contains(word)));
        for row in cards::entries() {
            assert!(codes(&format!("card-invalid-{}", row.descriptor.kind)).contains(&"card.invalid_field"), "{}", row.descriptor.kind);
            if !row.descriptor.media.is_empty() {
                assert_eq!(codes(&format!("card-empty-{}", row.descriptor.kind)), ["asset.missing"]);
            }
        }
    }
}

#[test]
fn preflight_checks_cards_no_canvas_has_drawn_in_bounded_turns() {
    use semio_s_artifact_layout_layout_engine::scene::cards;
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let bounds = semio_s_artifact_layout_layout_model::LayoutBounds { x: 1.0, y: 1.0, width: 200.0, height: 4_000.0, rotation: 0.0 };
    let card = |id: &str, kind: &str, content: String, link_id: Option<String>| Frame::Card { id: id.into(), layer_id: "layer-1".into(), bounds: bounds.clone(), locked: None, visible: None, card_kind: kind.into(), content, link_id };
    let mut link = document.links[0].clone();
    (link.id, link.state, link.dpi, link.path, link.hash, link.proxy_data_url) = ("damaged".into(), Some("ready".into()), 300, "a.png".into(), "sha256:damaged".into(), Some("data:image/png;base64,%%%%".into()));
    document.links.push(link);
    let slow = format!("{{\"markdown\":\"{}\"}}", "a\\n\\n".repeat(12_000));
    document.pages[0].frames = vec![card("card-slow", "text", slow, None), card("card-damaged", "image", "{}".into(), Some("damaged".into()))];
    let labels = LayoutLabels::labels(semio_ui_locale::Locale::De, semio_ui_locale::Terminology::Native);
    let first = run_layout_preflight(&document, labels);
    let checking = first.iter().find(|issue| issue.code == "card.checking").expect("the slow card reports its progress");
    assert!(checking.object_id.as_deref() == Some("card-slow") && checking.message.contains("geprüft"), "{}", checking.message);
    assert!(first.iter().any(|issue| issue.object_id.as_deref() == Some("card-damaged")), "a card behind a slow one is still listed");
    let mut runs = 1;
    let last = loop {
        let issues = run_layout_preflight(&document, labels);
        runs += 1;
        if !issues.iter().any(|issue| issue.code == "card.checking") {
            break issues;
        }
        assert!(runs < 1_000, "preflight never finished");
    };
    assert!(last.iter().any(|issue| issue.object_id.as_deref() == Some("card-damaged") && issue.code == "card.asset-broken"));
    cards::assign_refresh(3);
    assert!(cards::take_refresh(3), "an unfinished check asks to be repeated");
}
