use semio_plugin::{TreeWindowRequest, ViewModel};
use crate::*;
use semio_framework_value::DslValue;
use super::{entries_section, fit_surface, node_count, render_node, selected_title, shown_in, InspectorContext, PROPERTIES_NODE_LIMIT};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult, ClauseId, LocalizedCopy, Quantity, QuantityKind, Remedy, SubjectRef};

#[path = "../../../../🧪️tests/🔬️picker-choices/🖱️reach/🦀️.rs"]
mod reach;

const PICKER_ENTRIES: &str = include_str!("../🧫️fixtures/🎚️picker-entries/🔣️.json");
const GOLDEN: &str = include_str!("../🔮️oracles/🔣️.json");

fn project(node: BuiltNode) -> String {
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(node)).expect("projection")
}

fn number(value: f64) -> DslValue {
    DslValue::float(value)
}

fn text(value: &str) -> DslValue {
    DslValue::String(value.into())
}

const KINDS: &[NormFieldChoice] = &[NormFieldChoice { value: "beam", label_en: "Beam", label_de: "Träger" }, NormFieldChoice { value: "column", label_en: "Column", label_de: "Stütze" }];
const BENDING: ClauseRef = ClauseRef { family: "EN 1993-1-1", part: "6", section: "6.2.5" };

fn member_meta(path: &str) -> Option<FieldSpec> {
    match path {
        path if path == "members" || path.starts_with("members[") && path.ends_with(']') => Some(FieldSpec { read_only: true, can_insert: path == "members", can_remove: true, ..FieldSpec::new("Members", "Bauteile") }),
        "members[].length" => Some(FieldSpec { range: Some(FieldRange::new(0.001, 0.5)), soft_range: Some(FieldRange::new(0.001, 0.1)), step: Some(0.001), help: Some(FieldLabel::new("Span between the supports", "Stützweite zwischen den Auflagern")), clause: Some(BENDING), ..FieldSpec::quantity("Length", "Länge", UnitId::Metre) }),
        "members[].kind" => Some(FieldSpec::choice("Kind", "Art", KINDS)),
        "members[].count" => Some(FieldSpec { kind: FieldKind::Int, ..FieldSpec::new("Count", "Anzahl") }),
        "members[].active" => Some(FieldSpec { kind: FieldKind::Bool, ..FieldSpec::new("Active", "Aktiv") }),
        "members[].force" => Some(FieldSpec { ndp: Some(NdpRef { id: None, symbol: "γ_M0", clause: BENDING, default: Some(100_000.0) }), ..FieldSpec::quantity("Force", "Kraft", UnitId::Newton) }),
        "members[].angle" => Some(FieldSpec { kind: FieldKind::Angle, ..FieldSpec::new("Angle", "Winkel") }),
        "members[].ratio" => Some(FieldSpec { kind: FieldKind::Percent, ..FieldSpec::new("Ratio", "Anteil") }),
        "members[].sectionId" => Some(FieldSpec { kind: FieldKind::EntityRef { to: "sections" }, ..FieldSpec::new("Section", "Querschnitt") }),
        "members[].advanced" => Some(FieldSpec { tier: Tier::Advanced, ..FieldSpec::new("Advanced", "Erweitert") }),
        "members[].columnWidth" => Some(FieldSpec { visible_if: Some(Predicate { path: "kind", op: PredicateOp::Equals, value: "column" }), ..FieldSpec::quantity("Column width", "Stützenbreite", UnitId::Metre) }),
        _ => None,
    }
}

fn document() -> DslValue {
    DslValue::object([
        ("annex".into(), text("De")),
        ("sections".into(), DslValue::Array(vec![DslValue::object([("id".into(), text("ipe200")), ("name".into(), text("IPE 200"))]), DslValue::object([("id".into(), text("hea300"))])])),
        (
            "members".into(),
            DslValue::Array(vec![
                DslValue::object([("id".into(), text("b1")), ("name".into(), text("Main beam")), ("kind".into(), text("beam")), ("sectionId".into(), text("ipe200")), ("length".into(), number(0.0015)), ("force".into(), number(125_000.0)), ("count".into(), DslValue::uint(3)), ("active".into(), DslValue::Bool(true)), ("angle".into(), number(std::f64::consts::FRAC_PI_2)), ("ratio".into(), number(12.5)), ("advanced".into(), number(1.0))]),
                DslValue::object([("id".into(), text("c2")), ("kind".into(), text("column")), ("sectionId".into(), text("hea300")), ("length".into(), number(4.5))]),
            ]),
        ),
    ])
}

fn failing_report() -> CheckReport {
    let mut report = CheckReport::default();
    let subject = SubjectRef::new("b1", "members[id=b1].length", LocalizedCopy::new("Beam b1", "Träger b1"));
    let remedy = Remedy::at_least(subject.clone(), Quantity::length_m(0.0015), Quantity::length_m(0.022), LocalizedCopy::new("Lengthen the beam", "Träger verlängern"));
    report.push(
        CheckResult::assess("b1.bending", "3", ClauseId::new("EN 1993-1-1", "6", "6.2.5"), subject, LocalizedCopy::new("Bending resistance", "Biegetragfähigkeit"))
            .utilization(Quantity::new(QuantityKind::Moment, 112.0), Quantity::new(QuantityKind::Moment, 100.0))
            .annex(AnnexChoice::De)
            .explanation(LocalizedCopy::new("too weak", "zu schwach"))
            .remedy(remedy)
            .build(),
    );
    report.push(
        CheckResult::assess("c2.buckling", "3", ClauseId::new("EN 1993-1-1", "6", "6.3.1"), SubjectRef::new("c2", "members[id=c2]", LocalizedCopy::new("Column c2", "Stütze c2")), LocalizedCopy::new("Buckling", "Knicken"))
            .utilization(Quantity::new(QuantityKind::Force, 64.0), Quantity::new(QuantityKind::Force, 100.0))
            .annex(AnnexChoice::De)
            .explanation(LocalizedCopy::new("ok", "ok"))
            .build(),
    );
    report
}

fn open_everything() -> ViewModel {
    use semio_plugin::TREE_WINDOW_PATH_SEPARATOR as SEP;
    let root = inputs_section_id("");
    let members = format!("{root}{SEP}{}", inputs_section_id("members"));
    let b1 = format!("{members}{SEP}{}", inputs_section_id("members[id=b1]"));
    let c2 = format!("{members}{SEP}{}", inputs_section_id("members[id=c2]"));
    let request = |node_key: String| TreeWindowRequest { body_key: BODY.into(), node_key, open: Some(true), offset: 0, rows: 32 };
    ViewModel { tree_windows: vec![request(root), request(members), request(b1), request(c2)], tree_viewport_rows: Some(32), ..ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native) }
}

const BODY: &str = "norm.mock.inputs";

fn render(locale: Locale, report: &CheckReport, options: &InspectorOptions) -> String {
    let mut view = open_everything();
    if let Some(annex) = &options.annex_parameters {
        let rows = semio_s_plugin_norm_compliance::annex_parameter_rows(&annex.prefix, annex.annex);
        let id = format!("{}gamma-m1", annex.prefix);
        let offset = rows.iter().position(|row| row.entry.id == id).expect("annex fixture parameter");
        view.tree_windows.push(TreeWindowRequest { body_key: BODY.into(), node_key: inputs_section_id("annex-parameters"), open: Some(true), offset: offset.try_into().expect("annex row offset"), rows: 1 });
    }
    project(render_inspector_value(&document(), report, locale, "norm.mock", Some(member_meta), &TreeWindows::for_body(&view, BODY), options).expect("inspector"))
}

//#region 📏️Units
#[test]
fn the_engineering_system_shows_natural_units_and_the_si_system_the_stored_unit() {
    let spec = FieldSpec::quantity("Length", "Länge", UnitId::Metre);
    let shown = |spec: &FieldSpec, system| UnitDisplay::of_spec(spec, system).expect("quantity");
    assert_eq!(shown(&spec, UnitSystem::Engineering).symbol, "mm");
    assert_eq!(shown(&spec, UnitSystem::Si).symbol, "m");
    assert_eq!(shown(&FieldSpec::quantity("Stress", "Spannung", UnitId::Pascal), UnitSystem::Engineering).symbol, "MPa");
    assert_eq!(shown(&FieldSpec::quantity("Force", "Kraft", UnitId::Newton), UnitSystem::Si).symbol, "N");
    assert_eq!(shown(&FieldSpec::quantity("Flux", "Fluss", UnitId::WattPerSquareMetre), UnitSystem::Engineering).factor, 1.0);
    assert_eq!(shown(&FieldSpec { kind: FieldKind::Angle, ..FieldSpec::new("A", "A") }, UnitSystem::Si).symbol, "°");
    assert_eq!(shown(&FieldSpec { kind: FieldKind::Ratio, ..FieldSpec::new("R", "R") }, UnitSystem::Engineering).symbol, "");
    assert_eq!(UnitDisplay::between(UnitId::Celsius, UnitId::Kelvin).symbol, "°C", "offset units are never scaled");
    assert!(UnitDisplay::of_spec(&FieldSpec::new("Name", "Name"), UnitSystem::Si).is_none());
}

#[test]
fn unit_text_matches_the_independent_exact_arithmetic_oracle() {
    let rows: serde_json::Value = serde_json::from_str(GOLDEN).expect("golden");
    for row in rows.as_array().expect("rows") {
        let stored = UnitId::lookup(row["si"].as_str().expect("si")).expect("stored");
        let display = UnitDisplay::between(stored, UnitId::lookup(row["symbol"].as_str().expect("symbol")).expect("shown"));
        let precision = row["precision"].as_u64().expect("precision") as u16;
        let value = row["siValue"].as_f64().expect("value");
        assert_eq!(format_quantity_text(value, &display, precision, Locale::En), row["en"].as_str().expect("en"), "{row}");
        assert_eq!(format_quantity_text(value, &display, precision, Locale::De), row["de"].as_str().expect("de"), "{row}");
    }
}

#[test]
fn numbers_parse_per_locale_and_round_trip() {
    assert_eq!(parse_number("1.5", Locale::En), Some(1.5));
    assert_eq!(parse_number("1,5", Locale::De), Some(1.5));
    assert_eq!(parse_number("1,5", Locale::En), Some(1.5));
    assert_eq!(parse_number("1,234", Locale::En), Some(1234.0));
    assert_eq!(parse_number("1.234", Locale::De), Some(1234.0));
    assert_eq!(parse_number("1.234,5", Locale::De), Some(1234.5));
    assert_eq!(parse_number("1,234.5", Locale::En), Some(1234.5));
    assert_eq!(parse_number("-0,25", Locale::De), Some(-0.25));
    assert_eq!(parse_number("", Locale::En), None);
    assert_eq!(parse_number("abc", Locale::En), None);
    for value in [0.0, 1.5, -2.25, 1234.5, 0.001] {
        for locale in [Locale::En, Locale::De] {
            assert_eq!(parse_number(&format_number(value, 3, locale), locale), Some(value));
        }
    }
}

#[test]
fn typed_quantities_convert_to_the_stored_unit_and_name_their_problems() {
    let mm = UnitDisplay::between(UnitId::Metre, UnitId::Millimetre);
    assert!((parse_quantity("1,5 mm", &mm, Locale::De).expect("mm") - 0.0015).abs() < 1e-12);
    assert!((parse_quantity("1.5", &mm, Locale::En).expect("bare") - 0.0015).abs() < 1e-12);
    assert!((parse_quantity("2 m", &mm, Locale::En).expect("m") - 2.0).abs() < 1e-12);
    assert!((parse_quantity("30 cm", &mm, Locale::En).expect("cm") - 0.3).abs() < 1e-12);
    assert!((parse_quantity("1 ft", &mm, Locale::En).expect("ft") - 0.3048).abs() < 1e-12);
    assert_eq!(parse_quantity("", &mm, Locale::En), Err(QuantityIssue::Empty));
    assert_eq!(parse_quantity("mm", &mm, Locale::En), Err(QuantityIssue::NotANumber));
    assert_eq!(parse_quantity("3 parsec", &mm, Locale::En), Err(QuantityIssue::UnknownUnit("parsec".into())));
    assert_eq!(parse_quantity("3 kN", &mm, Locale::En), Err(QuantityIssue::UnknownUnit("kN".into())), "a unit of another family is refused");
    let degrees = UnitDisplay::between(UnitId::Radian, UnitId::Degree);
    assert!((parse_quantity("90", &degrees, Locale::En).expect("deg") - std::f64::consts::FRAC_PI_2).abs() < 1e-12);
}
//#endregion 📏️Units

//#region 🧾️FieldViews
#[test]
fn field_kinds_come_from_the_field_spec_and_sibling_collections() {
    let root = document();
    let member = root.get("members").and_then(|members| if let DslValue::Array(items) = members { items.first() } else { None }).expect("member").clone();
    let view = |key: &str| field_view(&format!("members[id=b1].{key}"), member.get(key).expect("field"), &root, Locale::En, Some(member_meta), UnitSystem::Engineering);
    assert!(matches!(view("length").control, FieldControl::Quantity { ref unit } if unit.symbol == "mm"));
    assert!(matches!(view("force").control, FieldControl::Quantity { ref unit } if unit.symbol == "kN"));
    assert!(matches!(view("angle").control, FieldControl::Quantity { ref unit } if unit.symbol == "°"));
    assert!(matches!(view("ratio").control, FieldControl::Quantity { ref unit } if unit.symbol == "%"));
    assert!(matches!(view("kind").control, FieldControl::Choice(ref options) if options.len() == 2 && options[0].label == "Beam"));
    assert!(matches!(view("sectionId").control, FieldControl::EntityRef { ref to, ref options } if to == "sections" && options.len() == 2 && options[0].label == "ipe200 — IPE 200"));
    assert!(matches!(view("count").control, FieldControl::Int));
    assert!(matches!(view("active").control, FieldControl::Toggle));
    assert!(matches!(view("name").control, FieldControl::Text));
    assert_eq!(view("length").labelled(), "Length (mm)");
    let german = field_view("members[id=b1].kind", member.get("kind").expect("kind"), &root, Locale::De, Some(member_meta), UnitSystem::Engineering);
    assert!(matches!(german.control, FieldControl::Choice(ref options) if options[0].label == "Träger"));
}

#[test]
fn a_spec_carries_its_range_step_help_clause_and_annex_parameter_into_the_view() {
    let root = document();
    let length = field_view("members[id=b1].length", &number(0.0015), &root, Locale::De, Some(member_meta), UnitSystem::Engineering);
    assert_eq!((length.range, length.soft_range, length.step, length.precision), (Some((0.001, 0.5)), Some((0.001, 0.1)), Some(0.001), 3));
    assert_eq!(length.help.as_deref(), Some("Stützweite zwischen den Auflagern"));
    assert_eq!(length.clause, Some(BENDING));
    let force = field_view("members[id=b1].force", &number(125_000.0), &root, Locale::En, Some(member_meta), UnitSystem::Engineering);
    assert_eq!(force.ndp.as_ref().map(|ndp| (ndp.symbol.as_str(), ndp.default)), Some(("γ_M0", Some(100_000.0))));
}

#[test]
fn hard_ranges_refuse_with_localized_bounds_in_display_units() {
    let mm = UnitDisplay::between(UnitId::Metre, UnitId::Millimetre);
    let mut field = FieldView::new("members[id=b1].length", "Length", FieldControl::Quantity { unit: mm });
    field.range = Some((0.001, 0.5));
    assert_eq!(field.violation(0.01, Locale::En), None);
    assert_eq!(field.violation(2.0, Locale::En).as_deref(), Some("Out of range, allowed: 1 mm … 500 mm"));
    assert_eq!(field.violation(0.0, Locale::De).as_deref(), Some("Außerhalb des Bereichs, zulässig: 1 mm … 500 mm"));
}

#[test]
fn predicates_and_tiers_hide_fields_without_removing_them_from_the_document() {
    let siblings = vec![("kind".to_string(), text("beam")), ("advanced".to_string(), number(1.0))];
    let columns = vec![("kind".to_string(), text("column"))];
    assert!(!shown_in(member_meta("members[].columnWidth"), &siblings, Tier::Expert));
    assert!(shown_in(member_meta("members[].columnWidth"), &columns, Tier::Expert));
    assert!(!shown_in(member_meta("members[].advanced"), &siblings, Tier::Basic));
    assert!(shown_in(member_meta("members[].advanced"), &siblings, Tier::Advanced));
    assert!(shown_in(None, &siblings, Tier::Basic));
}
//#endregion 🧾️FieldViews

//#region ✅️Feedback
#[test]
fn feedback_binds_checks_and_remedies_to_the_exact_field_path() {
    let report = failing_report();
    let feedback = field_feedback(&report, "members[id=b1].length", Locale::De).expect("feedback");
    assert_eq!((feedback.check_id.as_str(), feedback.status, feedback.title.as_str()), ("b1.bending", CheckStatus::Fail, "Biegetragfähigkeit"));
    assert!((feedback.utilization.expect("compared") - 1.12).abs() < 1e-9);
    let chip = feedback.remedy.expect("remedy");
    assert_eq!((chip.remedy_index, chip.applicable, chip.action.as_str()), (0, true, "Träger verlängern"));
    assert_eq!(chip.required, "22.0 mm");
    assert!(field_feedback(&report, "members[id=b1].force", Locale::En).is_none());
    assert!(field_feedback(&report, "members[id=c2]", Locale::En).is_some());
}

#[test]
fn entity_feedback_rolls_up_by_id_and_by_path_prefix() {
    let report = failing_report();
    let b1 = entity_feedback(&report, "b1", "members[id=b1]").expect("b1");
    assert_eq!((b1.status, b1.checks), (CheckStatus::Fail, 1));
    let c2 = entity_feedback(&report, "", "members[id=c2]").expect("c2");
    assert_eq!(c2.status, CheckStatus::Pass);
    assert!(entity_feedback(&report, "zz", "members[id=zz]").is_none());
    assert!(path_covers("members[id=b1]", "members[id=b1].length") && !path_covers("members[id=b1]", "members[id=b10].length") && !path_covers("", "x"));
}

#[test]
fn feedback_has_no_ratio_when_nothing_was_compared() {
    let mut report = CheckReport::default();
    let base = |id: &str| CheckResult::assess(id, "Part", ClauseId::new("EN 1993", "1-1", "1"), SubjectRef::new("b1", "members[id=b1].length", LocalizedCopy::new("Beam", "Träger")), LocalizedCopy::new("Title", "Titel")).annex(semio_s_plugin_norm_compliance::AnnexChoice::De);
    report.push(base("info").informative(Quantity::length_m(5.0)).build());
    assert_eq!(field_feedback(&report, "members[id=b1].length", Locale::En).expect("field").utilization, None);
    assert_eq!(entity_feedback(&report, "b1", "members[id=b1]").expect("entity").utilization, None);
    report.push(base("pass").utilization(Quantity::length_m(0.0), Quantity::length_m(1.0)).build());
    assert_eq!(field_feedback(&report, "members[id=b1].length", Locale::En).expect("field").utilization, Some(0.0));
    assert_eq!(entity_feedback(&report, "b1", "members[id=b1]").expect("entity").utilization, Some(0.0));
}

#[test]
fn glyphs_never_rely_on_colour_alone() {
    assert_eq!(utilization_text(CheckStatus::Fail, Some(1.124), Locale::En), "✗ 112 %");
    assert_eq!(utilization_text(CheckStatus::Pass, Some(0.64), Locale::En), "✓ 64 %");
    assert_eq!(utilization_text(CheckStatus::Fail, Some(0.0), Locale::De), "✗ 0,0 %");
    assert_eq!(utilization_text(CheckStatus::Info, None, Locale::De), "ℹ —");
    assert_eq!(status_glyph(CheckStatus::Warning), "⚠");
    assert_eq!(status_glyph(CheckStatus::NotApplicable), "∅");
}
//#endregion ✅️Feedback

//#region 🪟️Inspector
/// 🔢️ A picker over a number or a yes/no leaf shows the chosen option exactly like one over a text leaf, editable and read-only, also past the options a select holds.
#[test]
fn a_picker_shows_the_label_of_the_chosen_option_whatever_the_leaf_stores() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let options: Vec<FieldOption> = (1..=40).map(|zone| zone.to_string()).chain(["true".to_string(), "false".to_string()]).map(|token| FieldOption { label: format!("Option {token}"), value: token }).collect();
    for read_only in [false, true] {
        let mut view = FieldView::new("windZone", "Wind zone", FieldControl::Choice(options.clone()));
        view.read_only = read_only;
        let shown = |value: DslValue| field_controls(&view, &value, "row", "norm", Locale::En, &TreeWindows::unhosted()).expect("controls").into_iter().map(project).collect::<String>();
        for (stored, token) in [(DslValue::uint(2), "2"), (DslValue::uint(40), "40"), (DslValue::Bool(true), "true"), (DslValue::Bool(false), "false")] {
            assert_eq!(picked_label(&view, &stored), Some(format!("Option {token}")));
            assert_eq!(shown(stored.clone()), shown(text(token)), "{token}, read-only {read_only}");
            assert!(shown(stored).contains(&format!("Option {token}")), "{token}, read-only {read_only}");
        }
        assert_ne!(shown(DslValue::uint(2)), shown(DslValue::uint(1)), "read-only {read_only}");
        assert_eq!(picked_label(&view, &DslValue::Null), None, "an unset leaf picks nothing");
    }
}

fn numbered(count: usize) -> Vec<FieldOption> {
    (1..=count).map(|at| FieldOption { value: at.to_string(), label: format!("Option {at}") }).collect()
}

/// 🚪️ LAW: whatever the number of options and the stored value, every option can be picked; only a list the host cannot address keeps a select, and that one says how many options it misses.
#[test]
fn every_option_of_a_picker_is_reachable_or_counted_as_missing() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture: serde_json::Value = serde_json::from_str(PICKER_ENTRIES).expect("picker entries fixture");
    let count = |value: &serde_json::Value| value.as_u64().expect("count") as usize;
    assert_eq!(count(&fixture["selectEntries"]), semio_plugin::REFERENCE_SELECT_ITEMS_MAX);
    assert_eq!(count(&fixture["windowPathCharacters"]), semio_plugin::VIEW_CONTEXT_IDENTIFIER_CHARS);
    let too_deep = ["x".repeat(semio_plugin::VIEW_CONTEXT_IDENTIFIER_CHARS)];
    for case in fixture["cases"].as_array().expect("cases") {
        let (total, missing) = (count(&case["options"]), count(&case["missing"]));
        let current = case["current"].as_str().expect("current");
        let stored = if current.is_empty() { DslValue::Null } else { text(current) };
        let options = numbered(total);
        let view = FieldView::new("zones[id=z1].use", "Use", FieldControl::Choice(options.clone()));
        let (entries, left) = select_entries(&options, current);
        assert_eq!((entries.len(), left), (count(&case["entries"]), missing), "{case}");
        assert_eq!(opens_choice_list(&view, &stored, "row", &TreeWindows::unhosted()), missing > 0, "{case}");
        let every: std::collections::BTreeSet<String> = options.iter().map(|option| option.value.clone()).collect();
        assert!(reach::reachable(&view, &stored, "row", &[]).expect("picker").is_superset(&every), "{case}");
        let cut = reach::reachable(&view, &stored, "row", &too_deep).expect("deep picker");
        assert_eq!(every.difference(&cut).count(), missing, "{case}");
        for (locale, note) in [(Locale::En, "Choices not shown"), (Locale::De, "Nicht gezeigte Auswahlmöglichkeiten")] {
            let windows = TreeWindows::unhosted();
            let shown: String = windows.within(&too_deep[0], || field_controls(&view, &stored, "row", "norm", locale, &windows)).expect("deep picker").into_iter().map(project).collect();
            assert_eq!(shown.contains(&format!("{note}: {missing}")), missing > 0, "{case}: {shown}");
        }
    }
}

/// 🗃️ A long picker of a bulk edit writes every selected row, and a read-only one stays one text row.
#[test]
fn a_long_picker_keeps_the_bulk_write_and_the_read_only_row() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let mut view = FieldView::new("zones[id=z1].use", "Use", FieldControl::Choice(numbered(44)));
    let open = TreeWindowRequest { body_key: BODY.into(), node_key: choice_list_key("row"), open: Some(true), offset: 40, rows: 4 };
    let host = ViewModel { tree_windows: vec![open], ..ViewModel::new(Locale::De, semio_ui_locale::Terminology::Native) };
    let shown = |view: &FieldView| field_controls(view, &text("41"), "row", "norm", Locale::De, &TreeWindows::for_body(&host, BODY)).expect("controls").into_iter().map(project).collect::<String>();
    let single = shown(&view);
    assert!(single.contains("44 Auswahlmöglichkeiten") && single.contains("setField") && !single.contains("setFields") && single.contains("Option 41") && single.contains("✓"), "{single}");
    view.bulk = Some(BulkTarget { collection: "zones".into(), ids: vec!["z1".into(), "z2".into()], field: "use".into() });
    let bulk = shown(&view);
    assert!(bulk.contains("setFields") && bulk.contains("z1\\nz2"), "{bulk}");
    view.read_only = true;
    let read_only = shown(&view);
    assert!(read_only.contains("Option 41") && !read_only.contains("setField") && !read_only.contains("Option 42"), "{read_only}");
}

/// 🪆️ In the whole properties window a reference to one of 40 entities opens its list below the lists around it, down to the last entity.
#[test]
fn the_inspector_opens_a_long_reference_list_inside_its_row() {
    use semio_plugin::TREE_WINDOW_PATH_SEPARATOR as SEP;
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let sections = (1..=40).map(|at| DslValue::object([("id".into(), text(&format!("s{at}")))])).collect();
    let member = DslValue::object([("id".into(), text("b1")), ("sectionId".into(), text("s2"))]);
    let tree = DslValue::object([("sections".into(), DslValue::Array(sections)), ("members".into(), DslValue::Array(vec![member]))]);
    let row_id = "norm-inputs.members[id=b1].sectionId";
    let mut keys: Vec<String> = ["", "members", "members[id=b1]"].map(inputs_section_id).into();
    keys.push(choice_list_key(row_id));
    let request = |depth: usize| TreeWindowRequest { body_key: BODY.into(), node_key: keys[..=depth].join(SEP), open: Some(true), offset: if depth == 3 { 32 } else { 0 }, rows: 8 };
    let view = ViewModel { tree_windows: (0..keys.len()).map(request).collect(), ..ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native) };
    let json = project(render_inspector_value(&tree, &CheckReport::default(), Locale::En, "norm.mock", Some(member_meta), &TreeWindows::for_body(&view, BODY), &InspectorOptions::new(UnitSystem::Engineering, Tier::Expert)).expect("inspector"));
    for at in 33..=40 {
        assert!(json.contains(&format!("{row_id}.choices.option.s{at}")), "s{at}: {json}");
    }
    assert!(!json.contains(&format!("{row_id}.select")), "no cut select: {json}");
}

#[test]
fn the_inspector_commits_every_control_through_set_field_with_unit_scaling_and_labels() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let json = render(Locale::En, &CheckReport::default(), &InspectorOptions::new(UnitSystem::Engineering, Tier::Expert));
    assert!(json.contains("setField") && json.contains("Length (mm)") && json.contains("Force (kN)"), "{json}");
    assert!(json.contains("displayFactor") && json.contains("1000"), "{json}");
    assert!(json.contains("Main beam") && json.contains("ipe200 — IPE 200"), "{json}");
    assert!(json.contains("insertItem") && json.contains("removeItem"), "{json}");
    assert!(json.contains("checkbox") || json.contains("toggle"), "{json}");
    assert!(json.contains("numberStepper") || json.contains("number-stepper") || json.contains("stepper"), "{json}");
}

#[test]
fn the_inspector_is_bilingual() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let report = failing_report();
    let en = render(Locale::En, &report, &InspectorOptions::new(UnitSystem::Engineering, Tier::Expert));
    let de = render(Locale::De, &report, &InspectorOptions::new(UnitSystem::Engineering, Tier::Expert));
    assert!(en.contains("Length (mm)") && en.contains("Beam") && en.contains("Add item"), "{en}");
    assert!(de.contains("Länge (mm)") && de.contains("Träger") && de.contains("Eintrag hinzufügen"), "{de}");
    assert!(!de.contains("Add item") && !en.contains("Eintrag hinzufügen"));
}

#[test]
fn inline_feedback_shows_the_bar_and_a_one_click_remedy_next_to_the_field() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let json = render(Locale::En, &failing_report(), &InspectorOptions::new(UnitSystem::Engineering, Tier::Expert));
    assert!(json.contains("norm-inputs.members[id=b1].length.utilisation") && json.contains("✗ 112 %"), "{json}");
    assert!(json.contains("applyRemedy") && json.contains("b1.bending") && json.contains("22.0 mm"), "{json}");
    assert!(!json.contains("norm-inputs.members[id=b1].force.utilisation"), "{json}");
    assert!(json.contains("✓ 64 %"), "entity roll-up of c2: {json}");
}

#[test]
fn the_si_preset_keeps_units_unscaled() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let json = render(Locale::En, &CheckReport::default(), &InspectorOptions { preset: UnitSystem::Si, ..InspectorOptions::new(UnitSystem::Engineering, Tier::Expert) });
    assert!(json.contains("Length (m)") && json.contains("Force (N)") && !json.contains("Length (mm)"), "{json}");
}

#[test]
fn the_annex_parameters_section_lists_both_annex_values_with_the_verification_badge() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let options = InspectorOptions { annex_parameters: Some(AnnexParametersView { prefix: "ndp.en1993.".into(), annex: AnnexChoice::De }), ..InspectorOptions::new(UnitSystem::Engineering, Tier::Expert) };
    let json = render(Locale::En, &CheckReport::default(), &options);
    assert!(json.contains("Annex parameters") && json.contains("norm-inputs.annex-parameters.ndp.en1993.gamma-m1"), "{json}");
    assert!(json.contains("[unverified]") && json.contains("EN 1 / DE 1.1 ≠") && json.contains("Active DE-NA: 1.1"), "{json}");
    let german = render(Locale::De, &CheckReport::default(), &options);
    assert!(german.contains("Anhangsparameter") && german.contains("[ungeprüft]") && german.contains("Aktiv DE-NA"), "{german}");
    let plain = render(Locale::En, &CheckReport::default(), &InspectorOptions::new(UnitSystem::Engineering, Tier::Expert));
    assert!(!plain.contains("Annex parameters"), "{plain}");
}

#[test]
fn no_json_text_is_ever_visible() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    fn strings(value: &serde_json::Value, out: &mut Vec<String>) {
        match value {
            serde_json::Value::String(raw) => out.push(raw.clone()),
            serde_json::Value::Array(items) => items.iter().for_each(|item| strings(item, out)),
            serde_json::Value::Object(map) => map.values().for_each(|item| strings(item, out)),
            _ => {}
        }
    }
    let json = render(Locale::En, &failing_report(), &InspectorOptions::new(UnitSystem::Engineering, Tier::Expert));
    let projected: serde_json::Value = serde_json::from_str(&json).expect("projection");
    let mut all = Vec::new();
    strings(&projected, &mut all);
    for text in all {
        let trimmed = text.trim_start();
        assert!(!(trimmed.starts_with('{') && trimmed.ends_with('}')) && !(trimmed.starts_with("[{") && trimmed.ends_with(']')), "json-looking text: {text}");
    }
    assert!(!json.contains("documentJson"));
}
//#endregion 🪟️Inspector

#[test]
fn spec_help_clause_and_annex_parameter_render_in_both_languages() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let de = render(Locale::De, &CheckReport::default(), &InspectorOptions::new(UnitSystem::Engineering, Tier::Expert));
    assert!(de.contains("Stützweite zwischen den Auflagern") && de.contains("EN 1993-1-1 6 Abschn. 6.2.5"), "{de}");
    assert!(de.contains("[NDP γ_M0]") && de.contains("Auf Anhangswert zurücksetzen") && de.contains("100000"), "{de}");
    let en = render(Locale::En, &CheckReport::default(), &InspectorOptions::new(UnitSystem::Engineering, Tier::Expert));
    assert!(en.contains("Span between the supports") && en.contains("EN 1993-1-1 6 §6.2.5") && en.contains("Reset to annex default"), "{en}");
    assert!(!en.contains("Stützweite"), "{en}");
}

#[test]
fn the_tier_hides_advanced_fields_in_the_rendered_inspector() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let basic = render(Locale::En, &CheckReport::default(), &InspectorOptions { tier: Tier::Basic, ..InspectorOptions::new(UnitSystem::Engineering, Tier::Expert) });
    assert!(!basic.contains("norm-inputs.members[id=b1].advanced"), "{basic}");
}

#[test]
fn the_unit_picker_marks_the_chosen_system_and_writes_the_view_lane_in_live_editors_only() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let view = open_everything();
    let draw = |controller: &'static str, system| project(render_inspector_value(&document(), &CheckReport::default(), Locale::De, controller, Some(member_meta), &TreeWindows::for_body(&view, BODY), &InspectorOptions { preset: system, unit_picker: true, ..InspectorOptions::new(UnitSystem::Engineering, Tier::Expert) }).expect("inspector"));
    let live = draw("s.norm-eurocode.en1990@1/*#editor", UnitSystem::Si);
    assert!(live.contains("viewportSetUnits") && live.contains("viewportAct") && live.contains("○ Ingenieureinheiten") && live.contains("● SI-Basiseinheiten") && live.contains("Länge (m)"), "{live}");
    assert!(!draw("norm.mock", UnitSystem::Si).contains("viewportSetUnits"), "apps without the viewport tool get no picker");
}

#[test]
fn a_multi_selection_shows_the_common_value_or_mixed_and_its_controls_raise_one_bulk_set() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    fn admitted_metadata(path: &str) -> Option<FieldSpec> {
        admit_field_meta(None, !path.ends_with(".id"))
    }
    let row = |id: &str, x: f64, kind: &str| DslValue::object(vec![("id".to_string(), DslValue::String(id.into())), ("xM".to_string(), DslValue::float(x)), ("kind".to_string(), DslValue::String(kind.into()))]);
    let tree = DslValue::object(vec![("beams".to_string(), DslValue::Array(vec![row("b1", 1.0, "steel"), row("b2", 2.0, "steel"), row("b3", 3.0, "timber")]))]);
    let both = ["b1".to_string(), "b2".to_string()];
    let json = |locale| semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(render_bulk_inspector(&tree, "beams", &both, locale, "norm.mock", Some(admitted_metadata), UnitSystem::Engineering, &TreeWindows::unhosted()).expect("bulk inspector"))).expect("projection");
    let english = json(Locale::En);
    assert!(english.contains("2 selected") && english.contains("Mixed"), "xM differs between b1 and b2: {english}");
    assert!(english.contains("setFields") && english.contains("b1\\nb2") && english.contains("xM"), "a control writes every selected row: {english}");
    assert!(!english.contains("\"setField\""), "no single-row write remains: {english}");
    assert!(json(Locale::De).contains("2 ausgewählt") && json(Locale::De).contains("Gemischt"));
    let same = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(render_bulk_inspector(&tree, "beams", &["b1".to_string(), "b2".to_string()], Locale::En, "norm.mock", Some(admitted_metadata), UnitSystem::Engineering, &TreeWindows::unhosted()).expect("bulk"))).expect("projection");
    assert!(same.contains("steel"), "kind is the same in both rows: {same}");
    let mixed_kind = ["b2".to_string(), "b3".to_string()];
    assert_eq!(bulk_rows(&tree, "beams", &mixed_kind, false).iter().filter(|line| line.mixed).count(), 2);
    assert!(render_selection_inspector(&tree, &["b1".to_string()], Locale::En, "norm.mock", Some(admitted_metadata), UnitSystem::Engineering, &TreeWindows::unhosted()).unwrap().is_none(), "one row keeps the single-row inspector");
    let shown = render_selection_inspector(&tree, &both, Locale::En, "norm.mock", Some(admitted_metadata), UnitSystem::Engineering, &TreeWindows::unhosted()).unwrap().expect("two rows open the bulk inspector");
    assert!(semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(shown)).is_ok());
    assert!(render_bulk_inspector(&tree, "nope", &both, Locale::En, "norm.mock", Some(admitted_metadata), UnitSystem::Engineering, &TreeWindows::unhosted()).is_err());
}

#[test]
fn hourly_comfort_evidence_is_summarized_without_materializing_hours() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let value = DslValue::object([("samples".into(), DslValue::Array(vec![DslValue::Null; 8760]))]);
    let report = CheckReport::default();
    let state = OutlinerState::default();
    let windows = TreeWindows::unhosted();
    for (locale, title, action) in [(Locale::En, "Hourly samples", "Remove hourly evidence"), (Locale::De, "Stundenwerte", "Stundennachweis entfernen")] {
        let context = InspectorContext { outliner: OutlinerContext { report: &report, locale, controller_id: "s.norm-energy.din16798@1/*#editor", windows: &windows, state: &state }, meta_fn: None, preset: UnitSystem::Engineering, tier: Tier::Expert, clause_links: false, root: &value, pinned: None, opened: None, site: false };
        let rendered = project(render_node(&context, "zones[id=zone-office].hourlyComfort", &value, 0).unwrap());
        assert!(rendered.contains(title) && rendered.contains("8760") && rendered.contains(action), "{rendered}");
        assert!(rendered.contains("setField"));
        assert!(!rendered.contains("samples["));
        assert!(rendered.len() < 20000);
    }
}

#[test]
fn local_comfort_record_offers_add_edit_clear_and_remove_in_both_languages() {
    fn local_meta(path: &str) -> Option<FieldSpec> {
        if path.ends_with("occupiedZoneBasis") { Some(FieldSpec::new("Occupied zone basis", "Grundlage der Aufenthaltszone")) }
        else if path.ends_with("headAirTemperatureC") { Some(FieldSpec::quantity("Head air temperature", "Lufttemperatur am Kopf", UnitId::Celsius)) }
        else { Some(FieldSpec::quantity("Measurement", "Messwert", UnitId::Celsius)) }
    }
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🌡️local-comfort.json")).unwrap();
    let record = semio_framework_pack_json::from_json_str::<DslValue>(&fixture["record"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let report = CheckReport::default();
    let state = OutlinerState::default();
    for (locale, index) in [(Locale::En, 0), (Locale::De, 1)] {
        let windows = TreeWindows::unhosted();
        let context = InspectorContext { outliner: OutlinerContext { report: &report, locale, controller_id: "s.norm-energy.din16798@1/*#editor", windows: &windows, state: &state }, meta_fn: Some(local_meta), preset: UnitSystem::Engineering, tier: Tier::Expert, clause_links: false, root: &record, pinned: None, opened: None, site: false };
        let path = "zones[id=zone-office].localThermalComfort";
        let absent = project(render_node(&context, path, &DslValue::Null, 0).unwrap());
        assert!(absent.contains(fixture["locales"][index]["add"].as_str().unwrap()) && absent.contains("setField"), "{absent}");
        let present = project(render_node(&context, path, &record, 0).unwrap());
        for key in ["head", "clear", "remove"] { assert!(present.contains(fixture["locales"][index][key].as_str().unwrap()), "{present}"); }
        assert!(present.contains("headAirTemperatureC") && present.contains("floorSurfaceTemperatureC") && present.contains("setField"), "{present}");
    }
}

#[test]
fn omitted_optional_zone_records_remain_creatable() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let root = DslValue::Null;
    let report = CheckReport::default();
    let state = OutlinerState::default();
    let windows = TreeWindows::unhosted();
    let context = InspectorContext { outliner: OutlinerContext { report: &report, locale: Locale::En, controller_id: "s.norm-energy.din16798@1/*#editor", windows: &windows, state: &state }, meta_fn: None, preset: UnitSystem::Engineering, tier: Tier::Expert, clause_links: false, root: &root, pinned: None, opened: None, site: false };
    let rendered = project(entries_section(&context, "zones[id=zone-office]", "Zone".into(), &[], true, 0).unwrap());
    assert!(rendered.contains("Add local comfort evidence") && rendered.contains("No hourly evidence"), "{rendered}");
}

#[test]
fn omitted_inspection_evidence_remains_creatable_in_both_locales() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let root = DslValue::Null;
    let report = CheckReport::default();
    let state = OutlinerState::default();
    for (locale, title) in [(Locale::En, "Add inspection evidence"), (Locale::De, "Inspektionsnachweise hinzufügen")] {
        let windows = TreeWindows::unhosted();
        let context = InspectorContext { outliner: OutlinerContext { report: &report, locale, controller_id: "s.norm-energy.din16798@1/*#editor", windows: &windows, state: &state }, meta_fn: None, preset: UnitSystem::Engineering, tier: Tier::Expert, clause_links: false, root: &root, pinned: None, opened: None, site: false };
        let rendered = project(entries_section(&context, "ventSystems[id=vent-central]", "Ventilation system".into(), &[], true, 0).unwrap());
        for expected in [title, "setField", "inspectionEvidence", "originalDocuments", "subsequentAlterations", "supplyAirflowM3H", "extractAirflowM3H"] {
            assert!(rendered.contains(expected), "{rendered}");
        }
    }
}

#[test]
fn a_selection_names_one_entity_at_any_depth_by_id_path_or_check() {
    let tree = DslValue::Object(vec![("zones".into(), DslValue::Array(vec![DslValue::Object(vec![("id".into(), DslValue::String("z1".into())), ("components".into(), DslValue::Array(vec![DslValue::Object(vec![("id".into(), DslValue::String("c1".into())), ("name".into(), DslValue::String("North wall".into()))])]))])]))]);
    let report = CheckReport::default();
    for wanted in ["c1", "zones[id=z1].components[id=c1]"] {
        let (path, value) = selected_entity(&tree, &report, &[wanted.to_string()]).expect("one row");
        assert_eq!(path, "zones[id=z1].components[id=c1]");
        assert_eq!(selected_title(&path, value, Locale::En), "North wall");
    }
    assert!(selected_entity(&tree, &report, &[]).is_none());
    assert!(selected_entity(&tree, &report, &["z1".to_string(), "c1".to_string()]).is_none());
}

#[test]
fn a_tree_over_the_surface_limit_gives_its_last_rows_back_and_keeps_its_first_section() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let section = |id: &str| {
        let view = ViewModel { tree_windows: vec![TreeWindowRequest { body_key: BODY.into(), node_key: id.into(), open: Some(true), offset: 0, rows: 60 }], ..ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native) };
        let rows: Vec<usize> = (0..60).collect();
        semio_plugin::tree_window_section(&TreeWindows::for_body(&view, BODY), id, semio_ui_contract::Label::try_from(id).expect("label"), true, &rows, |row| semio_plugin::tree_item_desc(format!("{id}.{row}"), "row", None)).expect("section")
    };
    let tree = ui::column().try_children([section("first"), section("second"), section("third")]).map_err(|_| "children").expect("children").try_build().map_err(|_| "column").expect("column");
    let first = tree.children[0].children.len();
    let fitted = fit_surface(tree).expect("fitted");
    assert!(node_count(&fitted) <= PROPERTIES_NODE_LIMIT, "{}", node_count(&fitted));
    assert_eq!(node_count(&fitted), PROPERTIES_NODE_LIMIT, "no more rows than needed give way");
    assert_eq!(fitted.children[0].children.len(), first);
    semio_plugin::retire_unplaced(fitted);
}

#[test]
fn the_rows_scrolled_to_survive_the_cut_while_a_selection_is_open() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let number = || DslValue::Bool(true);
    let row = |id: &str| DslValue::Object(std::iter::once(("id".to_string(), DslValue::String(id.into()))).chain((0..26).map(|at| (format!("v{at}"), number()))).collect());
    let tree = DslValue::Object(std::iter::once(("members".to_string(), DslValue::Array(vec![row("b1")]))).chain((0..37).map(|at| (format!("d{at}"), number()))).collect());
    let request = |node_key: String, offset: u32, rows: u32| TreeWindowRequest { body_key: BODY.into(), node_key, open: Some(true), offset, rows };
    let view = ViewModel { tree_windows: vec![request(inputs_section_id(""), 20, 18), request(inputs_section_id("members[id=b1]"), 0, 27)], ..ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native) };
    let mut options = InspectorOptions::new(UnitSystem::Engineering, Tier::Expert);
    options.outliner.selected = vec!["b1".to_string()];
    let json = project(render_inspector_value(&tree, &CheckReport::default(), Locale::En, "norm.mock", None, &TreeWindows::for_body(&view, BODY), &options).expect("inspector"));
    for at in 19..37 {
        assert!(json.contains(&format!("\"norm-inputs.d{at}\"")), "Document row {at}: {json}");
    }
}

#[test]
fn the_groups_of_the_selected_row_open_with_it() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let design = DslValue::Object(vec![("my".into(), DslValue::Bool(true))]);
    let tree = DslValue::Object(vec![("memberActions".into(), DslValue::Array(vec![DslValue::Object(vec![("id".into(), DslValue::String("act-1".into())), ("design".into(), design)])]))]);
    let shown = |selected: &[&str]| {
        let mut options = InspectorOptions::new(UnitSystem::Engineering, Tier::Expert);
        options.outliner.selected = selected.iter().map(|id| id.to_string()).collect();
        project(render_inspector_value(&tree, &CheckReport::default(), Locale::En, "norm.mock", None, &TreeWindows::unhosted(), &options).expect("inspector"))
    };
    let field = "norm-inputs.memberActions[id=act-1].design.my";
    assert!(shown(&["act-1"]).contains(field), "the selected row's group is open");
    assert!(!shown(&[]).contains(field), "without a selection the group stays closed");
}

#[test]
fn a_selected_row_keeps_its_section_beside_its_parts_its_check_field_and_its_placement() {
    let row = |id: &str, extra: Vec<(String, DslValue)>| DslValue::Object([("id".to_string(), DslValue::String(id.into()))].into_iter().chain(extra).collect());
    let tree = DslValue::Object(vec![
        ("memberActions".into(), DslValue::Array(vec![row("act-1", vec![("design".into(), DslValue::Object(vec![("my".into(), DslValue::Bool(true))]))])])),
        ("placements".into(), DslValue::Array(vec![row("act-1", vec![])])),
    ]);
    let report = CheckReport::default();
    for selected in [&["act-1"][..], &["act-1:my"], &["act-1", "act-1:my", "memberActions[id=act-1].design"]] {
        let selected: Vec<String> = selected.iter().map(|id| id.to_string()).collect();
        assert_eq!(selected_entity(&tree, &report, &selected).map(|(path, _)| path).as_deref(), Some("memberActions[id=act-1]"), "{selected:?}");
    }
    assert_eq!(selected_entity(&tree, &report, &["memberActions[id=act-1].design".to_string()]).map(|(path, _)| path).as_deref(), Some("memberActions[id=act-1].design"));
    assert_eq!(selected_entity(&tree, &report, &["act-1:opening-win-1".to_string()]).map(|(path, _)| path).as_deref(), Some("memberActions[id=act-1]"), "a part of a row without its own section shows the row");
    assert_eq!(selected_entity(&tree, &report, &["project-site".to_string()]).map(|(path, _)| path).as_deref(), Some(""), "the project site names the document");
    assert!(selected_entity(&tree, &report, &["z9".to_string()]).is_none(), "a pick that names no row pins no section, so the window shows the document and never the previous row");
}

#[test]
fn a_picked_project_site_shows_the_document_afresh() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let tree = DslValue::Object(vec![("snowZone".into(), DslValue::Bool(true))]);
    let key = inputs_section_id("project-site");
    for (locale, title) in [(Locale::En, "Document (1)"), (Locale::De, "Dokument (1)")] {
        let closed = TreeWindowRequest { body_key: BODY.into(), node_key: inputs_section_id(""), open: Some(false), offset: 0, rows: 8 };
        let view = ViewModel { tree_windows: vec![closed], ..ViewModel::new(locale, semio_ui_locale::Terminology::Native) };
        let mut options = InspectorOptions::new(UnitSystem::Engineering, Tier::Expert);
        options.outliner.selected = vec!["project-site".to_string()];
        let json = project(render_inspector_value(&tree, &CheckReport::default(), locale, "norm.mock", None, &TreeWindows::for_body(&view, BODY), &options).expect("inspector"));
        assert!(json.contains(&format!("\"{key}\"")) && json.contains(title) && json.contains("norm-inputs.snowZone") && !json.contains("\"norm-inputs-root\""), "open although the plain document section was closed: {json}");
    }
}
