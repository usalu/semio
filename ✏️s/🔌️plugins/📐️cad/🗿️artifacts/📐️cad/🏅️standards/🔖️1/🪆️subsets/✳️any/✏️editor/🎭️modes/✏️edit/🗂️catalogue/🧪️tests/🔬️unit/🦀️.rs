use super::*;
use semio_plugin::IconName;

/// 🧾️ The rows of one catalogue as `(category id, row id, label, pressed)`.
fn rows(catalogue: &WindowMeasure) -> Vec<(String, String, String, bool)> {
    let WindowMeasure::Group { children, .. } = catalogue else { panic!("a catalogue is a group") };
    children
        .iter()
        .flat_map(|category| {
            let WindowMeasure::Group { id, children, .. } = category else { panic!("a category is a group") };
            children.iter().map(move |row| {
                let WindowMeasure::Toggle { id: row_id, label, pressed, .. } = row else { panic!("a row is a toggle") };
                (id.clone(), row_id.clone(), label.clone().unwrap_or_default(), *pressed)
            })
        })
        .collect()
}

#[test]
fn every_tool_of_every_view_is_listed_once_in_a_category_with_an_icon_of_the_set() {
    for pane in CadPaneId::all() {
        let listed = rows(&cad_window_catalogue(pane, &CadWindowView::default(), Terminology::Native, Locale::De));
        for tool in cad_window_tools(pane) {
            assert_eq!(listed.iter().filter(|row| row.1 == cad_catalogue_row_id(&tool.id)).count(), 1, "{pane:?} {}", tool.id);
            assert!(IconName::from_str(cad_tool_icon(&tool.id)).is_some(), "{}: {}", tool.id, cad_tool_icon(&tool.id));
        }
    }
    for command in COMMANDS {
        assert!(IconName::from_str(command.icon).is_some(), "{}: {}", command.action, command.icon);
    }
}

#[test]
fn categories_keep_their_order_and_the_state_names_the_running_tool_and_the_rows_without_a_selection() {
    let listed = rows(&cad_window_catalogue(CadPaneId::Shape, &CadWindowView::default(), Terminology::Native, Locale::En));
    let mut shown: Vec<String> = listed.iter().map(|row| row.0.clone()).collect();
    shown.dedup();
    let ordered: Vec<String> = CAD_CATALOGUE_GROUPS.iter().map(|(id, _, _)| cad_catalogue_row_id(id)).filter(|id| shown.contains(id)).collect();
    assert_eq!(shown, ordered);
    assert!(listed.iter().any(|row| row.1 == cad_catalogue_row_id("setDisplayMode.shadedEdges") && row.3), "the display mode in use is marked");
    let WindowEngagementControl::CatalogueState { running, disabled, reason, .. } = cad_window_catalogue_state(Some("primitive.box"), 0, Terminology::Native, Locale::En) else { panic!("a catalogue state") };
    assert_eq!(running.as_deref(), Some("primitive.box"));
    assert!(disabled.contains(&cad_catalogue_row_id("deleteObject")) && !disabled.contains(&cad_catalogue_row_id("paste")));
    assert_eq!(reason.as_deref(), Some("Select an object first"));
    let WindowEngagementControl::CatalogueState { disabled, reason, .. } = cad_window_catalogue_state(None, 2, Terminology::Native, Locale::En) else { panic!("a catalogue state") };
    assert!(disabled.is_empty() && reason.is_none());
}

#[test]
fn the_draw_category_lists_curves_before_surfaces_before_solids() {
    let listed = rows(&cad_window_catalogue(CadPaneId::Shape, &CadWindowView::default(), Terminology::Native, Locale::En));
    let draw = cad_catalogue_row_id("draw");
    let ranks: Vec<u8> = listed.iter().filter(|row| row.0 == draw).map(|row| cad_tool_kind_rank(row.1.strip_prefix(CATALOGUE_MEASURE_ID).and_then(|id| id.strip_prefix('.')).expect("a catalogue row"))).collect();
    assert!(ranks.windows(2).all(|pair| pair[0] <= pair[1]), "{ranks:?}");
    assert!(ranks.contains(&0) && ranks.contains(&1) && ranks.contains(&2));
}

#[test]
fn every_export_format_has_one_row_in_both_languages_that_asks_for_it() {
    for (locale, word) in [(Locale::En, "Export "), (Locale::De, " exportieren")] {
        let listed = rows(&cad_window_catalogue(CadPaneId::Shape, &CadWindowView::default(), Terminology::Native, locale));
        for format in cad_export_formats() {
            let found: Vec<_> = listed.iter().filter(|row| row.1 == cad_catalogue_row_id(&format!("saveCurrent.{}", format.id))).collect();
            assert_eq!(found.len(), 1, "{}", format.id);
            assert_eq!(found[0].0, cad_catalogue_row_id("file"));
            assert!(found[0].2.contains(word), "{}", found[0].2);
        }
    }
}
