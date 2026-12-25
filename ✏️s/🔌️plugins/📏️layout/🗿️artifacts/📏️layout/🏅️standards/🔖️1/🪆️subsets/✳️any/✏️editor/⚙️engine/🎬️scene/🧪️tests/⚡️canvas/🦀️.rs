//! 🧪️ Canvas laws: one row index per assembled list, stored originals and line breaks shared with export.

use crate::render_work::{CanvasRenderInput, LayoutRenderWork};
use crate::scene::display_list_assembly::ROWS_INDEXED;
use crate::scene::layout_engine_and_views::build_deferred_display_list;
use crate::scene::paragraph::{LayoutGlyphPlace, LayoutParagraphState, LayoutParagraphTurn};
use semio_framework_value::RetainedCloneGrant;
use semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::{CharacterStyle, Frame, LayoutBounds, TextStory, TextStyleRun};

const STOCK: RetainedCloneGrant = RetainedCloneGrant { maximum_items: usize::MAX / 4, maximum_copy_bytes: usize::MAX / 4, maximum_capacity_bytes: usize::MAX / 4, maximum_release_bytes: usize::MAX / 4, maximum_depth: 128 };
const TURN: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 65536, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 24, maximum_depth: 64 };

fn caller() -> semio_framework_job::OriginalJobFixtureCaller {
    semio_framework_job::OriginalJobFixtureCaller::admit(semio_framework_job::OperationId(907), semio_framework_job::Generation(1), STOCK, semio_framework_job::default_now_us, u64::MAX, u64::MAX)
}

/// 📰️ Two threaded frames of two justified columns over one tracked story with a larger run, a bold italic run and a
/// rectangle above the first frame that its text flows around.
fn threaded_document() -> LayoutSnapshot {
    let mut doc = default_document();
    doc.paragraph_styles[0].alignment = "justify".into();
    doc.paragraph_styles[0].tracking = 1.5;
    doc.character_styles.push(CharacterStyle { id: "character-large".into(), name: None, font_family: None, font_size: Some(18.0), font_weight: None, italic: None, color: None, tracking: Some(0.5) });
    doc.character_styles.push(CharacterStyle { id: "character-strong".into(), name: None, font_family: None, font_size: None, font_weight: Some(700), italic: Some(true), color: None, tracking: None });
    doc.stories[0] = TextStory { id: doc.stories[0].id.clone(), content: "Sphinx of black quartz judge my vow and pack the box with five dozen jugs. ".repeat(12), style_runs: vec![TextStyleRun { start: 7, end: 40, paragraph_style_id: None, character_style_id: Some("character-large".into()) }, TextStyleRun { start: 41, end: 60, paragraph_style_id: None, character_style_id: Some("character-strong".into()) }] };
    let page = &mut doc.pages[0];
    page.columns.gutter = 8.0;
    let at = page.frames.iter().position(|frame| matches!(frame, Frame::Text { .. })).expect("a text frame");
    let mut second = page.frames[at].clone();
    let Frame::Text { thread_next, columns, bounds, .. } = &mut page.frames[at] else { unreachable!() };
    (*thread_next, *columns, bounds.width, bounds.height) = (Some("frame-text-2".into()), 2, 220.0, 70.0);
    if let Frame::Text { id, columns, bounds, .. } = &mut second {
        (*id, *columns, bounds.y, bounds.width, bounds.height) = ("frame-text-2".into(), 2, 400.0, 220.0, 90.0);
    }
    let layer = second.layer_id().to_string();
    page.layers.iter_mut().filter(|row| row.id == layer).for_each(|row| row.object_ids.push("frame-text-2".into()));
    page.frames.push(second);
    let block = obstacle(&doc);
    let page = &mut doc.pages[0];
    let layer = page.frames[at].layer_id().to_string();
    page.layers.iter_mut().filter(|row| row.id == layer).for_each(|row| row.object_ids.push("frame-block".into()));
    page.frames.push(Frame::Rect { id: "frame-block".into(), layer_id: layer, bounds: block, locked: None, visible: None, fill: None, stroke: None });
    doc
}

/// 🚧️ The rectangle laid over the first column of the first frame.
fn obstacle(doc: &LayoutSnapshot) -> LayoutBounds {
    let text = doc.pages[0].frames.iter().find(|frame| frame.id() == "frame-text-1").unwrap().bounds();
    LayoutBounds { x: text.x + 16.0, y: text.y + 16.0, width: 36.0, height: 20.0, rotation: 0.0 }
}

fn canvas_glyphs(doc: &LayoutSnapshot, frame: &str) -> Vec<Vec<[f64; 2]>> {
    let mut work = LayoutRenderWork::new();
    work.prepare(doc, CanvasRenderInput::preview(&doc.pages[0].id, [0.0, 0.0, 1.0])).unwrap();
    let mut payer = caller();
    let mut turns = 0;
    while !payer.turn(TURN, |cx| work.advance(doc, None, cx)).unwrap() {
        turns += 1;
        assert!(turns < 2_000_000, "canvas work did not terminate");
    }
    let layers: Vec<serde_json::Value> = serde_json::from_str(&work.take_scene().layers_json).unwrap();
    let glyphs = layers.iter().filter(|layer| layer["id"].as_str().is_some_and(|id| id.starts_with(&format!("{frame}.glyph."))))
        .map(|layer| layer["segments"].as_array().unwrap().iter().filter_map(|segment| Some([segment["to"][0].as_f64()?, segment["to"][1].as_f64()?])).collect())
        .collect();
    let mut owner = semio_framework_value::retirement::controlled::ControlledRetirement::new(work).unwrap_or_else(|_| panic!("controlled render"));
    while !owner.terminal_is_empty() {
        let demand = owner.selected_demand(4096).unwrap();
        payer.retirement_turn(TURN, |cx| { semio_framework_job::close_original_effect_step(cx, demand, |effect| owner.step(4096, effect))?; Ok(()) }).unwrap();
    }
    payer.retire(STOCK);
    glyphs
}

/// 📤️ The glyphs of each addressed frame as the export plans them, with the baselines their line breaks give.
fn export_glyphs(doc: &LayoutSnapshot, frames: &[usize]) -> Vec<(Vec<Vec<[f64; 2]>>, Vec<LayoutGlyphPlace>)> {
    let mut state = LayoutParagraphState::new();
    let mut payer = caller();
    while !state.flow_projection_ready() {
        payer.turn(STOCK, |cx| {
            let result = cx.with_original_effect(STOCK, |_, effect| {
                let result = state.prepare_flow_projection(doc, effect);
                crate::scene::metadata_index::record_native_step(effect).unwrap();
                result
            })?;
            if let Some((result, work)) = result {
                cx.consume_work(work);
                cx.consume_retained(state.flow_projection_last_receipt())?;
                result?;
            }
            Ok(false)
        }).unwrap();
    }
    let rows = frames.iter().map(|&frame| {
        state.begin_addressed_frame(doc, 0, false, frame, false).unwrap();
        let (mut glyphs, mut places) = (Vec::new(), Vec::new());
        for turn in 0.. {
            assert!(turn < 2_000_000, "export plan did not terminate");
            let mut published = None;
            payer.turn(TURN, |cx| {
                let grant = cx.retained_grant();
                if let Some((result, work)) = cx.with_original_effect(grant, |_, effect| {
                    let result = state.advance_one_funded(doc, None, effect);
                    crate::scene::metadata_index::record_native_step(effect).unwrap();
                    result
                })? {
                    cx.consume_work(work);
                    cx.consume_retained(state.last_receipt())?;
                    published = Some(result?);
                }
                Ok(false)
            }).unwrap();
            match published {
                Some(LayoutParagraphTurn::Complete) => break,
                Some(LayoutParagraphTurn::Glyph(row)) => {
                    places.push(state.glyph_place(doc, row).unwrap());
                    let baseline = state.glyph(row.source, row.glyph).unwrap().origin[1];
                    let mut points = Vec::new();
                    while let Some(segment) = state.segment(row.source, row.glyph, points.len()).unwrap() {
                        points.push(match &segment {
                            semio_framework_2d_engine::PathSegment::Move { to } | semio_framework_2d_engine::PathSegment::Line { to } | semio_framework_2d_engine::PathSegment::Quad { to, .. } | semio_framework_2d_engine::PathSegment::Cubic { to, .. } => Some(*to),
                            _ => None,
                        });
                    }
                    glyphs.push(points.into_iter().flatten().map(|[x, y]: [f64; 2]| if row.italic { [x - (y - baseline) * 0.22, y] } else { [x, y] }).collect());
                }
                _ => {}
            }
        }
        (glyphs, places)
    }).collect();
    rows
}

#[test]
fn canvas_and_export_break_lines_and_place_glyphs_identically() {
    let doc = threaded_document();
    let second = doc.pages[0].frames.len() - 1;
    let first = doc.pages[0].frames.iter().position(|frame| frame.id() == "frame-text-1").unwrap();
    let exported = export_glyphs(&doc, &[first, second]);
    for (frame, (glyphs, places)) in ["frame-text-1", "frame-text-2"].iter().zip(&exported) {
        assert!(places.windows(2).all(|pair| pair[0].range.start <= pair[1].range.start), "{frame} places follow the story");
        assert!(places.iter().all(|place| doc.stories[0].content.get(place.range.clone()).is_some() && place.advance >= 0.0), "{frame} places address the story");
        let mut lines: Vec<usize> = places.iter().map(|place| place.line).collect();
        lines.sort_unstable();
        lines.dedup();
        assert!(lines.len() > 1, "{frame} must break into several lines");
        let block = obstacle(&doc);
        for place in places.iter().filter(|place| !doc.stories[0].content[place.range.clone()].trim().is_empty() && place.baseline > block.y && place.baseline < block.y + block.height) {
            assert!(place.left + place.advance <= block.x + 1e-6 || place.left >= block.x + block.width - 1e-6, "{frame} runs through the frame above it: {place:?}");
        }
        let canvas = canvas_glyphs(&doc, frame);
        assert_eq!(canvas.len(), glyphs.len(), "{frame}");
        for (at, (shown, printed)) in canvas.iter().zip(glyphs).enumerate() {
            assert_eq!(shown.len(), printed.len(), "{frame} glyph {at}");
            assert!(shown.iter().zip(printed).all(|(a, b)| (a[0] - b[0]).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-6), "{frame} glyph {at}: {shown:?} != {printed:?}");
        }
    }
}

#[test]
fn a_bold_run_paints_four_copies_of_its_contours_in_canvas_and_export() {
    let doc = threaded_document();
    let mut regular = doc.clone();
    regular.character_styles.iter_mut().filter(|style| style.id == "character-strong").for_each(|style| style.font_weight = None);
    let frame = doc.pages[0].frames.iter().position(|frame| frame.id() == "frame-text-1").unwrap();
    let (bold, places) = export_glyphs(&doc, &[frame]).remove(0);
    let (plain, _) = export_glyphs(&regular, &[frame]).remove(0);
    assert_eq!(bold.len(), plain.len());
    let strong = |place: &LayoutGlyphPlace| (41..60).contains(&place.range.start);
    assert!(places.iter().zip(&plain).any(|(place, contour)| strong(place) && !contour.is_empty()));
    for ((place, painted), drawn) in places.iter().zip(&bold).zip(&plain) {
        assert_eq!(painted.len(), drawn.len() * if strong(place) { 4 } else { 1 }, "{place:?}");
    }
}

#[test]
fn one_assembled_list_indexes_each_story_once() {
    let mut doc = default_document();
    let template = doc.pages[0].frames.iter().find(|frame| matches!(frame, Frame::Text { .. })).unwrap().clone();
    let story = doc.stories[0].clone();
    doc.stories.clear();
    doc.pages[0].frames.clear();
    for at in 0..64 {
        doc.stories.push(TextStory { id: format!("story-{at}"), ..story.clone() });
        let mut frame = template.clone();
        if let Frame::Text { id, story_id, .. } = &mut frame {
            (*id, *story_id) = (format!("frame-{at}"), format!("story-{at}"));
        }
        doc.pages[0].frames.push(frame);
    }
    ROWS_INDEXED.with(|count| count.set(0));
    let list = build_deferred_display_list(&doc, &doc.pages[0], "", &[], None, false, 0.0, 0.0, 1.0, None);
    assert_eq!(list.text_runs.len(), 64);
    assert_eq!(ROWS_INDEXED.with(std::cell::Cell::get), 64);
}

#[test]
fn a_stored_original_without_a_preview_is_not_painted_as_missing() {
    let mut doc = default_document();
    doc.links[0].state = Some("ready".into());
    doc.links[0].proxy_data_url = None;
    let placeholder = |doc: &LayoutSnapshot| build_deferred_display_list(doc, &doc.pages[0], "", &[], None, false, 0.0, 0.0, 1.0, None).images[0].placeholder;
    doc.links[0].hash = format!("blake3:{}", "a".repeat(64));
    assert!(!placeholder(&doc));
    doc.links[0].hash = "linked-elsewhere".into();
    assert!(placeholder(&doc));
}

/// 🔤️ The text the shared layout draws in one addressed frame, and the story bytes behind each drawn cluster.
fn addressed_text(doc: &LayoutSnapshot, page: usize, parent: bool, frame: usize) -> (String, Vec<[usize; 2]>) {
    let mut state = LayoutParagraphState::new();
    let mut payer = caller();
    while !state.flow_projection_ready() {
        payer.turn(STOCK, |cx| {
            if let Some((result, work)) = cx.with_original_effect(STOCK, |_, effect| {
                let result = state.prepare_flow_projection(doc, effect);
                crate::scene::metadata_index::record_native_step(effect).unwrap();
                result
            })? {
                cx.consume_work(work);
                cx.consume_retained(state.flow_projection_last_receipt())?;
                result?;
            }
            Ok(false)
        }).unwrap();
    }
    state.begin_addressed_frame(doc, page, parent, frame, false).unwrap();
    let (mut text, mut ranges) = (String::new(), Vec::new());
    for turn in 0.. {
        assert!(turn < 2_000_000, "page field layout did not terminate");
        let mut published = None;
        payer.turn(TURN, |cx| {
            let grant = cx.retained_grant();
            if let Some((result, work)) = cx.with_original_effect(grant, |_, effect| {
                let result = state.advance_one_funded(doc, None, effect);
                crate::scene::metadata_index::record_native_step(effect).unwrap();
                result
            })? {
                cx.consume_work(work);
                cx.consume_retained(state.last_receipt())?;
                published = Some(result?);
            }
            Ok(false)
        }).unwrap();
        match published {
            Some(LayoutParagraphTurn::Complete) => break,
            Some(LayoutParagraphTurn::Glyph(row)) => {
                let cluster = state.glyph_cluster(doc, row.source, row.glyph).unwrap();
                if cluster.first_glyph {
                    text.push_str(cluster.text);
                    ranges.push([cluster.range.start, cluster.range.end]);
                }
            }
            _ => {}
        }
    }
    let mut owner = semio_framework_value::retirement::controlled::ControlledRetirement::new(state).unwrap_or_else(|_| panic!("controlled paragraph"));
    while !owner.terminal_is_empty() {
        let demand = owner.selected_demand(4096).unwrap();
        payer.retirement_turn(TURN, |cx| { semio_framework_job::close_original_effect_step(cx, demand, |effect| owner.step(4096, effect))?; Ok(()) }).unwrap();
    }
    payer.retire(STOCK);
    (text, ranges)
}

/// 📚️ The demo document with `pages` pages under one parent page whose text frame holds `content`.
fn folio_document(pages: usize, content: &str) -> (LayoutSnapshot, usize) {
    let mut doc = default_document();
    let parent = doc.parent_pages[0].id.clone();
    let mut folio = doc.pages[0].frames.iter().find(|frame| matches!(frame, Frame::Text { .. })).expect("a text frame").clone();
    if let Frame::Text { id, layer_id, story_id, thread_next, wrap_mode, bounds, inset, .. } = &mut folio {
        (*id, *layer_id, *story_id, *thread_next, *wrap_mode) = ("frame-folio".into(), doc.parent_pages[0].layers[0].id.clone(), "story-folio".into(), None, "none".into());
        (bounds.x, bounds.y, bounds.width, bounds.height) = (20.0, 440.0, 300.0, 30.0);
        (inset.x, inset.y, inset.width, inset.height) = (0.0, 0.0, 300.0, 30.0);
    }
    let at = doc.parent_pages[0].frames.len();
    doc.parent_pages[0].frames.push(folio);
    doc.stories.push(TextStory { id: "story-folio".into(), content: content.into(), style_runs: Vec::new() });
    doc.pages.truncate(1);
    doc.pages[0].parent_page_id = Some(parent);
    for page in 1..pages {
        let mut next = doc.pages[0].clone();
        next.id = format!("page-folio-{page}");
        next.frames.clear();
        next.overrides.clear();
        next.layers.iter_mut().for_each(|layer| layer.object_ids.clear());
        doc.pages.push(next);
    }
    (doc, at)
}

#[test]
fn a_parent_frame_shows_each_page_its_own_number() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../../📄️paragraph/🧪️tests/🧫️fixtures/#️⃣page-fields.json")).unwrap();
    for case in corpus["cases"].as_array().unwrap() {
        let (doc, frame) = folio_document(case["pages"].as_u64().unwrap() as usize, case["content"].as_str().unwrap());
        let (text, ranges) = addressed_text(&doc, case["page"].as_u64().unwrap() as usize, true, frame);
        assert_eq!(text, case["text"].as_str().unwrap(), "{}", case["name"]);
        let expected: Vec<[usize; 2]> = serde_json::from_value(case["ranges"].clone()).unwrap();
        assert_eq!(ranges, expected, "{}", case["name"]);
    }
}

#[test]
fn a_page_number_carried_to_the_next_page_of_a_thread_counts_that_page() {
    let (mut doc, _) = folio_document(2, "");
    let text = doc.pages[0].frames.iter().position(|frame| frame.id() == "frame-text-1").expect("a text frame");
    let mut second = doc.pages[0].frames[text].clone();
    if let Frame::Text { thread_next, wrap_mode, bounds, inset, .. } = &mut doc.pages[0].frames[text] {
        (*thread_next, *wrap_mode, bounds.width, bounds.height) = (Some("frame-continued".into()), "none".into(), 60.0, 16.0);
        (inset.x, inset.y, inset.width, inset.height) = (0.0, 0.0, 60.0, 16.0);
    }
    if let Frame::Text { id, wrap_mode, bounds, inset, .. } = &mut second {
        (*id, *wrap_mode, bounds.width, bounds.height) = ("frame-continued".into(), "none".into(), 200.0, 200.0);
        (inset.x, inset.y, inset.width, inset.height) = (0.0, 0.0, 200.0, 200.0);
    }
    doc.pages[1].frames.push(second);
    doc.stories[0].content = "filler words that leave the first frame \u{E000}".into();
    doc.stories[0].style_runs.clear();
    let (continued, _) = addressed_text(&doc, 1, false, 0);
    assert!(continued.trim_end().ends_with('2'), "{continued}");
}

/// 🔘️ The demo text frame, tall and wide, over `content` with one paragraph style per paragraph.
fn listed_document(content: &str, paragraphs: &[serde_json::Value]) -> (LayoutSnapshot, usize) {
    let mut doc = default_document();
    let base = doc.paragraph_styles[0].clone();
    let mut runs = Vec::new();
    let mut start = 0u64;
    for (at, (line, row)) in content.split_inclusive('\n').chain(content.ends_with('\n').then_some("")).zip(paragraphs).enumerate() {
        let mut style = base.clone();
        style.id = format!("list-{at}");
        style.list_kind = row["listKind"].as_str().map(str::to_owned);
        style.list_marker = row["listMarker"].as_str().map(str::to_owned);
        let end = start + line.len() as u64;
        runs.push(TextStyleRun { start, end, paragraph_style_id: Some(style.id.clone()), character_style_id: None });
        if line.is_empty() {
            runs.pop();
            if let Some(last) = runs.last_mut() {
                style.id = last.paragraph_style_id.clone().unwrap_or_default();
            }
        }
        start = end;
        doc.paragraph_styles.push(style);
    }
    doc.stories[0] = TextStory { id: doc.stories[0].id.clone(), content: content.into(), style_runs: runs };
    let frame = doc.pages[0].frames.iter().position(|frame| frame.id() == "frame-text-1").expect("a text frame");
    if let Frame::Text { wrap_mode, bounds, inset, .. } = &mut doc.pages[0].frames[frame] {
        (*wrap_mode, bounds.width, bounds.height) = ("none".into(), 200.0, 200.0);
        (inset.x, inset.y, inset.width, inset.height) = (0.0, 0.0, 200.0, 200.0);
    }
    (doc, frame)
}

#[test]
fn listed_paragraphs_are_drawn_behind_their_markers() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../../📄️paragraph/🧪️tests/🧫️fixtures/🔘️lists.json")).unwrap();
    for case in corpus["cases"].as_array().unwrap() {
        let (doc, frame) = listed_document(case["content"].as_str().unwrap(), case["paragraphs"].as_array().unwrap());
        let (text, ranges) = addressed_text(&doc, 0, false, frame);
        assert_eq!(text.replace('\n', ""), case["text"].as_str().unwrap(), "{}", case["name"]);
        assert!(ranges.iter().all(|range| range[1] <= doc.stories[0].content.len()), "{}", case["name"]);
    }
}

#[test]
fn vertical_alignment_shares_out_the_room_below_the_text() {
    let (mut doc, frame) = listed_document("one\ntwo", &[serde_json::json!({}), serde_json::json!({})]);
    let mut top = |align: Option<&str>| {
        if let Frame::Text { vertical_align, .. } = &mut doc.pages[0].frames[frame] {
            *vertical_align = align.map(str::to_owned);
        }
        let points = export_glyphs(&doc, &[frame]).remove(0).1;
        points.first().expect("a glyph").baseline
    };
    let (upper, middle, lower) = (top(None), top(Some("center")), top(Some("bottom")));
    let room = 200.0 - 2.0 * 14.4;
    assert!((lower - upper - room).abs() < 1e-6, "{upper} {middle} {lower}");
    assert!((middle - upper - room / 2.0).abs() < 1e-6, "{upper} {middle} {lower}");
}
