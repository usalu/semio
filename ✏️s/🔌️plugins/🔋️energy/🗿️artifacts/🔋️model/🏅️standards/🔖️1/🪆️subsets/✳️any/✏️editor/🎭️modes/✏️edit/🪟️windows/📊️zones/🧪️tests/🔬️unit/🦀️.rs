use super::*;

#[semio_framework_async_macros::async_test]
async fn definition_declares_a_table_window_keeping_the_kit_action() {
    let def = definition();
    assert_eq!(def.id, WINDOW_KIND_ID);
    assert_eq!(def.body_key, BODY_KEY);
    assert!(def.actions.iter().any(|action| action.id == "set-cell"), "the kit's own edit action must survive");
    assert_eq!(def.actions.len(), 1 + actions().len());
}

#[semio_framework_async_macros::async_test]
async fn every_authored_action_is_localized_in_english_and_german() {
    for action in actions() {
        assert!(
            semio_ui_locale::Terminology::ALL.iter().all(|&terminology| action.label.resolve(terminology, semio_ui_locale::Locale::En) != action.label.resolve(terminology, semio_ui_locale::Locale::De)),
            "action {} is not really translated",
            action.id
        );
        for arg in &action.args {
            assert!(
                semio_ui_locale::Terminology::ALL.iter().all(|&terminology| arg.label.resolve(terminology, semio_ui_locale::Locale::En) != arg.label.resolve(terminology, semio_ui_locale::Locale::De)),
                "arg {} of action {} is not really translated",
                arg.id,
                action.id
            );
        }
    }
}

/// 🏠️ One zone row of the table under test.
fn zone(id: u32, name: &str) -> crate::model::Zone {
    crate::model::Zone { id: crate::model::EntityId(id), name: name.into(), volume_m3: 129.6, multiplier: 1, conditioned: true, part_of_total_floor_area: true }
}

/// 📊️ The table's row records, read the way both hosts read them: the scene spine with its paged `rows` lane merged back in.
fn rows(table: &BuiltNode) -> Vec<serde_json::Value> {
    let scene = semio_plugin::artifact_app_laws::built_surface_scene::<semio_plugin::TableScene>(table).expect("the table scene decodes");
    serde_json::from_str(&scene.rows_json).expect("the rows lane is JSON")
}

#[semio_framework_async_macros::async_test]
async fn render_lists_one_row_per_zone() {
    let empty = render(&EnergyModelSnapshot::empty().unwrap(), crate::editor_config::display_units::UnitSystem::Si, semio_ui_locale::Locale::En).expect("the empty table window assembles");
    assert_eq!(empty.key.as_str(), WINDOW_KIND_ID);
    assert!(rows(&empty).is_empty());
    let model = crate::model::Model { zones: vec![zone(1, "Ground floor"), zone(2, "Attic")], ..crate::model::Model::default() };
    let document = EnergyModelSnapshot::from_model(&model).expect("admissible fixture model");
    let rows = rows(&render(&document, crate::editor_config::display_units::UnitSystem::Si, semio_ui_locale::Locale::En).expect("the table window assembles"));
    assert_eq!(rows.len(), 2);
    assert_eq!((rows[0]["0"].as_str(), rows[0]["1"].as_str()), (Some("1"), Some("Ground floor")));
    assert_eq!((rows[1]["0"].as_str(), rows[1]["1"].as_str()), (Some("2"), Some("Attic")));
}

#[semio_framework_async_macros::async_test]
async fn headers_and_values_are_told_in_the_readers_language() {
    let model = crate::model::Model { zones: vec![zone(1, "Attic")], ..crate::model::Model::default() };
    let document = EnergyModelSnapshot::from_model(&model).expect("admissible fixture model");
    for (locale, header, volume, yes) in [(semio_ui_locale::Locale::En, "Conditioned", "129.6", "Yes"), (semio_ui_locale::Locale::De, "Konditioniert", "129,6", "Ja")] {
        assert_eq!(columns(locale)[4], header);
        let rows = rows(&render(&document, crate::editor_config::display_units::UnitSystem::Si, locale).expect("the table window assembles"));
        assert_eq!((rows[0]["2"].as_str(), rows[0]["4"].as_str(), rows[0]["5"].as_str()), (Some(volume), Some(yes), Some(yes)));
    }
}
