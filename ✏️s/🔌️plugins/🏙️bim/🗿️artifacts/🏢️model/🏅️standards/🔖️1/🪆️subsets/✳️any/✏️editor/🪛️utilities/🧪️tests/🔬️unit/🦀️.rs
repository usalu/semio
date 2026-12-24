use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::{plan, section, world};
use semio_s_artifact_bim_model_tests::editor::bim::terminology::BimLabels;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_viewer::editor::bim::entities::row_types::LabelOf;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::sheet;
#[allow(unused_imports)]
use semio_plugin::UtilityDefinition;
#[allow(unused_imports)]
use semio_plugin::UtilityRef;
use semio_s_artifact_bim_model_kit::editor::bim::utilities::{UTILITIES, for_window, definitions, DEFAULT_UTILITY, draws};

#[semio_framework_async_macros::async_test]
async fn every_utility_is_unique_and_armed_in_at_least_one_window() {
    let mut ids: Vec<&str> = UTILITIES.iter().map(|row| row.id).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), UTILITIES.len());
    assert!(UTILITIES.iter().all(|row| !row.windows.is_empty()));
}

#[semio_framework_async_macros::async_test]
async fn the_windows_accept_their_tools_and_the_schedule_none() {
    let sheet_only = UTILITIES.iter().filter(|row| row.windows == &[sheet::WINDOW_KIND_ID][..]).count();
    assert!(sheet_only > 0 && for_window(sheet::WINDOW_KIND_ID).len() > sheet_only, "the sheet has its own tools beside the shared ones");
    assert_eq!(for_window(plan::WINDOW_KIND_ID).len(), UTILITIES.len() - sheet_only, "the plan accepts every tool but the ones of the sheet");
    let mut in_section: Vec<String> = for_window(section::WINDOW_KIND_ID).iter().map(|utility| utility.as_str().to_string()).collect();
    in_section.sort();
    assert_eq!(in_section, ["curtain-cell", "curtain-grid", "dimension", "leader", DEFAULT_UTILITY, "text-note"], "the section accepts the select tool with its storey height handle, the two curtain wall tools and the annotations that need no element");
    assert!(for_window(world::WINDOW_KIND_ID).iter().any(|utility| utility.as_str() == "wall"));
    assert!(for_window("bim-edit-schedule").is_empty());
    assert_eq!(definitions().len(), UTILITIES.len());
}

#[semio_framework_async_macros::async_test]
async fn every_utility_has_an_english_and_a_german_label_and_the_hotkeys_are_a_letter_or_shift_or_alt_and_a_letter() {
    for row in UTILITIES {
        let (english, german) = ((row.label)(&BimLabels::NATIVE_EN), (row.label)(&BimLabels::NATIVE_DE));
        assert!(!english.as_str().is_empty() && !german.as_str().is_empty(), "{}", row.id);
        assert_eq!(row.keys.is_some(), row.arm.is_some(), "{}: a hotkey and its arming command come together", row.id);
        assert!(row.keys.is_none_or(|keys| {
            let letter = ["shift+", "alt+", "mod+"].iter().find_map(|prefix| keys.strip_prefix(prefix)).unwrap_or(keys);
            letter.len() == 1 && letter.chars().all(|ch| ch.is_ascii_lowercase())
        }), "{}", row.id);
    }
    let move_rotate_slab_walls_and_split = ["move", "rotate", "slab-walls", "split-wall"].map(|id| UTILITIES.iter().find(|row| row.id == id).and_then(|row| row.keys));
    assert_eq!(move_rotate_slab_walls_and_split, [Some("e"), Some("q"), Some("shift+s"), Some("shift+w")], "the tools the audit found without a key have one");
    assert!(draws("wall") && !draws(DEFAULT_UTILITY));
}

/// 🚦️ No utility greys out the rail: each only says what a click in the drawing does, and arming another tool or running a command during a gesture is how a gesture is left.
#[semio_framework_async_macros::async_test]
async fn no_utility_blocks_the_window_actions() {
    assert_eq!(definitions().iter().filter(|utility| !utility.allows_actions_while_active).map(|utility| utility.id.clone()).collect::<Vec<_>>(), Vec::<String>::new());
}
