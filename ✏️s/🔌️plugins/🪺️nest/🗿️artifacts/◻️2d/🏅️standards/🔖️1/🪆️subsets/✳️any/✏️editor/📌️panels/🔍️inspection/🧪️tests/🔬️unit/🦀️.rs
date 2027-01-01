//! 🧪️ What the inspector shows for each selection.

use super::*;
use semio_ui_locale::Terminology;

#[test]
fn every_selection_kind_renders() {
    let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let document = crate::examples::cabinet_panels::document();
    let part = format!("part:{}", document.parts[0].id);
    let stock = format!("stock:{}", document.stock[0].id);
    assert_eq!(inspected(&document, &[]), Inspected::Rules);
    assert_eq!(inspected(&document, std::slice::from_ref(&part)), Inspected::Part(document.parts[0].id.clone()));
    assert_eq!(inspected(&document, std::slice::from_ref(&stock)), Inspected::Stock(document.stock[0].id.clone()));
    for locale in [Locale::En, Locale::De] {
        for selection in [Vec::new(), vec![part.clone()], vec![stock.clone()]] {
            let tree = render(&document, &selection, &ViewModel::new(locale, Terminology::Native)).expect("inspector");
            semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(tree)).expect("projects");
        }
    }
}

#[test]
fn solver_modes_and_process_flags_have_localized_choices() {
    let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: Vec<serde_json::Value> = serde_json::from_str(include_str!("../🧫️fixtures/solver-choices.json")).unwrap();
    let mut document = crate::examples::cabinet_panels::document();
    for enabled in [false, true] {
        document.rules.linear = enabled.then(|| crate::schema::snapshot::Nest2dLinearSnapshot {
            curve: vec![[0.0, 0.0], [20.0, 0.0]], ..Default::default()
        });
        document.rules.part_in_hole = enabled;
        document.rules.common_line = enabled;
        document.rules.guillotine = enabled;
        for (locale, lang, label_column) in [(Locale::En, "en", 1), (Locale::De, "de", 2)] {
            let rows = rows(&document, &[], locale).unwrap();
            for entry in &fixture {
                let key = format!("nest-nest2d-inspector.{}.control", entry["field"].as_str().unwrap());
                let control = rows.iter().flat_map(|row| row.children.iter()).find(|node| node.key.as_str() == key).unwrap();
                let ui::Component::Select(select) = &control.component else { panic!("solver choice") };
                assert_eq!(select.value.as_str(), enabled.to_string());
                assert_eq!(control.accessibility.label.as_ref(), Some(&label(entry[lang].as_str().unwrap()).unwrap()));
                for (choice, item) in entry["choices"].as_array().unwrap().iter().zip(select.items.iter()) {
                    assert_eq!(item.value.as_str(), choice[0].as_str().unwrap());
                    assert_eq!(item.label, label(choice[label_column].as_str().unwrap()).unwrap());
                }
                assert_eq!(select.items.len(), 2);
                assert!(control.bindings.iter().any(|binding| binding.trigger == ui::Trigger::Change));
            }
        }
    }
}

#[test]
fn curve_priority_is_only_visible_in_curve_mode() {
    use crate::schema::snapshot::{Nest2dLinearPriority, Nest2dLinearSnapshot};

    let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/curve-priority.json")).unwrap();
    let key = format!("nest-nest2d-inspector.{}.control", fixture["field"].as_str().unwrap());
    let mut document = crate::examples::cabinet_panels::document();
    let sheet_rows = rows(&document, &[], Locale::En).unwrap();
    assert!(!sheet_rows.iter().flat_map(|row| row.children.iter()).any(|node| node.key.as_str() == key));
    document.rules.linear = Some(Nest2dLinearSnapshot {
        priority: Nest2dLinearPriority::ShortestFirst,
        curve: vec![[0.0, 0.0], [20.0, 0.0]],
        ..Default::default()
    });
    for (locale, lang, label_column) in [(Locale::En, "en", 1), (Locale::De, "de", 2)] {
        let rows = rows(&document, &[], locale).unwrap();
        let control = rows.iter().flat_map(|row| row.children.iter()).find(|node| node.key.as_str() == key).unwrap();
        let ui::Component::Select(select) = &control.component else { panic!("Curve processing order") };
        assert_eq!(select.value.as_str(), "ShortestFirst");
        assert_eq!(control.accessibility.label.as_ref(), Some(&label(fixture[lang].as_str().unwrap()).unwrap()));
        let choices = fixture["choices"].as_array().unwrap();
        assert_eq!(select.items.len(), choices.len());
        for (choice, item) in choices.iter().zip(select.items.iter()) {
            assert_eq!(item.value.as_str(), choice[0].as_str().unwrap());
            assert_eq!(item.label, label(choice[label_column].as_str().unwrap()).unwrap());
        }
        assert!(control.bindings.iter().any(|binding| binding.trigger == ui::Trigger::Change));
    }
}

#[test]
fn solver_scope_explains_sheet_settings_in_curve_mode() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/solver-scope.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let curve = case["curve"].as_bool().unwrap();
        for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
            assert_eq!(sheet_scope_hint(curve, locale), case[key].as_str());
        }
    }
}

#[test]
fn linear_target_inspector_renders_in_both_languages() {
    let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut document = crate::examples::cabinet_panels::document();
    document.rules.linear = Some(crate::schema::snapshot::Nest2dLinearSnapshot { curve: vec![[0.0, 0.0], [20.0, 0.0], [20.0, 20.0]], ..Default::default() });
    let selection = vec!["linear:target".to_string()];
    assert_eq!(inspected(&document, &selection), Inspected::Rules);
    for locale in [Locale::En, Locale::De] {
        let tree = render(&document, &selection, &ViewModel::new(locale, Terminology::Native)).expect("linear target inspector");
        semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(tree)).expect("projects");
    }
}

#[test]
fn stock_inspector_shows_each_margin() {
    let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut document = crate::examples::cabinet_panels::document();
    let stock = &mut document.stock[0];
    stock.margin.left = 1.0;
    stock.margin.right = 2.0;
    stock.margin.top = 3.0;
    stock.margin.bottom = 4.0;
    let selection = vec![format!("stock:{}", stock.id)];
    for locale in [Locale::En, Locale::De] {
        let rows = rows(&document, &selection, locale).unwrap();
        for (name, value) in [("marginLeft", "1"), ("marginRight", "2"), ("marginTop", "3"), ("marginBottom", "4")] {
            let key = format!("nest-nest2d-inspector.{name}.control");
            let control = rows.iter().flat_map(|row| row.children.iter()).find(|node| node.key.as_str() == key).unwrap();
            let ui::Component::Input(input) = &control.component else { panic!("margin input") };
            assert_eq!(input.value.as_ref(), value);
            assert!(!control.bindings.is_empty());
        }
    }
}

#[test]
fn stock_geometry_commits_numeric_drafts() {
    let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../🧪️tests/🧫️fixtures/geometry-commit.json")).unwrap();
    let document = crate::examples::cabinet_panels::document();
    let selection = [format!("stock:{}", document.stock[0].id)];
    for locale in [Locale::En, Locale::De] {
        let rows = rows(&document, &selection, locale).unwrap();
        for case in fixture["cases"].as_array().unwrap().iter().filter(|case| case["dimension"] == "2d") {
            let name = case["field"].as_str().unwrap();
            let key = format!("nest-nest2d-inspector.{name}.control");
            let control = rows.iter().flat_map(|row| row.children.iter()).find(|node| node.key.as_str() == key).unwrap();
            let ui::Component::Input(input) = &control.component else { panic!("geometry input") };
            let commit = case["trigger"] == "commit";
            assert_eq!(input.commit.as_ref().map(|value| value.as_str()), if commit { case["commitMode"].as_str() } else { None });
            assert_eq!(control.bindings.iter().next().unwrap().trigger, if commit { ui::Trigger::Commit } else { ui::Trigger::Change });
        }
    }
}

#[test]
fn inventory_quantities_commit_numeric_drafts() {
    let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/stock-quantity-commit.json")).unwrap();
    let mut document = crate::examples::cabinet_panels::document();
    let quantity = fixture["initial"].as_u64().unwrap() as u32;
    document.parts[0].quantity = quantity;
    document.stock[0].quantity = quantity;
    document.rules.linear = Some(crate::schema::snapshot::Nest2dLinearSnapshot {
        priority: Default::default(),
        curve: vec![[0.0, 0.0], [20.0, 0.0]],
        elements: (0..quantity).map(|copy| crate::schema::snapshot::Nest2dLinearElement {
            part_id: "curve-segment".into(), copy, start: [0.0, 0.0], end: [1.0, 0.0], pinned_distance: None,
        }).collect(),
        gap: 0.0,
    });
    for (selection, id) in [
        (format!("part:{}", document.parts[0].id), "quantity"),
        (format!("stock:{}", document.stock[0].id), "quantity"),
        (crate::scene::interaction::linear_id("curve-segment", 0), "linear-group-Quantity"),
    ] {
        let key = format!("nest-nest2d-inspector.{id}.control");
        for locale in [Locale::En, Locale::De] {
            let rows = rows(&document, std::slice::from_ref(&selection), locale).unwrap();
            let control = rows.iter().flat_map(|row| row.children.iter()).find(|node| node.key.as_str() == key).unwrap();
            let ui::Component::Input(input) = &control.component else { panic!("quantity input") };
            assert_eq!(input.kind, ui::InputKind::Number);
            assert_eq!(input.value.as_str(), quantity.to_string());
            assert_eq!(input.commit.as_ref().map(|text| text.as_str()), fixture["commit"].as_str());
            let bindings: Vec<_> = control.bindings.iter().map(|binding| binding.trigger).collect();
            assert_eq!(bindings, [ui::Trigger::Commit]);
            let remove = &fixture["removeCurveGroup"];
            let remove_key = format!("nest-nest2d-inspector.{}", remove["id"].as_str().unwrap());
            let removal = rows.iter().find(|row| row.key.as_str() == remove_key);
            if id == "linear-group-Quantity" {
                let expected = action_row(remove["id"].as_str().unwrap(), remove[if locale == Locale::En { "en" } else { "de" }].as_str().unwrap(),
                    "change-rules", &[("field", "linearGroupQuantity:curve-segment"), ("value", remove["value"].as_str().unwrap())]).unwrap();
                assert_eq!(removal.unwrap().component, expected.component);
            } else {
                assert!(removal.is_none());
            }
        }
    }
}

#[test]
fn part_and_stock_inspectors_show_grain_directions() {
    let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut document = crate::examples::cabinet_panels::document();
    document.parts[0].grain_degrees = Some(15.0);
    document.stock[0].grain_degrees = Some(90.0);
    for (selection, expected) in [(format!("part:{}", document.parts[0].id), "15"), (format!("stock:{}", document.stock[0].id), "90")] {
        for locale in [Locale::En, Locale::De] {
            let rows = rows(&document, std::slice::from_ref(&selection), locale).unwrap();
            let control = rows.iter().flat_map(|row| row.children.iter()).find(|node| node.key.as_str() == "nest-nest2d-inspector.grainDegrees.control").unwrap();
            let ui::Component::Input(input) = &control.component else { panic!("grain input") };
            assert_eq!(input.value.as_ref(), expected);
            assert!(!control.bindings.is_empty());
        }
    }
}

#[test]
fn stock_inspector_shows_remnant_status() {
    let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut document = crate::examples::cabinet_panels::document();
    let selection = vec![format!("stock:{}", document.stock[0].id)];
    for value in [false, true] {
        document.stock[0].remnant = value;
        for locale in [Locale::En, Locale::De] {
            let rows = rows(&document, &selection, locale).unwrap();
            let control = rows.iter().flat_map(|row| row.children.iter()).find(|node| node.key.as_str() == "nest-nest2d-inspector.remnant.control").unwrap();
            let ui::Component::Input(input) = &control.component else { panic!("remnant input") };
            assert_eq!(input.value.as_ref(), value.to_string());
            assert!(!control.bindings.is_empty());
        }
    }
}

#[test]
fn stock_inspector_exposes_holes_and_zones() {
    let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let document = crate::examples::cabinet_panels::document();
    let selection = vec![format!("stock:{}", document.stock[0].id)];
    for locale in [Locale::En, Locale::De] {
        let rows = rows(&document, &selection, locale).unwrap();
        for name in ["holes", "zones"] {
            let key = format!("nest-nest2d-inspector.{name}.control");
            let control = rows.iter().flat_map(|row| row.children.iter()).find(|node| node.key.as_str() == key).unwrap();
            let ui::Component::Input(input) = &control.component else { panic!("geometry input") };
            assert_eq!(input.value.as_ref(), "[]");
            assert!(!control.bindings.is_empty());
        }
    }
}

#[test]
fn part_inspector_shows_optional_minimum_grade() {
    let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut document = crate::examples::cabinet_panels::document();
    let selection = vec![format!("part:{}", document.parts[0].id)];
    for (grade, expected) in [(None, ""), (Some(2), "2")] {
        document.parts[0].minimum_grade = grade;
        for locale in [Locale::En, Locale::De] {
            let rows = rows(&document, &selection, locale).unwrap();
            let control = rows.iter().flat_map(|row| row.children.iter()).find(|node| node.key.as_str() == "nest-nest2d-inspector.minimumGrade.control").unwrap();
            let ui::Component::Input(input) = &control.component else { panic!("minimum grade input") };
            assert_eq!(input.value.as_ref(), expected);
            assert!(!control.bindings.is_empty());
        }
    }
}

#[test]
fn part_inspector_preserves_missing_allowed_stock_ids() {
    let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut document = crate::examples::cabinet_panels::document();
    let selection = vec![format!("part:{}", document.parts[0].id)];
    document.parts[0].allowed_stock_ids = vec!["removed-sheet".into()];
    for locale in [Locale::En, Locale::De] {
        let rows = rows(&document, &selection, locale).unwrap();
        let control = rows.iter().flat_map(|row| row.children.iter())
            .find(|node| node.key.as_str() == "nest-nest2d-inspector.allowedStockIds.control").unwrap();
        let ui::Component::Input(input) = &control.component else { panic!("allowed stock input") };
        assert_eq!(input.value.as_ref(), r#"["removed-sheet"]"#);
        assert!(!control.bindings.is_empty());
    }
}

#[test]
fn outline_point_focus_and_coordinates_share_the_guarded_stock_edit() {
    use crate::schema::snapshot::{Nest2dContour, Nest2dLineSegment, Nest2dSegment};
    let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/outline-point.json")).unwrap();
    let text = |name| fixture[name].as_str().unwrap();
    let point = |value: &serde_json::Value| [value[0].as_f64().unwrap(), value[1].as_f64().unwrap()];
    let points = fixture["points"].as_array().unwrap();
    let mut document = crate::examples::cabinet_panels::document();
    document.stock[0].id = text("stockId").into();
    document.stock[0].outline = Nest2dStockOutline::Contour(Nest2dContour {
        start: point(&points[0]), segments: points[1..].iter().map(|value| Nest2dSegment::Line(Nest2dLineSegment { to: point(value) })).collect(),
    });
    let Some(Ok(OutlinePointCommand::Select(id))) = OutlinePointCommand::parse(&document, text("stockId"), "contourAnchor", text("focus")) else { panic!("outline point selection") };
    assert_eq!(id, text("selection"));
    assert_eq!(inspected(&document, std::slice::from_ref(&id)), Inspected::Stock(text("stockId").into()));
    assert_eq!(super::super::artifact::granularity(&id), "stock");
    for locale in [Locale::En, Locale::De] {
        let rows = rows(&document, std::slice::from_ref(&id), locale).unwrap();
        for (name, value) in [("contourAnchor", "2"), ("contourAnchorX", "20"), ("contourAnchorY", "0")] {
            let key = format!("nest-nest2d-inspector.{name}.control");
            let control = rows.iter().flat_map(|row| row.children.iter()).find(|node| node.key.as_str() == key).unwrap();
            let ui::Component::Input(input) = &control.component else { panic!("outline point input") };
            assert_eq!(input.value.as_ref(), value);
            assert!(control.bindings.iter().any(|binding| binding.trigger == ui::Trigger::Commit));
        }
    }

    let Some(Ok(OutlinePointCommand::Move(Some(Nest2dMutation::MoveStockAnchor(edit))))) =
        OutlinePointCommand::parse(&document, &id, text("axis"), text("value")) else { panic!("guarded outline edit") };
    assert_eq!(edit.edit.point.expected, point(&points[1]));
    assert_eq!(edit.edit.point.replacement, point(&fixture["expected"]));
    assert!(matches!(OutlinePointCommand::parse(&document, &id, text("axis"), "20"), Some(Ok(OutlinePointCommand::Move(None)))));
    for (field, key, target) in [("contourAnchor", "invalidFocus", text("stockId")), (text("axis"), "invalidValue", &id)] {
        for value in fixture[key].as_array().unwrap() {
            assert!(matches!(OutlinePointCommand::parse(&document, target, field, value.as_str().unwrap()), Some(Err(_))));
        }
    }
}
