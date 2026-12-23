//! 🧪️ Canvas laws: one row index per assembled list, stored originals and line breaks shared with export.

use crate::render_work::{CanvasRenderInput, LayoutRenderWork};
use crate::scene::display_list_assembly::ROWS_INDEXED;
use crate::scene::layout_engine_and_views::build_deferred_display_list;
use crate::scene::paragraph::{LayoutGlyphPlace, LayoutParagraphState, LayoutParagraphTurn};
use semio_framework_value::RetainedCloneGrant;
use semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::{CharacterStyle, Frame, TextStory, TextStyleRun};

const STOCK: RetainedCloneGrant = RetainedCloneGrant { maximum_items: usize::MAX / 4, maximum_copy_bytes: usize::MAX / 4, maximum_capacity_bytes: usize::MAX / 4, maximum_release_bytes: usize::MAX / 4, maximum_depth: 128 };
const TURN: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 65536, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 24, maximum_depth: 64 };

fn caller() -> semio_framework_job::OriginalJobFixtureCaller {
    semio_framework_job::OriginalJobFixtureCaller::admit(semio_framework_job::OperationId(907), semio_framework_job::Generation(1), STOCK, semio_framework_job::default_now_us, u64::MAX, u64::MAX)
}

/// 📰️ Two threaded frames of two justified columns over one tracked story with a larger run.
fn threaded_document() -> LayoutSnapshot {
    let mut doc = default_document();
    doc.paragraph_styles[0].alignment = "justify".into();
    doc.paragraph_styles[0].tracking = 1.5;
    doc.character_styles.push(CharacterStyle { id: "character-large".into(), name: None, font_family: None, font_size: Some(18.0), font_weight: None, italic: None, color: None, tracking: Some(0.5) });
    doc.stories[0] = TextStory { id: doc.stories[0].id.clone(), content: "Sphinx of black quartz judge my vow and pack the box with five dozen jugs. ".repeat(12), style_runs: vec![TextStyleRun { start: 7, end: 40, paragraph_style_id: None, character_style_id: Some("character-large".into()) }] };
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
    doc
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
    payer.retire(STOCK);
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
                    let mut points = Vec::new();
                    while let Some(segment) = state.segment(row.source, row.glyph, points.len()).unwrap() {
                        points.push(match segment {
                            semio_framework_2d_engine::PathSegment::Move { to } | semio_framework_2d_engine::PathSegment::Line { to } | semio_framework_2d_engine::PathSegment::Quad { to, .. } | semio_framework_2d_engine::PathSegment::Cubic { to, .. } => Some(*to),
                            _ => None,
                        });
                    }
                    glyphs.push(points.into_iter().flatten().collect());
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
        let canvas = canvas_glyphs(&doc, frame);
        assert_eq!(canvas.len(), glyphs.len(), "{frame}");
        for (at, (shown, printed)) in canvas.iter().zip(glyphs).enumerate() {
            assert_eq!(shown.len(), printed.len(), "{frame} glyph {at}");
            assert!(shown.iter().zip(printed).all(|(a, b)| (a[0] - b[0]).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-6), "{frame} glyph {at}: {shown:?} != {printed:?}");
        }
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
