//! 🧪️ The 3d inspector renders every selection kind in both languages and offers the batch actions for slots.

use super::*;

fn inspect(document: &Wfc3dSnapshot, selected: &[&str], locale: Locale) -> String {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let selected: Vec<String> = selected.iter().map(|target| (*target).to_owned()).collect();
    let transient = Wfc3dTransient::default();
    let view = ViewModel::new(locale, semio_ui_locale::Terminology::Native);
    let node = render(document, &view, &Wfc3dInspection { transient: &transient, live: None, selected: &selected, view_mode: "all", neighbour_depth: 1 }).expect("the inspector renders");
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("the fixture tree projects")
}

#[test]
fn every_selection_kind_renders_in_both_languages() {
    let document = crate::examples::two_room_corridor::snapshot();
    let edge = format!("edge:{}", document.edges[0].id);
    let tile = format!("tile:{}", document.tiles[0].id);
    let rule = format!("rule:{}", document.rules[0].id);
    for (selected, en, de) in [
        (vec![], "Problem", "Problem"),
        (vec!["slot:room-a"], "Candidates left", "Verbleibende Kandidaten"),
        (vec!["slot:room-a", "slot:room-b"], "2 slots", "2 Slots"),
        (vec![edge.as_str()], "Joined slots", "Verbundene Slots"),
        (vec![tile.as_str()], "Rules using this tile", "Regeln mit dieser Kachel"),
        (vec![rule.as_str()], "Delete rule", "Regel löschen"),
    ] {
        assert!(inspect(&document, &selected, Locale::En).contains(en), "{selected:?}");
        assert!(inspect(&document, &selected, Locale::De).contains(de), "{selected:?}");
    }
}

#[test]
fn a_slot_selection_offers_every_batch_action() {
    let body = inspect(&crate::examples::two_room_corridor::snapshot(), &["slot:room-a"], Locale::En);
    for command in ["pin-slots", "restrict-slots", "release-slots", "keep-preview", "collapse-selected-slots", "select-neighbours", "select-connected", "change-view"] {
        assert!(body.contains(command), "{command}");
    }
}

/// 🚫️ A tile the restriction of a selected slot excludes is listed as unavailable and offers no pin, in both languages.
#[test]
fn an_excluded_candidate_is_unavailable_instead_of_pinnable() {
    let mut document = crate::examples::two_room_corridor::snapshot();
    let open = document.tiles[0].id.clone();
    for slot in &mut document.slots {
        slot.pinned_tile_id = None;
        slot.restricted_tile_ids = Vec::new();
    }
    let free = inspect(&document, &["slot:room-a"], Locale::En);
    document.slots.iter_mut().find(|slot| slot.id == "room-a").expect("room-a").restricted_tile_ids = vec![open];
    let narrowed = inspect(&document, &["slot:room-a"], Locale::En);
    assert!(!free.contains("Unavailable: excluded by the restriction"));
    assert!(narrowed.contains("Unavailable: excluded by the restriction"));
    assert_eq!(narrowed.matches("pin-slots").count(), free.matches("pin-slots").count() - (document.tiles.len() - 1));
    assert!(inspect(&document, &["slot:room-a"], Locale::De).contains("Nicht verfügbar: durch die Einschränkung ausgeschlossen"));
}
