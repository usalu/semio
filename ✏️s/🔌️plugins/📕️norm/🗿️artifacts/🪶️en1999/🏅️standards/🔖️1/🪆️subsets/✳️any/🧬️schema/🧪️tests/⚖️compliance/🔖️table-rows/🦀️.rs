//! 🔖️ The numbers of the clause tables and formulas (alloy strengths, class limits, buckling curves, shear buckling, bolts, pins, welds, shells, fatigue) live in the registry alone: no function keeps one as a literal, and each check cites the rows it rests on. See [`super`].

use super::weld_runs_and_outlines::documents_of_every_family;
use super::*;
use semio_s_artifact_norm_en1999_checks::{joints, part_1_4_1_5};
use semio_s_plugin_norm_compliance::{annex_parameter_rows, record_ndp_reads, CheckResult, ClauseId, LocalizedCopy, Quantity, QuantityKind, SubjectRef};
use std::collections::BTreeSet;

const JOINTS: &str = include_str!("../../../💡️inferences/⚖️checks/📏️parts/🧩️joints/🦀️.rs");
const SECTIONS: &str = include_str!("../../../💡️inferences/⚖️checks/📏️parts/🔩️alloys-and-sections/🦀️.rs");
const THIN_WALL: &str = include_str!("../../../💡️inferences/⚖️checks/📏️parts/🫙️thin-wall/🦀️.rs");
const FATIGUE: &str = include_str!("../../../💡️inferences/⚖️checks/📏️parts/🔄️fatigue/🦀️.rs");
const STRENGTHS: [&str; 13] = ["alloy", "edge-stiffener-min-depth-ratio", "epsilon-reference", "fastener", "fatigue", "hole-clearance", "shear-buckling", "shear-buckling-k-tau", "shell-alpha-x", "shell-cx", "stress-area", "stress-gradient", "transverse-load"];
const TABLES: [&str; 12] = ["bolt", "buckling-curve", "class-limit", "filler", "local-buckling", "long-joint", "ltb-curve", "net-section", "pin", "shell-regime", "torsional-curve", "weld"];

fn table(id: &str) -> Option<&str> { named(id, &TABLES) }

fn named<'a>(id: &'a str, tables: &[&str]) -> Option<&'a str> { id.strip_prefix("ndp.en1999.").and_then(|key| key.split('.').next()).filter(|name| tables.contains(name)) }

/// 🔢 The numbers in the body of `function`, without those in its string literals.
fn numbers_in<'a>(source: &'a str, function: &str) -> BTreeSet<&'a str> {
    let start = source.find(&format!("pub fn {function}(")).unwrap_or_else(|| panic!("no function {function}"));
    let body = &source[start + source[start..].find('{').expect("a body")..];
    let mut depth = 0usize;
    let end = body
        .char_indices()
        .find_map(|(at, c)| {
            match c {
                '{' => depth += 1,
                '}' => depth -= 1,
                _ => {}
            }
            (depth == 0).then_some(at)
        })
        .expect("a closed body");
    body[..end].split('"').step_by(2).flat_map(|code| code.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '.'))).filter(|token| token.starts_with(|c: char| c.is_ascii_digit())).collect()
}

#[test]
fn no_table_number_is_left_as_a_literal() {
    for (source, function, geometry) in [
        (JOINTS, "alpha_v", vec![]),
        (JOINTS, "shear_resistance", vec!["2", "4.0"]),
        (JOINTS, "tension_resistance", vec![]),
        (JOINTS, "shear_tension_factor", vec![]),
        (JOINTS, "mean_diameter_ratio", vec![]),
        (JOINTS, "punching_resistance", vec![]),
        (JOINTS, "bearing_resistance", vec!["0.0", "1.0"]),
        (JOINTS, "long_joint_factor", vec!["1.0"]),
        (JOINTS, "plate_tension_resistances", vec![]),
        (JOINTS, "filler_fw_pa", vec![]),
        (JOINTS, "min_weld_length", vec![]),
        (JOINTS, "min_weld_length_limits", vec![]),
        (JOINTS, "pin_shear_resistance", vec!["4.0"]),
        (JOINTS, "pin_bending_resistance", vec!["3", "32.0"]),
        (JOINTS, "pin_bearing_factor", vec![]),
        (JOINTS, "pin_bearing_resistance", vec![]),
        (SECTIONS, "class_limits", vec![]),
        (SECTIONS, "rho_constants", vec![]),
        (SECTIONS, "rho_c", vec!["0.0", "1.0", "2"]),
        (SECTIONS, "net_section_factor", vec![]),
        (SECTIONS, "buckling_curve", vec![]),
        (SECTIONS, "torsional_curve", vec![]),
        (SECTIONS, "torsional_curve_general", vec![]),
        (SECTIONS, "ltb_curve", vec![]),
        (THIN_WALL, "regime_limits", vec![]),
        (THIN_WALL, "sigma_x_rcr", vec!["1.0", "2.0"]),
        (THIN_WALL, "alpha_x", vec!["1.0"]),
        (THIN_WALL, "transverse_load_resistance", vec!["0.0", "1.0", "12", "1e", "2", "2.0", "3"]),
        (JOINTS, "fastener_fu_pa", vec!["0.0"]),
        (JOINTS, "stress_area", vec!["0.5", "1.0e", "1.0e3", "4.0", "6"]),
        (JOINTS, "hole_diameter", vec!["0.024"]),
        (SECTIONS, "epsilon", vec![]),
        (SECTIONS, "stress_gradient_eta", vec!["1.0"]),
        (SECTIONS, "shear_buckling_rho", vec!["0.0", "1.0", "2"]),
        (SECTIONS, "patch_load_resistance", vec!["0.0"]),
        (FATIGUE, "cycles", vec![]),
    ] {
        assert_eq!(numbers_in(source, function), geometry.into_iter().collect::<BTreeSet<&str>>(), "{function}");
    }
}

#[test]
fn the_functions_read_every_table_row_of_the_registry() {
    let mut read = BTreeSet::new();
    let mut note = |run: &dyn Fn()| read.extend(record_ndp_reads(run).1.into_iter().filter(|id| table(id).is_some()));
    for class_a in [true, false] {
        for (outstand, welded) in [(false, false), (false, true), (true, false), (true, true)] {
            note(&|| { part_1_1::class_limits(class_a, outstand, welded); });
            note(&|| { part_1_1::rho_constants(class_a, outstand, welded); });
        }
        note(&|| { part_1_1::buckling_curve(class_a); });
        note(&|| { part_1_1::torsional_curve(class_a); });
    }
    for class in [part_1_1::SectionClass::Class2, part_1_1::SectionClass::Class3] { note(&|| { part_1_1::ltb_curve(class); }); }
    for grade in ["8.8", "10.9"] { note(&|| { joints::shear_resistance(grade, 0.016, 1.25); }); }
    for filler in ["4043", "5183", "5356"] { for alloy in part_1_1::CATALOGUE_ALLOYS { note(&|| { joints::filler_fw_pa(filler, alloy); }); } }
    note(&|| { part_1_1::torsional_curve_general(); });
    note(&|| { joints::pin_bending_moment(1.0e4, 0.010); });
    note(&|| { part_1_1::net_section_factor(); });
    note(&|| { joints::tension_resistance("8.8", 0.016, 1.25); });
    note(&|| { joints::shear_tension_factor(); });
    note(&|| { joints::punching_resistance(0.016, 0.008, 310.0e6, 1.25); });
    note(&|| { joints::bearing_resistance(0.040, 0.060, 0.030, 0.016, 0.008, 310.0e6, 800.0e6, 1.25); });
    note(&|| { joints::long_joint_factor(0.5, 0.016); });
    note(&|| { joints::min_weld_length(0.004); });
    note(&|| { joints::pin_shear_resistance("8.8", 0.020, 1.25); });
    note(&|| { joints::pin_bending_resistance("8.8", 0.020, 1.25); });
    note(&|| { joints::pin_bearing_resistance(0.010, 0.020, 260.0e6, 1.1); });
    note(&|| { part_1_4_1_5::regime_limits(); });
    let registered: BTreeSet<&str> = annex_parameter_rows("ndp.en1999.", AnnexChoice::En).iter().map(|row| row.entry.id).filter(|id| table(id).is_some()).collect();
    assert_eq!(read, registered);
    assert_eq!(registered.len(), 82);
}

/// 🔩 The strengths and constants of the second set: every row is read by the function that calculates with it, and an alloy carries the rows it was read from.
#[test]
fn the_functions_read_every_strength_row_of_the_registry() {
    let mut read = BTreeSet::new();
    let mut note = |run: &dyn Fn()| read.extend(record_ndp_reads(run).1.into_iter().filter(|id| named(id, &STRENGTHS).is_some()));
    note(&|| { part_1_1::epsilon(260.0e6); });
    for psi in [0.5, -2.0] { note(&|| { part_1_1::stress_gradient_eta(psi); }); }
    note(&|| { part_1_1::shear_buckling_rho(60.0, 260.0e6, 0.3, 1.0); });
    note(&|| { part_1_1::patch_load_resistance(0.12, 0.006, 0.08, 0.01, 0.05, 0.0, 260.0e6, 1.1); });
    for grade in joints::FASTENER_GRADES { note(&|| { joints::fastener_fu_pa(grade); }); }
    for thread in joints::THREADS_MM { note(&|| { joints::stress_area(f64::from(thread) * 1.0e-3); }); }
    note(&|| { joints::stress_area(0.0185); });
    for d in [0.016, 0.027] { note(&|| { joints::hole_diameter(d); }); }
    for length in [0.05, 200.0] { note(&|| { part_1_4_1_5::sigma_x_rcr(0.5, 0.005, length); }); }
    note(&|| { part_1_4_1_5::alpha_x(0.5, 0.005, 25.0); });
    note(&|| { part_1_3::cycles(); });
    for category in part_1_3::category_ids() { note(&|| { part_1_3::detail_category_delta_sigma_c(&category); }); }
    let outstand = semio_s_artifact_norm_en1999_model::PlateElement { outstand: true, edge_stiffener_depth: 0.02, edge_stiffener_thickness: 0.004, thickness: 0.004, ..En1999Snapshot::compliant_roof_purlin().sections[0].elements[0].clone() };
    note(&|| { part_1_1::stiffened_outstand(&outstand); });
    for band in &part_1_1::ALLOY_BANDS { read.extend([band.t_max, band.f_o, band.f_u, band.buckling_class, band.rho_o_haz, band.rho_u_haz]); }
    let registered: BTreeSet<&str> = annex_parameter_rows("ndp.en1999.", AnnexChoice::En).iter().map(|row| row.entry.id).filter(|id| named(id, &STRENGTHS).is_some()).collect();
    assert_eq!(read, registered);
    assert_eq!(registered.len(), 216);
}

#[test]
fn an_alloy_is_read_from_its_band_and_leaves_no_read_to_the_next_check() {
    let (alloy, leaked) = record_ndp_reads(|| part_1_1::resolve_alloy_for_thickness("aw6082-t6", semio_s_artifact_norm_en1999_model::ProductForm::ExtrudedProfile, 0.004).expect("alloy"));
    assert!(leaked.is_empty(), "{leaked:?}");
    assert_eq!((alloy.f_o_pa, alloy.f_u_pa, alloy.buckling_class_a, alloy.rho_o_haz, alloy.rho_u_haz, alloy.t_max_m), (250.0e6, 290.0e6, true, 0.48, 0.64, 0.005));
    assert_eq!(alloy.rows.yielding(), ["ndp.en1999.alloy.aw6082-t6.up-to-5.f-o", "ndp.en1999.alloy.aw6082-t6.up-to-5.t-max"]);
    assert_eq!(part_1_1::resolve_alloy("aw6082-t6", semio_s_artifact_norm_en1999_model::ProductForm::ExtrudedProfile).expect("alloy").f_o_pa, 260.0e6);
    assert_eq!(part_1_1::catalogue_alloys().len(), part_1_1::CATALOGUE_ALLOYS.len());
}

/// 🗂️ The strengths and constants a check family must cite, by the longest matching key.
const STRENGTH_FAMILIES: [(&str, &[&str]); 46] = [
    ("1-2.fire", &["alloy", "epsilon-reference"]),
    ("1-2.fire.buckling", &["alloy", "epsilon-reference"]),
    ("1-2.fire.ltb", &["alloy", "epsilon-reference"]),
    ("1-2.fire.theta-cr", &["alloy", "epsilon-reference"]),
    ("1-3.fat", &["fatigue"]),
    ("1-4.axial", &["alloy", "epsilon-reference"]),
    ("1-4.bend", &["alloy"]),
    ("1-4.local", &["alloy", "epsilon-reference"]),
    ("1-4.nm", &["alloy", "epsilon-reference"]),
    ("1-4.shear", &["alloy"]),
    ("1-5.buckle", &["alloy", "shell-alpha-x"]),
    ("1-5.int", &["alloy", "shell-alpha-x"]),
    ("1-5.ring", &["alloy"]),
    ("1-5.shear", &["alloy"]),
    ("6.1.4.class", &["alloy", "epsilon-reference"]),
    ("6.2.3.n", &["alloy"]),
    ("6.2.5.m", &["alloy", "epsilon-reference"]),
    ("6.2.5.mz", &["alloy", "epsilon-reference"]),
    ("6.2.6.v", &["alloy"]),
    ("6.2.6.vy", &["alloy"]),
    ("6.2.7.t", &["alloy"]),
    ("6.2.7.vt", &["alloy"]),
    ("6.2.8.mv", &["alloy", "epsilon-reference"]),
    ("6.2.9.nm", &["alloy", "epsilon-reference"]),
    ("6.3.1.fb", &["alloy", "epsilon-reference"]),
    ("6.3.1.haz", &["alloy", "epsilon-reference"]),
    ("6.3.1.tb", &["alloy", "epsilon-reference"]),
    ("6.3.2.ltb", &["alloy", "epsilon-reference"]),
    ("6.3.3.int", &["alloy", "epsilon-reference"]),
    ("6.7.4.vb", &["alloy"]),
    ("6.7.5.patch", &["alloy", "transverse-load"]),
    ("6.7.6.web-strength", &["alloy", "epsilon-reference", "shear-buckling", "shear-buckling-k-tau"]),
    ("7.2", &["alloy", "epsilon-reference"]),
    ("8.5.block", &["alloy", "hole-clearance"]),
    ("8.5.bolt", &["alloy", "fastener", "hole-clearance"]),
    ("8.5.edge", &["hole-clearance"]),
    ("8.5.net", &["alloy", "hole-clearance"]),
    ("8.5.pin.bearing", &["alloy"]),
    ("8.5.pin.bend", &["fastener"]),
    ("8.5.pin.int", &["fastener"]),
    ("8.5.pin.shear", &["fastener"]),
    ("8.5.pitch", &["hole-clearance"]),
    ("8.5.punch", &["alloy"]),
    ("8.5.tension", &["fastener", "stress-area"]),
    ("8.6.haz", &["alloy"]),
    ("8.6.weld", &["alloy"]),
];

#[test]
fn each_comparison_cites_the_strengths_it_rests_on() {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for check in documents_of_every_family().iter().flat_map(|document| evaluate_structure(document).checks).filter(|check| check.rated_utilisation().is_some() || check.id.starts_with("en1999.6.1.4.class.") || check.id.starts_with("en1999.1-4.local.") || check.id.starts_with("en1999.1-2.fire.theta-cr.")) {
        if entered(&check.id) { continue; }
        let cited: BTreeSet<&str> = check.ndps().iter().filter_map(|id| named(id, &STRENGTHS)).collect();
        let tail = check.id.strip_prefix("en1999.").unwrap_or(&check.id);
        let Some((key, required)) = STRENGTH_FAMILIES.iter().filter(|(key, _)| tail.strip_prefix(*key).is_some_and(|rest| rest.starts_with('.'))).max_by_key(|(key, _)| key.len()) else { continue };
        seen.insert(*key);
        assert!(required.iter().all(|name| cited.contains(name)), "{} cites {cited:?}, not all of {required:?}", check.id);
    }
    assert_eq!(seen, STRENGTH_FAMILIES.iter().map(|(key, _)| *key).collect::<BTreeSet<&str>>());
}

/// ✍️ The rows that compare two entered values with each other or refuse an entry (`ref.input`), so that no value of the standard takes part; they inform or fail and never pass.
const ENTERED: [&str; 6] = ["1-2.insulation", "1-3.fat.site-location", "1-4.profile", "1-5.stiffener-position", "6.7.6.web-position", "ref.input"];

fn entered(id: &str) -> bool { ENTERED.iter().any(|key| id.strip_prefix("en1999.").and_then(|tail| tail.strip_prefix(key)).is_some_and(|rest| rest.starts_with('.'))) }

/// 🔒️ Why `check` breaks the closing law, `None` when it keeps it: a comparison with a limit, and every pass, cites a registry row of EN 1999 besides the partial factors, an entered value only fails, and a row left open says why in both languages.
fn uncovered(check: &CheckResult) -> Option<String> {
    let factor = |id: &str| id.starts_with("ndp.en1999.gamma-") || id == "ndp.en1999.xi" || id.starts_with("ndp.en1999.psi-default") || id.starts_with("ndp.en1999.psi-fire");
    let reasoned = [&check.explanation.en, &check.explanation.de].iter().all(|text| !text.trim().is_empty());
    if check.status == CheckStatus::UnverifiedBasis && !reasoned { return Some(format!("{} is open without a reason", check.id)); }
    let compared = check.rated_utilisation().is_some() || check.status == CheckStatus::Pass;
    if !compared || check.ndps().iter().any(|id| id.starts_with("ndp.en1999.") && !factor(id)) { return None; }
    if entered(&check.id) && check.status == CheckStatus::Fail { return None; }
    Some(format!("{} is {:?} at {} and cites only {:?}", check.id, check.status, check.utilization, check.ndps()))
}

/// 🗂️ Every example document: the committed examples with their variants and the documents of the outcome fixtures.
fn example_documents() -> Vec<En1999Snapshot> {
    let folder = family_any_dir().join("🧪️tests/🧫️fixtures/🚦️check-outcome");
    let fixtures = std::fs::read_dir(&folder).expect("the outcome fixtures are readable").map(|entry| std::fs::read_to_string(entry.expect("directory entry").path().join("🔣️.json")).expect("the document is readable"));
    documents_of_every_family().into_iter().chain(fixtures.map(|text| semio_s_artifact_norm_en1999_io::text::snapshot::decode_en1999_snapshot_json(&text).expect("the document decodes"))).collect()
}

#[test]
fn every_comparison_of_every_example_cites_a_row_of_the_standard() {
    let mut compared = 0;
    let mut open: BTreeSet<String> = BTreeSet::new();
    for document in example_documents() {
        for annex in [AnnexChoice::En, AnnexChoice::De] {
            let report = evaluate_structure(&En1999Snapshot { annex, ..document.clone() });
            compared += report.checks.iter().filter(|check| check.rated_utilisation().is_some()).count();
            open.extend(report.checks.iter().filter_map(uncovered));
        }
    }
    assert!(compared > 500, "only {compared} comparisons");
    assert!(open.is_empty(), "{} rows break the closing law:\n{}", open.len(), open.into_iter().collect::<Vec<_>>().join("\n"));
}

#[test]
fn the_closing_law_finds_a_comparison_that_cites_only_a_partial_factor() {
    let copy = || LocalizedCopy::new("a comparison", "ein Vergleich");
    let ratio = |value: f64| Quantity::new(QuantityKind::Dimensionless, value);
    let row = |id: &str, ndps: &[&str], value: f64| CheckResult::assess(id, "DIN EN 1999-1-1", ClauseId::new("EN 1999-1-1", "§6", "6"), SubjectRef::new("m", "members[id=m].length", copy()), copy()).utilization(ratio(value), ratio(1.0)).annex(AnnexChoice::De).explanation(copy()).ndps(ndps).build();
    assert!(uncovered(&row("en1999.6.2.6.v.m", &[na_de::AnnexParams::GAMMA_M1], 0.5)).is_some());
    assert!(uncovered(&row("en1999.6.2.6.v.m", &[], 0.5)).is_some());
    assert!(uncovered(&row("en1999.6.2.6.v.m", &[na_de::AnnexParams::GAMMA_M1, "ndp.en1999.alloy.aw6082-t6.up-to-5.f-o"], 0.5)).is_none());
    assert!(uncovered(&row("en1999.6.7.6.web-position.m", &[], 0.5)).is_some());
    assert!(uncovered(&row("en1999.6.7.6.web-position.m", &[], 1.5)).is_none());
}

/// 🗂️ The tables a check family must cite and the ones it may cite besides, by the longest matching key; every other family cites none of them.
const FAMILIES: [(&str, &[&str], &[&str]); 39] = [
    ("1-2.fire", &["class-limit"], &["local-buckling"]),
    ("1-2.fire.buckling", &["buckling-curve", "class-limit", "ltb-curve", "torsional-curve"], &["local-buckling"]),
    ("1-2.fire.field", &[], &[]),
    ("1-2.fire.ltb", &["class-limit", "ltb-curve"], &["local-buckling"]),
    ("1-2.fire.thermal-elongation", &[], &[]),
    ("1-2.fire.theta-cr", &["class-limit"], &["local-buckling"]),
    ("1-2.fire.transient-creep", &[], &[]),
    ("1-4.axial", &["class-limit"], &["local-buckling"]),
    ("1-4.bend", &[], &["class-limit", "local-buckling"]),
    ("1-4.defl", &[], &["class-limit", "local-buckling"]),
    ("1-4.local", &["class-limit"], &["local-buckling"]),
    ("1-4.nm", &["class-limit"], &["local-buckling"]),
    ("1-5.buckle", &["shell-regime"], &[]),
    ("1-5.int", &["shell-regime"], &[]),
    ("1-5.regime", &["shell-regime"], &[]),
    ("1-5.ring", &["shell-regime"], &[]),
    ("1-5.shear", &["shell-regime"], &[]),
    ("6.1.4.class", &["class-limit"], &["local-buckling"]),
    ("6.2.3.n", &[], &["class-limit", "local-buckling", "net-section"]),
    ("6.2.5.m", &["class-limit"], &["local-buckling"]),
    ("6.2.5.mz", &["class-limit"], &["local-buckling"]),
    ("6.2.8.mv", &["class-limit"], &["local-buckling"]),
    ("6.2.9.nm", &["class-limit"], &["local-buckling", "net-section"]),
    ("6.3.1.fb", &["buckling-curve", "class-limit"], &["local-buckling"]),
    ("6.3.1.haz", &["buckling-curve", "class-limit"], &["local-buckling"]),
    ("6.3.1.tb", &["buckling-curve", "class-limit", "torsional-curve"], &["local-buckling"]),
    ("6.3.2.ltb", &["class-limit", "ltb-curve"], &["local-buckling"]),
    ("6.3.3.int", &["buckling-curve", "class-limit", "ltb-curve"], &["local-buckling", "torsional-curve"]),
    ("6.7.6.web-strength", &["buckling-curve"], &[]),
    ("7.2", &["class-limit"], &["local-buckling"]),
    ("8.5.bolt", &["bolt", "long-joint"], &[]),
    ("8.5.net", &["net-section"], &[]),
    ("8.5.pin", &["pin"], &[]),
    ("8.5.punch", &["bolt"], &[]),
    ("8.5.tension", &["bolt"], &[]),
    ("8.5.vt", &["bolt", "long-joint"], &[]),
    ("8.6.length", &["weld"], &[]),
    ("8.6.weld", &["filler"], &[]),
    ("6.2.6", &[], &[]),
];

/// 🔖️ A row that compares nothing, such as the open fire row of a free outline, rests on no table.
#[test]
fn each_check_cites_the_table_rows_it_rests_on() {
    const NONE: &[&str] = &[];
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut findings = BTreeSet::new();
    for check in documents_of_every_family().iter().flat_map(|document| evaluate_structure(document).checks) {
        let cited: BTreeSet<&str> = check.ndps().iter().filter_map(|id| table(id)).collect();
        let tail = check.id.strip_prefix("en1999.").unwrap_or(&check.id);
        let family = FAMILIES.iter().filter(|(key, ..)| tail.strip_prefix(*key).is_some_and(|rest| rest.starts_with('.'))).max_by_key(|(key, ..)| key.len());
        let (required, besides) = family.map_or((NONE, NONE), |(_, required, besides)| (*required, *besides));
        seen.extend(family.map(|(key, ..)| *key));
        let unevaluated = check.status == CheckStatus::UnverifiedBasis && check.computed.value == 0.0 && check.limit.value == 0.0;
        if !unevaluated && !required.iter().all(|name| cited.contains(name)) { findings.insert(format!("{} cites {cited:?}, not all of {required:?}", check.id)); }
        if !cited.iter().all(|name| required.contains(name) || besides.contains(name)) { findings.insert(format!("{} cites {cited:?}", check.id)); }
        if !cited.is_empty() { assert_ne!(check.status, CheckStatus::Pass, "{} rests on unverified rows", check.id); }
    }
    assert!(findings.is_empty(), "{}", findings.into_iter().collect::<Vec<_>>().join("\n"));
    assert_eq!(seen, FAMILIES.iter().map(|(key, ..)| *key).collect::<BTreeSet<&str>>());
}

#[test]
fn a_joint_check_cites_exactly_its_own_rows() {
    let checks: Vec<_> = documents_of_every_family().iter().flat_map(|document| evaluate_structure(document).checks).collect();
    for (family, rows) in [
        ("8.5.tension", vec!["bolt.k2"]),
        ("8.5.punch", vec!["bolt.mean-diameter-ratio", "bolt.punching-factor"]),
        ("8.5.net", vec!["net-section.factor"]),
        ("8.5.pin.shear", vec!["pin.shear-factor"]),
        ("8.5.pin.bearing", vec!["pin.bearing-factor"]),
        ("8.5.pin.bend", vec!["pin.bending-factor", "pin.outer-plate-share", "pin.yield-ratio"]),
        ("8.5.pin.int", vec!["pin.bending-factor", "pin.outer-plate-share", "pin.shear-factor", "pin.yield-ratio"]),
        ("8.6.length", vec!["weld.min-length", "weld.min-length-per-throat"]),
    ] {
        let expected: BTreeSet<String> = rows.iter().map(|row| format!("ndp.en1999.{row}")).collect();
        let of_family: Vec<_> = checks.iter().filter(|c| c.id.starts_with(&format!("en1999.{family}."))).collect();
        assert!(!of_family.is_empty(), "no {family} check");
        for check in of_family {
            assert_eq!(check.ndps().iter().filter(|id| table(id).is_some()).map(ToString::to_string).collect::<BTreeSet<_>>(), expected, "{}", check.id);
        }
    }
}
