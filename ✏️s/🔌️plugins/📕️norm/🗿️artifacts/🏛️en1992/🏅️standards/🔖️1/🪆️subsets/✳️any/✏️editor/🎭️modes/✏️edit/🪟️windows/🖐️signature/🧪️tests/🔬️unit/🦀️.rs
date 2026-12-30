use crate::modes::edit::windows::signature::*;
use semio_plugin::{TreeWindows, ViewModel};
use semio_s_artifact_norm_en1992_checks::evaluate_member;
use semio_s_artifact_norm_en1992_model::{BarLayer, En1992Snapshot, RcMember};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckReport};
use semio_ui_locale::{Locale, Terminology};

fn document() -> En1992Snapshot {
    En1992Snapshot::example(AnnexChoice::De)
}

pub(crate) fn report_of(document: &En1992Snapshot) -> CheckReport {
    let mut report = CheckReport::default();
    document.members.iter().for_each(|member| report.extend(evaluate_member(document, member)));
    report
}

pub(crate) fn render_text(render: impl Fn(&TreeWindows<'_>, Locale) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode>, locale: Locale) -> String {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let view = ViewModel::new(locale, Terminology::Native);
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(render(&TreeWindows::for_body(&view, "norm.en1992.test"), locale).expect("the window renders"))).expect("the window projects")
}

fn two_layer_member() -> RcMember {
    let mut member = document().members.into_iter().next().expect("a member");
    let first = member.longitudinal.first().cloned().unwrap_or_else(|| BarLayer { id: "L1".into(), diameter: 0.016, count: 4, position: semio_s_artifact_norm_en1992_model::BarPosition::Bottom, anchorage_length: 0.6, lap_length: 0.8, bond_condition: semio_s_artifact_norm_en1992_model::BondCondition::Good, aggregate_size: 0.016, lap_share: 1.0 });
    member.longitudinal = vec![BarLayer { id: "L1".into(), diameter: 0.016, count: 4, ..first.clone() }, BarLayer { id: "L2".into(), diameter: 0.012, count: 1, position: semio_s_artifact_norm_en1992_model::BarPosition::Top, ..first }];
    member
}

fn find<'a>(gestures: &'a [Gesture], id: &str) -> &'a Gesture {
    gestures.iter().find(|gesture| gesture.id == id).unwrap_or_else(|| panic!("gesture {id} in {:?}", gestures.iter().map(|g| &g.id).collect::<Vec<_>>()))
}

#[test]
fn bar_count_gestures_emit_set_field_on_the_layer_count() {
    let member = two_layer_member();
    let gestures = gestures(&member, Scope::Layout);
    let more = find(&gestures, "more-bars.L1");
    assert_eq!((more.action, more.path.as_str(), more.value.clone()), ("setField", format!("members[id={}].longitudinal[id=L1].count", member.id).as_str(), Some(Value::Number(5.0))));
    assert_eq!(find(&gestures, "fewer-bars.L1").value, Some(Value::Number(3.0)));
    assert!(gestures.iter().all(|gesture| gesture.id != "fewer-bars.L2"), "a layer never drops below one bar");
}

/// 🔢️ The largest count a document can hold offers fewer bars but no further one, in both scopes.
#[test]
fn a_layer_with_the_largest_count_offers_no_further_bar() {
    let mut member = two_layer_member();
    for (count, more) in [(u32::MAX, None), (u32::MAX - 1, Some(Value::Number(f64::from(u32::MAX)))), (0, Some(Value::Number(1.0)))] {
        member.longitudinal[0].count = count;
        for scope in [Scope::Layout, Scope::Tension] {
            let gestures = gestures(&member, scope);
            assert_eq!(gestures.iter().find(|gesture| gesture.id == "more-bars.L1").and_then(|gesture| gesture.value.clone()), more, "{count} {scope:?}");
            assert_eq!(gestures.iter().any(|gesture| gesture.id == "fewer-bars.L1"), count > 1, "{count} {scope:?}");
        }
    }
}

#[test]
fn diameter_gestures_step_through_the_catalogue_in_metres() {
    let gestures = gestures(&two_layer_member(), Scope::Layout);
    assert_eq!(find(&gestures, "larger-bar.L1").value, Some(Value::Number(0.02)));
    assert_eq!(find(&gestures, "smaller-bar.L1").value, Some(Value::Number(0.014)));
    assert!(find(&gestures, "larger-bar.L1").path.ends_with("[id=L1].diameter"));
}

#[test]
fn layer_gestures_insert_after_the_last_layer_and_remove_by_index() {
    let member = two_layer_member();
    let gestures = gestures(&member, Scope::Layout);
    let add = find(&gestures, "add-layer.L3");
    assert_eq!((add.action, add.index, add.path.as_str()), ("insertItem", Some(2), format!("members[id={}].longitudinal", member.id).as_str()));
    let Some(Value::Layer(record)) = &add.value else { panic!("a layer record") };
    assert!(record.contains(&("id", Scalar::Text("L3".into()))) && record.contains(&("count", Scalar::Number(1.0))));
    let remove = find(&gestures, "remove-layer.L2");
    assert_eq!((remove.action, remove.index, remove.value.clone()), ("removeItem", Some(1), None));
}

#[test]
fn the_last_remaining_layer_cannot_be_removed() {
    let mut member = two_layer_member();
    member.longitudinal.truncate(1);
    assert!(gestures(&member, Scope::Layout).iter().all(|gesture| gesture.action != "removeItem"));
}

#[test]
fn the_tension_scope_offers_only_changes_of_the_tension_layers() {
    let gestures = gestures(&two_layer_member(), Scope::Tension);
    assert!(gestures.iter().all(|gesture| gesture.action == "setField" && gesture.path.contains("[id=L1]")), "{gestures:?}");
}

#[test]
fn gestures_are_labelled_in_english_and_german() {
    let gestures = gestures(&two_layer_member(), Scope::Layout);
    assert_eq!(find(&gestures, "more-bars.L1").en, "L1: 4 → 5 bars");
    assert_eq!(find(&gestures, "more-bars.L1").de, "L1: 4 → 5 Stäbe");
    assert_eq!(find(&gestures, "remove-layer.L1").de, "Lage L1 entfernen");
}

/// 🫙️ A document without members; the default document is the worked example.
fn memberless() -> En1992Snapshot {
    En1992Snapshot { members: Vec::new(), ..En1992Snapshot::default() }
}

#[test]
fn the_member_in_focus_is_named_by_the_focus_or_is_the_first() {
    let document = document();
    let last = document.members.last().expect("a member").id.clone();
    assert_eq!(member_of(&document, Some(&format!("{last}:bar-0"))).map(|m| m.id.clone()), Some(last));
    assert_eq!(member_of(&document, Some("unknown")).map(|m| m.id.clone()), document.members.first().map(|m| m.id.clone()));
    assert!(member_of(&memberless(), None).is_none());
}

#[test]
fn an_empty_document_shows_the_hint_in_both_languages() {
    let empty = memberless();
    for (locale, text) in [(Locale::En, "no reinforced concrete member"), (Locale::De, "kein stahlbetonbauteil")] {
        let shown = render_text(|windows, locale| render("norm.en1992.test", &["rc-section"], Some(Scope::Layout), &empty, &CheckReport::default(), None, windows, locale, Some(crate::CONTROLLER_ID)), locale);
        assert!(shown.to_lowercase().contains(text), "{locale:?}: {shown}");
    }
}
