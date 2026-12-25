//! 🧪️ The 3d inspector renders every selection kind in both languages and offers the batch actions for slots.

use super::*;

fn inspect(document: &Wfc3dSnapshot, selected: &[&str], locale: Locale) -> String {
    inspect_over(&Wfc3dTransient::default(), document, selected, locale)
}

fn inspect_over(transient: &Wfc3dTransient, document: &Wfc3dSnapshot, selected: &[&str], locale: Locale) -> String {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let selected: Vec<String> = selected.iter().map(|target| (*target).to_owned()).collect();
    let view = ViewModel::new(locale, semio_ui_locale::Terminology::Native);
    let node = render(document, &view, &Wfc3dInspection { transient, live: None, selected: &selected, view_mode: "all", neighbour_depth: 1 }).expect("the inspector renders");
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
    let solved = Wfc3dTransient { cells: "AAAAAAAA".into(), ..Default::default() };
    let body = inspect_over(&solved, &crate::examples::two_room_corridor::snapshot(), &["slot:room-a"], Locale::En);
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

/// 🗝️ With nothing selected the inspector explains every shape and sign of the 3D views, in both languages.
#[test]
fn the_summary_explains_the_three_d_encoding_in_both_languages() {
    let document = crate::examples::two_room_corridor::snapshot();
    let en = inspect(&document, &[], Locale::En);
    let de = inspect(&document, &[], Locale::De);
    for (english, german) in [("Reading the graph", "Den Graphen lesen"), ("Cube in a wire cage", "Würfel im Drahtkäfig"), ("Dot above the box", "Punkt über dem Kasten"), ("Cross and ✕ ↶", "Kreuz und ✕ ↶"), ("Thick bar", "Dicker Balken")] {
        assert!(en.contains(english), "{english}");
        assert!(de.contains(german), "{german}");
    }
}

/// 🧭️ The candidate list says that it is the propagated domain before any search.
#[test]
fn the_candidate_list_states_its_basis() {
    let document = crate::examples::two_room_corridor::snapshot();
    assert!(inspect(&document, &["slot:room-a"], Locale::En).contains("after propagation, before any search"));
    assert!(inspect(&document, &["slot:room-a"], Locale::De).contains("nach der Propagation übrig lassen, vor jeder Suche"));
}

/// 🌊️ A slot the running search narrowed is named as such on its neighbours.
#[test]
fn a_narrowed_neighbour_is_marked() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let document = crate::examples::two_room_corridor::snapshot();
    let live = Wfc3dFillTickPayload { wave: document.slots.iter().map(|slot| slot.id.clone()).collect(), ..Wfc3dFillTickPayload::default() };
    let transient = Wfc3dTransient::default();
    let selected = vec!["slot:room-a".to_owned()];
    let view = ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native);
    let node = render(&document, &view, &Wfc3dInspection { transient: &transient, live: Some(&live), selected: &selected, view_mode: "all", neighbour_depth: 1 }).expect("the inspector renders");
    let body = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("the fixture tree projects");
    assert!(body.contains("narrowed just now"));
}

/// ➕️ More candidates than one row names: the rest is counted, and none of them reads as ruled out.
#[test]
fn candidates_beyond_the_named_ones_are_counted_never_ruled_out() {
    let mut document = crate::examples::two_room_corridor::snapshot();
    let tile = document.tiles[0].clone();
    let ids: Vec<String> = (0..12).map(|index| format!("tile-{index:02}")).collect();
    document.tiles = ids.iter().map(|id| crate::schema::snapshot::Tile { id: id.clone(), label: None, ..tile.clone() }).collect();
    document.rules = ids.iter().enumerate().flat_map(|(first, a)| ids[first..].iter().map(move |b| GraphRule { id: format!("{a}+{b}"), tile_a_id: a.clone(), tile_b_id: b.clone(), relation: None, allowed: true })).collect();
    for slot in &mut document.slots {
        slot.pinned_tile_id = None;
        slot.restricted_tile_ids = Vec::new();
    }
    for (locale, rest) in [(Locale::En, "tile-07, and 4 more"), (Locale::De, "tile-07, und 4 weitere")] {
        let body = inspect(&document, &["slot:room-a"], locale);
        assert!(body.contains(rest), "{rest}");
        assert!(ids.iter().all(|id| body.contains(id.as_str())), "every tile has its own candidate row");
        for excluded in ["Excluded by", "Unavailable", "ausgeschlossen"] {
            assert!(!body.contains(excluded), "{excluded}");
        }
    }
}

/// ↩️ A slot the search contradicted and already rewound never reads as contradicted beside a count as if nothing fit.
#[test]
fn a_rewound_contradiction_reads_with_its_count() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let document = crate::examples::two_room_corridor::snapshot();
    let transient = Wfc3dTransient::default();
    let selected = vec!["slot:room-a".to_owned()];
    for (count, locale, expected, absent) in [
        (2, Locale::En, "Contradicted, taken back · 2 possible again", "Contradiction at"),
        (2, Locale::De, "Widerspruch, zurückgenommen · 2 wieder möglich", "Widerspruch bei"),
        (0, Locale::En, "Contradiction", "possible again"),
    ] {
        let live = Wfc3dFillTickPayload { conflict: Some("room-a".into()), counts: [("room-a".to_owned(), count)].into(), ..Wfc3dFillTickPayload::default() };
        let view = ViewModel::new(locale, semio_ui_locale::Terminology::Native);
        let node = render(&document, &view, &Wfc3dInspection { transient: &transient, live: Some(&live), selected: &selected, view_mode: "all", neighbour_depth: 1 }).expect("the inspector renders");
        let body = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("the fixture tree projects");
        assert!(body.contains(expected), "{expected}");
        assert!(!body.contains(absent), "{absent}");
    }
}

/// 🗝️ Keeping is offered only while a solve shows tiles, with or without a selection.
#[test]
fn keeping_is_offered_only_with_a_solve_to_keep() {
    let document = crate::examples::two_room_corridor::snapshot();
    let solved = Wfc3dTransient { cells: "AAAAAAAA".into(), ..Default::default() };
    for selected in [Vec::new(), vec!["slot:room-a"]] {
        assert!(!inspect(&document, &selected, Locale::En).contains("keep-preview"), "{selected:?}");
        assert!(inspect_over(&solved, &document, &selected, Locale::En).contains("keep-preview"), "{selected:?}");
    }
}

/// 🧩️ A contradiction says which pins hold the slot that nothing fits.
#[test]
fn a_contradiction_names_its_cause() {
    let mut document = crate::examples::two_room_corridor::snapshot();
    let tile = document.tiles[0].id.clone();
    let (from, to) = (document.edges[0].from_slot_id.clone(), document.edges[0].to_slot_id.clone());
    for slot in &mut document.slots {
        slot.pinned_tile_id = (slot.id == from || slot.id == to).then(|| tile.clone());
    }
    document.rules.push(crate::schema::snapshot::GraphRule { id: "zz-deny".into(), tile_a_id: tile.clone(), tile_b_id: tile, relation: None, allowed: false });
    let en = inspect(&document, &[], Locale::En);
    assert!(en.contains("release one or change a rule") && en.contains(&from), "{en}");
    assert!(inspect(&document, &[], Locale::De).contains("eine lösen oder eine Regel ändern"));
}
