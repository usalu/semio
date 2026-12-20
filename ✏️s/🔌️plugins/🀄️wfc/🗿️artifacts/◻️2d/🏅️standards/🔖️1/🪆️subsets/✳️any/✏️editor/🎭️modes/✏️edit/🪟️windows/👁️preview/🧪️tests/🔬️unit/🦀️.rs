//! 🧪️ The `wfc-2d-preview` window — layer projection from an inferred assignment.

use crate::{editor::wfc2d::modes::edit::tools::fill, editor::wfc2d::modes::edit::tools::fill::Wfc2dFillTickPayload};
use crate::editor::wfc2d::modes::edit::windows::preview::{definition, preview_fit, preview_layers_json, render, WFC_2D_PREVIEW_BODY, WFC_2D_PREVIEW_WINDOW};
use crate::editor::wfc2d::transient::{Wfc2dAssignment, Wfc2dTransient};

#[test]
fn window_identity_is_the_declared_preview() {
    assert_eq!(WFC_2D_PREVIEW_WINDOW, "wfc-2d-preview");
    let definition = definition();
    assert_eq!(definition.body_key, WFC_2D_PREVIEW_BODY);
    assert!(definition.actions.is_empty(), "the preview is read-only");
}

/// 🖼️ Every slot contributes a bounds layer, solved or not — an unsolved board still renders.
#[test]
fn every_slot_paints_even_unsolved() {
    let document = crate::examples::hex_ring::document();
    let layers = preview_layers_json(&document, &Wfc2dTransient::default(), None);
    for slot in &document.slots {
        assert!(layers.contains(&format!("\"slot-{}\"", slot.id)), "slot {} is missing from the preview", slot.id);
    }
    assert!(!layers.contains("\"kind\":\"path\""), "an unsolved, unpinned board paints no tile media");
}

/// 🎨 A solved slot additionally paints its tile's vector paths, mapped onto the slot rectangle.
#[test]
fn a_solved_slot_paints_its_tile_media() {
    let document = crate::examples::two_room_corridor::document();
    let transient = Wfc2dTransient { source_revision: Vec::new(), assignments: vec![Wfc2dAssignment { slot_id: "room-a".into(), tile_id: "room".into() }], contradiction: false };
    let layers = preview_layers_json(&document, &transient, None);
    assert!(layers.contains("tile-room-a-room-0"), "the solved tile's path layer is missing");
    let fit = preview_fit(&document);
    let slot = document.slots.iter().find(|slot| slot.id == "room-a").expect("the boot example declares room-a");
    let expected = format!("\"transform\":[{:.6},0.0,0.0,{:.6},{:.6},{:.6}]", slot.width * fit.scale, slot.height * fit.scale, fit.x(slot.x), fit.y(slot.y));
    assert!(layers.contains(&expected), "tile space must be mapped onto the FITTED slot rectangle, expected {expected}");
}

/// 🔭️ The whole board is centred on the world origin and spans the fit extent, whatever units the
/// example authored — the law that keeps a 0..6-unit board from rendering as a speck at zoom 1.
#[test]
fn the_fit_centres_every_example_on_the_origin() {
    for document in crate::examples::documents() {
        let fit = preview_fit(&document);
        let xs: Vec<f64> = document.slots.iter().flat_map(|slot| [fit.x(slot.x), fit.x(slot.x + slot.width)]).collect();
        let ys: Vec<f64> = document.slots.iter().flat_map(|slot| [fit.y(slot.y), fit.y(slot.y + slot.height)]).collect();
        let (min_x, max_x) = (xs.iter().copied().fold(f64::MAX, f64::min), xs.iter().copied().fold(f64::MIN, f64::max));
        let (min_y, max_y) = (ys.iter().copied().fold(f64::MAX, f64::min), ys.iter().copied().fold(f64::MIN, f64::max));
        assert!((min_x + max_x).abs() < 1e-6 && (min_y + max_y).abs() < 1e-6, "the fitted board is centred on the origin");
        assert!((max_x - min_x).max(max_y - min_y) > 600.0, "the fitted board fills the pane at the default camera");
    }
}

/// 📌️ A pinned slot paints even before a solve — the pin is authored, not inferred.
#[test]
fn a_pinned_slot_paints_without_a_solve() {
    let layers = preview_layers_json(&crate::examples::wall_roof_facade_strip::document(), &Wfc2dTransient::default(), None);
    assert!(layers.contains("tile-bay-1-top-roof-0"));
}

#[test]
fn render_produces_a_surface_for_every_example() {
    for document in crate::examples::documents() {
        render(&document, &Wfc2dTransient::default(), None, 0.0, 0.0, 1.0, semio_ui_locale::Locale::En).expect("the preview window renders");
    }
}

#[test]
fn a_partial_fill_preview_differs_from_empty_and_finished() {
    use crate::editor::wfc2d::modes::edit::tools::fill::Wfc2dFillTickPayload;
    use crate::inferences::solve_with_clock;
    use std::collections::BTreeMap;

    let document = crate::examples::hex_ring::document();
    let oracle = solve_with_clock(&document, semio_framework_job::logical_now_us).expect("hex-ring solves");
    let empty = preview_layers_json(&document, &Wfc2dTransient::default(), None);
    let finished_transient = Wfc2dTransient { source_revision: Vec::new(),
        assignments: oracle.assignments.iter().map(|(slot_id, tile_id)| Wfc2dAssignment { slot_id: slot_id.clone(), tile_id: tile_id.clone() }).collect(),
        contradiction: oracle.contradiction,
    };
    let finished = preview_layers_json(&document, &finished_transient, None);
    let mut assignments: BTreeMap<String, Option<String>> = document.slots.iter().map(|slot| (slot.id.clone(), None)).collect();
    let half = (oracle.assignments.len() / 2).max(1);
    for (index, (slot_id, tile_id)) in oracle.assignments.iter().enumerate() {
        if index >= half {
            break;
        }
        assignments.insert(slot_id.clone(), Some(tile_id.clone()));
    }
    let partial = Wfc2dFillTickPayload { source_revision: Vec::new(), assignments, ..Default::default() };
    assert!(partial.decided_count() > 0 && partial.decided_count() < oracle.assignments.len());
    let mid = preview_layers_json(&document, &Wfc2dTransient::default(), Some(&partial));
    assert_ne!(mid, empty, "a partial board must not look empty");
    assert_ne!(mid, finished, "a partial board must not look finished");
}

#[test]
fn live_partial_replaces_retained_assignments_until_the_run_ends() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("partial-preview.json")).unwrap();
    let mut document = crate::examples::two_room_corridor::document();
    let slots = fixture["slots"].as_array().unwrap();
    let mut transient = Wfc2dTransient::default();
    let mut partial = Wfc2dFillTickPayload::default();
    for (index, id) in slots.iter().map(|value| value.as_str().unwrap()).enumerate() {
        let slot = document.slots.iter_mut().find(|slot| slot.id == id).unwrap();
        slot.pinned_tile_id = fixture["pins"][index].as_str().map(str::to_owned);
        transient.assignments.push(Wfc2dAssignment {
            slot_id: id.into(),
            tile_id: fixture["retained"][index].as_str().unwrap().into(),
        });
        partial.assignments.insert(id.into(), fixture["live"][index].as_str().map(str::to_owned));
    }

    for (payload, expected) in [(Some(&partial), "expectedLive"), (None, "expectedRetained")] {
        let layers: serde_json::Value = serde_json::from_str(&preview_layers_json(&document, &transient, payload)).unwrap();
        let names: Vec<_> = slots.iter().map(|id| {
            let layer_id = format!("slot-{}", id.as_str().unwrap());
            layers.as_array().unwrap().iter().find(|layer| layer["id"] == layer_id).unwrap()["name"].clone()
        }).collect();
        assert_eq!(&names, fixture[expected].as_array().unwrap());
    }
}

#[test]
fn preview_decodes_delta_metadata_without_losing_it() {
    use crate::editor::wfc2d::modes::edit::windows::preview::decode_original_fill;
    let input = br#"{"sourceRevision":[],"assignments":{"slot":"tile"},"contradiction":false,"done":false,"trace":[],"delta":true,"run":7,"revision":3,"base":2,"removed":["other"],"decided":1}"#;
    let tick = decode_original_fill(&input[..]).expect("valid delta");
    assert!(tick.delta);
    assert_eq!((tick.run, tick.revision, tick.base, tick.decided), (7, 3, 2, 1));
    assert_eq!(tick.removed, vec!["other"]);
    assert_eq!(tick.assignments.get("slot").and_then(Option::as_deref), Some("tile"));
}

#[test]
fn preview_resolves_the_published_delta_fold() {
    use crate::editor::wfc2d::modes::edit::windows::preview::decode_original_fill;
    use crate::editor::wfc2d::modes::edit::tools::fill::Wfc2dFillFolds;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("📋️delta.json")).unwrap();
    let decode = |key: &str| decode_original_fill(serde_json::to_vec(&fixture[key]).unwrap().as_slice()).unwrap();
    let id = semio_framework_tool_run::ToolRunId { app_instance_id: 90_097, run: 7 };
    let delta = decode("delta");
    assert!(Wfc2dFillFolds::resolve(id, delta.clone()).is_none());
    Wfc2dFillFolds::publish(id, &decode("key"));
    Wfc2dFillFolds::publish(id, &delta);
    let resolved = Wfc2dFillFolds::resolve(id, delta).unwrap();
    assert!(!resolved.delta);
    assert_eq!(serde_json::to_value(resolved.assignments).unwrap(), fixture["expected"]);
    Wfc2dFillFolds::retire(id);
}
