//! 📑️ Effective-date and published-record checks through the public VDI assessment.

use semio_s_artifact_norm_vdi3805_inferences::evaluate;
use semio_s_plugin_norm_compliance::CheckStatus;

#[test]
fn part2_heating_valve_base_record_applies_published_correction() {
    use semio_s_artifact_norm_vdi3805_model::{conforming_blatt_dataset, EditionId, NativeRecord, RecordFamilyId};

    for line in include_str!("../🔬️unit/🧫️fixtures/part2-corrected-fields.tsv").lines().skip(1) {
        let [case, sheet, family, date, count, edits, expected]: [&str; 7] = line.split('\t').collect::<Vec<_>>().try_into().unwrap();
        let sheet = sheet.parse().unwrap();
        let date: u32 = date.parse().unwrap();
        let mut fields = vec![String::new(); count.parse().unwrap()];
        fields[0] = family.into();
        fields[1] = "17".into();
        if fields.len() >= 36 {
            fields[35] = "3".into();
        }
        for edit in edits.split(';').filter(|edit| !edit.is_empty()) {
            let (position, value) = edit.split_once('=').unwrap();
            fields[position.parse::<usize>().unwrap() - 1] = value.into();
        }
        let mut document = conforming_blatt_dataset(sheet);
        document.correction_as_of = EditionId::new((date / 100) as u16, (date % 100) as u8);
        let product = &mut document.catalog.products[0];
        let id = format!("vdi3805.2.record.700.{}.{}", product.id, product.records.len());
        product.records.push(NativeRecord { family: RecordFamilyId(family.into()), fields, extensions: Default::default() });
        document.catalog.file.record_count += 1;
        let report = evaluate(&document);
        let result = report.checks.iter().find(|check| check.id == id);
        let basis = report.checks.iter().find(|check| check.id.starts_with("vdi3805.2.correctionBasis."));
        if sheet == 2 && family == "700" {
            assert_eq!(basis.map(|check| check.status), if date >= 202210 { Some(CheckStatus::UnverifiedBasis) } else { None }, "{case}");
        }
        let expected_status = match expected { "none" => None, "pass" => Some(CheckStatus::Pass), _ => Some(CheckStatus::Fail) };
        assert_eq!(result.map(|check| check.status), expected_status, "{case}");
        if let Some(result) = result.filter(|result| result.status == CheckStatus::Fail) {
            assert!(result.remedies.iter().any(|remedy| !remedy.applicable), "{case}");
            assert!(result.explanation.en.contains(&format!("Fields {} are ", expected.replace(',', ", "))), "{case}");
        }
    }
}

#[test]
fn part22_air_to_air_record_checks_follow_correction_date() {
    use semio_s_artifact_norm_vdi3805_model::{conforming_blatt_dataset, EditionId, NativeRecord, RecordFamilyId, SheetId};
    let candidates = include_str!("../🔬️unit/🧫️fixtures/air-to-air-heat-pump-records.tsv");
    for line in candidates.lines().skip(1) {
        let mut row = line.split('\t');
        let family = row.next().unwrap();
        let name = row.next().unwrap();
        let invalid = row.next().unwrap();
        let mut document = conforming_blatt_dataset(22);
        let product = &mut document.catalog.products[0];
        product.records.push(NativeRecord {
            family: RecordFamilyId(family.into()), fields: row.map(str::to_owned).collect(), extensions: Default::default(),
        });
        document.catalog.file.record_count += 1;
        let prefix = format!("vdi3805.22.record{}.", family.replace('.', ""));
        let check = |document: &_| evaluate(document).checks.into_iter().find(|check| check.id.starts_with(&prefix));
        let result = check(&document).unwrap();
        assert_eq!(result.status, if invalid.is_empty() { CheckStatus::Pass } else { CheckStatus::Fail }, "{name}");
        assert!(evaluate(&document).unverified().any(|check| check.id.starts_with("vdi3805.22.recordSchema.")));
        document.correction_as_of = EditionId::new(2021, 12);
        assert_eq!(check(&document).unwrap().status, CheckStatus::Fail, "{name} before the correction");
        document.catalog.products[0].sheet = SheetId(23);
        assert!(check(&document).is_none(), "{name} outside Part 22");
    }
}

#[test]
fn part22_published_correction_fields_are_checked_in_the_report() {
    use semio_s_artifact_norm_vdi3805_model::{conforming_blatt_dataset, EditionId, NativeRecord, RecordFamilyId, SheetId};

    let candidates = include_str!("../🔬️unit/🧫️fixtures/part22-published-correction-fields.tsv");
    for line in candidates.lines().skip(1) {
        let mut row = line.split('\t');
        let date: u32 = row.next().unwrap().parse().unwrap();
        let family = row.next().unwrap();
        let name = row.next().unwrap();
        let invalid = row.next().unwrap();
        let mut document = conforming_blatt_dataset(22);
        document.correction_as_of = EditionId::new((date / 100) as u16, (date % 100) as u8);
        let product = &mut document.catalog.products[0];
        let index = product.records.len();
        let id = format!("vdi3805.22.record{}.{}.{index}", family.replace('.', ""), product.id);
        product.records.push(NativeRecord {
            family: RecordFamilyId(family.into()), fields: row.map(str::to_owned).collect(), extensions: Default::default(),
        });
        document.catalog.file.record_count += 1;
        let result = evaluate(&document).checks.into_iter().find(|check| check.id == id).expect("published positions check");
        assert_eq!(result.status, if invalid.is_empty() { CheckStatus::Pass } else { CheckStatus::Fail }, "{name}");
        if !invalid.is_empty() {
            assert!(result.remedies.iter().any(|remedy| !remedy.applicable), "{name}");
        }
        document.catalog.products[0].sheet = SheetId(23);
        assert!(evaluate(&document).checks.iter().all(|check| check.id != id), "{name}");
    }
}

#[test]
fn part23_reports_confirmed_fields_and_retains_unverified_schema() {
    use semio_s_artifact_norm_vdi3805_model::{conforming_blatt_dataset, EditionId, NativeRecord, RecordFamilyId};

    let mut document = conforming_blatt_dataset(23);
    document.correction_as_of = EditionId::new(2020, 1);
    let product = &mut document.catalog.products[0];
    let index = product.records.len();
    let id = format!("vdi3805.23.record.710.03.{}.{index}", product.id);
    product.records.push(NativeRecord {
        family: RecordFamilyId("710.03".into()),
        fields: ["710.03", "41", "EC", "0"].map(str::to_owned).to_vec(),
        extensions: Default::default(),
    });
    document.catalog.file.record_count += 1;
    let report = evaluate(&document);
    assert!(report.checks.iter().any(|check| check.id == id && check.status == CheckStatus::Pass));
    assert!(report.unverified().any(|check| check.id.starts_with("vdi3805.23.recordSchema.")));

    document.catalog.products[0].records[index].fields[3] = "-1".into();
    let report = evaluate(&document);
    let check = report.checks.iter().find(|check| check.id == id).expect("published correction check");
    assert_eq!(check.status, CheckStatus::Fail);
    assert!(check.remedies.iter().any(|remedy| !remedy.applicable));

    document.correction_as_of = EditionId::new(2019, 12);
    assert!(evaluate(&document).checks.iter().all(|check| check.id != id));
}

#[test]
fn part23_series_indices_follow_the_correction_date() {
    use semio_s_artifact_norm_vdi3805_model::{conforming_blatt_dataset, EditionId, NativeRecord, RecordFamilyId};

    let mut document = conforming_blatt_dataset(23);
    let product = &mut document.catalog.products[0];
    let index = product.records.len();
    let id = format!("vdi3805.23.record.110.{}.{index}", product.id);
    product.records.push(NativeRecord {
        family: RecordFamilyId("110".into()),
        fields: ["110", "1"].map(str::to_owned).to_vec(),
        extensions: Default::default(),
    });
    document.catalog.file.record_count += 1;
    document.correction_as_of = EditionId::new(2026, 5);
    assert!(evaluate(&document).checks.iter().all(|check| check.id != id));
    document.correction_as_of = EditionId::new(2026, 6);
    for (value, status) in [("0", CheckStatus::Fail), ("-3", CheckStatus::Fail), ("1", CheckStatus::Fail), ("10", CheckStatus::Fail), ("11", CheckStatus::Pass)] {
        document.catalog.products[0].records[index].fields[1] = value.into();
        let report = evaluate(&document);
        assert_eq!(report.checks.iter().find(|check| check.id == id).unwrap().status, status);
        assert!(report.unverified().any(|check| check.id.starts_with("vdi3805.23.recordSchema.")));
    }
}

#[test]
fn part29_rejects_the_withdrawn_record_from_the_correction_date() {
    use semio_s_artifact_norm_vdi3805_model::{conforming_blatt_dataset, EditionId, NativeRecord, RecordFamilyId};

    for line in include_str!("../🔬️unit/🧫️fixtures/part29-retired-record.tsv").lines().skip(1) {
        let [case, sheet, date, record, withdrawn]: [&str; 5] = line.split('\t').collect::<Vec<_>>().try_into().unwrap();
        let date: u32 = date.parse().unwrap();
        let mut document = conforming_blatt_dataset(sheet.parse().unwrap());
        document.correction_as_of = EditionId::new((date / 100) as u16, (date % 100) as u8);
        document.catalog.products[0].records.push(NativeRecord {
            family: RecordFamilyId(record.into()),
            fields: vec![record.into(), "1".into()],
            extensions: Default::default(),
        });
        document.catalog.file.record_count += 1;
        let report = evaluate(&document);
        let check = report.checks.iter().find(|check| check.id.starts_with("vdi3805.29.retired.71022."));
        assert_eq!(check.is_some(), withdrawn == "true", "{case}");
        if let Some(check) = check {
            assert_eq!(check.status, CheckStatus::Fail, "{case}");
            assert!(check.remedies.iter().any(|remedy| !remedy.applicable), "{case}");
        }
    }
}

#[test]
fn part29_applies_published_revised_field_formats() {
    use semio_s_artifact_norm_vdi3805_model::{conforming_blatt_dataset, EditionId, NativeRecord, RecordFamilyId};

    for line in include_str!("../🔬️unit/🧫️fixtures/part29-corrected-fields.tsv").lines().skip(1) {
        let [case, family, date, count, edits, expected]: [&str; 6] = line.split('\t').collect::<Vec<_>>().try_into().unwrap();
        let date: u32 = date.parse().unwrap();
        let mut document = conforming_blatt_dataset(29);
        document.correction_as_of = EditionId::new((date / 100) as u16, (date % 100) as u8);
        let mut fields = vec![String::new(); count.parse().unwrap()];
        fields[0] = family.into();
        fields[1] = "1".into();
        for edit in edits.split(';').filter(|edit| !edit.is_empty()) {
            let (position, value) = edit.split_once('=').unwrap();
            fields[position.parse::<usize>().unwrap() - 1] = value.into();
        }
        let product = &mut document.catalog.products[0];
        let index = product.records.len();
        let id = format!("vdi3805.29.record.{family}.{}.{index}", product.id);
        product.records.push(NativeRecord { family: RecordFamilyId(family.into()), fields, extensions: Default::default() });
        document.catalog.file.record_count += 1;
        let report = evaluate(&document);
        let check = report.checks.iter().find(|check| check.id == id);
        assert_eq!(check.is_some(), expected != "scope", "{case}");
        if let Some(check) = check {
            assert_eq!(check.status, if expected == "-" { CheckStatus::Pass } else { CheckStatus::Fail }, "{case}");
        }
        assert!(report.unverified().any(|check| check.id.starts_with("vdi3805.29.recordSchema.")), "{case}");
    }
}

#[test]
fn part32_applies_published_record_fields_from_their_effective_months() {
    check_published_field_cases(32, include_str!("../🔬️unit/🧫️fixtures/part32-corrected-fields.tsv"));
}

#[test]
fn part5_applies_published_air_terminal_record_fields() {
    check_published_field_cases(5, include_str!("../🔬️unit/🧫️fixtures/part05-corrected-fields.tsv"));
}

#[test]
fn part4_checks_pump_shaft_and_lifting_station_fields() {
    check_published_field_cases(4, include_str!("../🔬️unit/🧫️fixtures/part04-pump-shaft.tsv"));
}

#[test]
fn part4_checks_pump_cover_fields() {
    check_published_field_cases(4, include_str!("../🔬️unit/🧫️fixtures/part04-pump-cover.tsv"));
}

#[test]
fn part4_checks_hybrid_lifting_station_fields() {
    check_published_field_cases(4, include_str!("../🔬️unit/🧫️fixtures/part04-hybrid-lifting.tsv"));
}

#[test]
fn part18_final_edition_and_revision_project_are_distinct() {
    use semio_s_artifact_norm_vdi3805_model::{Domain, EditionId, SchemaStatus, PART_18_PROJECT, SHEET_ENTRIES};
    let final_edition = &SHEET_ENTRIES[17];
    assert_eq!(final_edition.status, SchemaStatus::Published);
    assert_eq!(final_edition.current_edition, Some(EditionId::new(2013, 9)));
    assert_eq!(final_edition.part1_edition, None);
    assert_eq!(final_edition.domains, &[Domain::Heating]);
    assert_eq!(PART_18_PROJECT.status, SchemaStatus::Project);
    assert_eq!(PART_18_PROJECT.current_edition, None);
}

#[test]
fn part18_optional_tga_record_reports_unverified_extension() {
    use semio_s_artifact_norm_vdi3805_model::{conforming_blatt_dataset, EditionId, NativeRecord, RecordFamilyId};
    let mut document = conforming_blatt_dataset(18);
    document.correction_as_of = EditionId::new(2014, 8);
    assert!(!evaluate(&document).checks.iter().any(|check| check.id.starts_with("vdi3805.18.tgaExtensionBasis.")));
    document.catalog.products[0].records.push(NativeRecord { family: RecordFamilyId("800".into()), fields: vec!["800".into(), "example".into()], extensions: Default::default() });
    document.catalog.file.record_count += 1;
    let report = evaluate(&document);
    let check = report.unverified().find(|check| check.id.starts_with("vdi3805.18.tgaExtensionBasis.")).unwrap();
    assert!(check.explanation.en.contains("does not require") && check.explanation.de.contains("verlangt keine"));
}

#[test]
fn part18_checks_register_positions_and_operating_mode() {
    check_published_field_cases(18, include_str!("../🔬️unit/🧫️fixtures/part18-register-and-mode.tsv"));
}

#[test]
fn part18_checks_panel_capabilities_and_wall_mat_index() {
    check_published_field_cases(18, include_str!("../🔬️unit/🧫️fixtures/part18-panel-capabilities.tsv"));
}

#[test]
fn part18_checks_corrected_performance_reference_positions() {
    check_published_field_cases(18, include_str!("../🔬️unit/🧫️fixtures/part18-performance-references.tsv"));
}

#[test]
fn part18_checks_floor_covering_material() {
    check_published_field_cases(18, include_str!("../🔬️unit/🧫️fixtures/part18-floor-covering.tsv"));
}

#[test]
fn part18_checks_insulation_material_record_order() {
    check_published_field_cases(18, include_str!("../🔬️unit/🧫️fixtures/part18-insulation-material.tsv"));
}

#[test]
fn part18_checks_published_pipe_fitting_records() {
    check_published_field_cases(18, include_str!("../🔬️unit/🧫️fixtures/part18-pipe-fitting.tsv"));
}

#[test]
fn part18_checks_corrected_pipe_spacing_fields() {
    check_published_field_cases(18, include_str!("../🔬️unit/🧫️fixtures/part18-pipe-spacing.tsv"));
}

#[test]
fn part18_checks_panel_heating_correction_fields() {
    check_published_field_cases(18, include_str!("../🔬️unit/🧫️fixtures/part18-panel-heating.tsv"));
}

#[test]
fn part21_checks_published_installation_element_fields() {
    check_published_field_cases(21, include_str!("../🔬️unit/🧫️fixtures/part21-corrected-fields.tsv"));
}

#[test]
fn part20_exposes_identity_and_connection_encoding_gaps() {
    use semio_s_artifact_norm_vdi3805_model::{conforming_blatt_dataset, EditionId, NativeRecord, RecordFamilyId};
    for line in include_str!("../🔬️unit/🧫️fixtures/part20-connection-scope.tsv").lines().skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(semio_s_artifact_norm_vdi3805_checks::part20_connection_scope(fields[0].parse().unwrap(), fields[1], fields[2].parse().unwrap()), fields[3] == "1");
    }
    let mut document = conforming_blatt_dataset(20);
    document.correction_as_of = EditionId::new(2019, 1);
    let report = evaluate(&document);
    assert!(report.unverified().any(|check| check.id.starts_with("vdi3805.20.identityEncodingBasis.")));
    assert!(!report.checks.iter().any(|check| check.id.starts_with("vdi3805.20.connectionDesignationBasis.")));
    document.catalog.products[0].records.push(NativeRecord { family: RecordFamilyId("970.01".into()), fields: vec!["970.01".into(), "opaque".into()], extensions: Default::default() });
    document.catalog.file.record_count += 1;
    let report = evaluate(&document);
    let check = report.unverified().find(|check| check.id.starts_with("vdi3805.20.connectionDesignationBasis.")).unwrap();
    for line in include_str!("../🔬️unit/🧫️fixtures/part20-connection-designations.tsv").lines().skip(1) {
        let [code, en, de]: [&str; 3] = line.split('\t').collect::<Vec<_>>().try_into().unwrap();
        assert!(check.explanation.en.contains(&format!("{code} ({en})")) && check.explanation.de.contains(&format!("{code} ({de})")), "{code}");
    }
}

#[test]
fn part20_checks_installation_and_construction_codes() {
    check_published_field_cases(20, include_str!("../🔬️unit/🧫️fixtures/part20-installation-construction.tsv"));
}

#[test]
fn part20_checks_supplementary_heater_fields() {
    check_published_field_cases(20, include_str!("../🔬️unit/🧫️fixtures/part20-supplementary-heater.tsv"));
}

#[test]
fn part20_checks_insulation_and_power_stage() {
    check_published_field_cases(20, include_str!("../🔬️unit/🧫️fixtures/part20-insulation.tsv"));
}

#[test]
fn part20_applies_published_storage_corrections() {
    check_published_field_cases(20, include_str!("../🔬️unit/🧫️fixtures/part20-corrected-fields.tsv"));
}

#[test]
fn part20_corrections_do_not_apply_to_other_sheets() {
    use semio_s_artifact_norm_vdi3805_model::{conforming_blatt_dataset, EditionId, NativeRecord, RecordFamilyId, SheetId};
    let mut document = conforming_blatt_dataset(20);
    document.correction_as_of = EditionId::new(2019, 1);
    let mut fields = vec![String::new(); 26];
    fields[0] = "710.03".into();
    fields[24] = "2".into();
    document.catalog.products[0].records.push(NativeRecord { family: RecordFamilyId("710.03".into()), fields, extensions: Default::default() });
    document.catalog.file.record_count += 1;
    assert!(evaluate(&document).checks.iter().any(|check| check.id.starts_with("vdi3805.20.record.710.03.")));
    document.catalog.products[0].sheet = SheetId(21);
    assert!(evaluate(&document).checks.iter().all(|check| !check.id.starts_with("vdi3805.20.record.")));
}

#[test]
fn part24_requires_descriptions_for_manufacturer_specific_actuator_codes() {
    check_published_field_cases(24, include_str!("../🔬️unit/🧫️fixtures/part24-corrected-fields.tsv"));
}

#[test]
fn part26_uses_the_efficiency_code_range_for_the_selected_date() {
    check_published_field_cases(26, include_str!("../🔬️unit/🧫️fixtures/part26-corrected-fields.tsv"));
}

fn check_published_field_cases(sheet: u16, fixture: &str) {
    use semio_s_artifact_norm_vdi3805_model::{conforming_blatt_dataset, EditionId, EditionProfileChoice, NativeRecord, RecordFamilyId};

    for line in fixture.lines().skip(1) {
        let [case, family, date, count, edits, expected]: [&str; 6] = line.split('\t').collect::<Vec<_>>().try_into().unwrap();
        let date: u32 = date.parse().unwrap();
        let mut document = conforming_blatt_dataset(sheet);
        if sheet == 4 { document.edition_profile.cold_insert("4".into(), EditionProfileChoice::Current); }
        document.correction_as_of = EditionId::new((date / 100) as u16, (date % 100) as u8);
        let mut fields = vec![String::new(); count.parse().unwrap()];
        fields[0] = family.into();
        fields[1] = "1".into();
        for edit in edits.split(';').filter(|edit| !edit.is_empty()) {
            let (position, value) = edit.split_once('=').unwrap();
            fields[position.parse::<usize>().unwrap() - 1] = value.into();
        }
        let product = &mut document.catalog.products[0];
        let id = format!("vdi3805.{sheet}.record.{family}.{}.{}", product.id, product.records.len());
        product.records.push(NativeRecord { family: RecordFamilyId(family.into()), fields, extensions: Default::default() });
        document.catalog.file.record_count += 1;
        let report = evaluate(&document);
        if sheet == 4 && date >= 202108 && matches!(family, "710.01" | "710.04" | "710.11" | "710.41") {
            assert!(report.unverified().any(|check| check.id.starts_with("vdi3805.4.correctionBasis.")), "{case}");
        }
        if sheet == 20 && case == "unknown-orientation" {
            assert!(report.unverified().any(|check| check.id.starts_with("vdi3805.20.orientationBasis.")), "{case}");
        }
        if sheet == 18 && case == "valid-retained" {
            assert!(report.checks.iter().any(|check| check.id.starts_with("vdi3805.18.retainedFactor.") && check.status == CheckStatus::Info), "{case}");
        }
        if sheet == 18 && family == "710.51" && date >= 201309 {
            assert!(report.unverified().any(|check| check.id.starts_with("vdi3805.18.insulationReferenceBasis.")), "{case}");
        }
        if sheet == 18 && family == "710.21" && date >= 201602 {
            assert!(report.unverified().any(|check| check.id.starts_with("vdi3805.18.performanceReferenceBasis.")), "{case}");
        }
        if sheet == 18 && case == "register-valid" {
            assert!(report.checks.iter().any(|check| check.id.starts_with("vdi3805.18.retainedRegisterFactor.") && check.status == CheckStatus::Info));
            assert!(report.unverified().any(|check| check.id.starts_with("vdi3805.18.registerReferenceBasis.")));
        }
        if sheet == 18 && case == "mode-electric" {
            assert!(report.unverified().any(|check| check.id.starts_with("vdi3805.18.electricPerformanceBasis.")));
        }
        if (sheet == 4 && matches!(family, "710.01" | "710.04" | "710.11" | "710.41")) || (sheet == 18 && matches!(family, "400" | "710.02" | "710.05" | "710.07" | "710.09" | "710.12" | "710.21" | "710.51" | "710.52" | "710.82")) {
            assert!(report.checks.iter().all(|check| !check.explanation.en.contains(&format!("unknown record family {family}"))), "{case}");
        }
        let check = report.checks.iter().find(|check| check.id == id);
        if sheet == 18 && family == "710.21" && case == "valid" {
            let title = &check.unwrap().title;
            assert!(title.en.contains("fields 22 and 23") && title.de.contains("Felder 22 und 23"));
        }
        if sheet == 18 && family == "700" && case == "basic-valid" {
            let title = &check.unwrap().title;
            assert!(title.en.contains("cooling") && title.de.contains("Kühl"));
        }
        assert_eq!(check.map(|check| check.status), match expected {
            "scope" => None,
            "-" => Some(CheckStatus::Pass),
            _ => Some(CheckStatus::Fail),
        }, "{case}");
        if matches!(sheet, 4 | 18 | 20 | 21) && expected != "scope" && expected != "-" {
            assert!(check.unwrap().explanation.en.contains(&format!("Fields {} are ", expected.replace(',', ", "))), "{case}");
        }
        assert!(report.unverified().any(|check| check.id.starts_with(&format!("vdi3805.{sheet}.recordSchema."))), "{case}");
    }
}

#[test]
fn part4_material_description_requires_current_edition() {
    use semio_s_artifact_norm_vdi3805_model::{conforming_blatt_dataset, EditionId, EditionProfileChoice, NativeRecord, RecordFamilyId};
    for (profile, expected) in [(Some(EditionProfileChoice::Current), CheckStatus::Fail), (Some(EditionProfileChoice::Legacy), CheckStatus::Pass), (None, CheckStatus::Pass)] {
        let mut document = conforming_blatt_dataset(4);
        document.correction_as_of = EditionId::new(2022, 7);
        if let Some(profile) = profile { document.edition_profile.cold_insert("4".into(), profile); } else { document.edition_profile.cold_remove("4"); }
        let product = &mut document.catalog.products[0];
        let id = format!("vdi3805.4.record.710.04.{}.{}", product.id, product.records.len());
        product.records.push(NativeRecord { family: RecordFamilyId("710.04".into()), fields: vec!["710.04".into(), "1".into(), "".into(), "".into(), "1".into(), "Plastic".into()], extensions: Default::default() });
        document.catalog.file.record_count += 1;
        let report = evaluate(&document);
        assert_eq!(report.checks.iter().find(|check| check.id == id).map(|check| check.status), Some(expected));
    }
}

#[test]
fn published_water_and_actuator_sheets_allow_records_without_ventilation_fields() {
    use semio_s_artifact_norm_vdi3805_model::{conforming_blatt_dataset, Domain, EditionId, SHEET_ENTRIES};

    assert_eq!(SHEET_ENTRIES[16].domains, &[Domain::Sanitary]);
    assert_eq!(SHEET_ENTRIES[22].domains, &[Domain::Ventilation]);
    assert_eq!(SHEET_ENTRIES[22].part1_edition, Some(EditionId::new(2011, 10)));
    for sheet in [17, 20, 21, 24] {
        let report = evaluate(&conforming_blatt_dataset(sheet));
        let record_check = format!("vdi3805.{sheet}.recordSchema.");
        let ventilation_check = format!("vdi3805.{sheet}.mandatory.");
        assert!(report.unverified().any(|check| check.id.starts_with(&record_check)), "{sheet}");
        assert!(!report.checks.iter().any(|check| check.id.starts_with(&ventilation_check)), "{sheet}");
    }
}

#[semio_framework_async_macros::async_test]
async fn part_100_component_references_follow_the_published_scope() {
    use semio_s_artifact_norm_vdi3805_model::{conforming_valve_dataset, CompositionLink, Domain, EditionId, GenericAttributes, SheetAttributes, SheetId};

    assert_eq!(semio_s_artifact_norm_vdi3805_inferences::part_66::metadata().domains, &[Domain::Electrical]);
    assert_eq!(semio_s_artifact_norm_vdi3805_inferences::part_66::metadata().current_edition, Some(EditionId::new(2026, 4)));
    assert_eq!(semio_s_artifact_norm_vdi3805_inferences::part_100::metadata().title_en, "Systems");
    assert_eq!(semio_s_artifact_norm_vdi3805_inferences::part_100::metadata().current_edition, Some(EditionId::new(2018, 6)));
    assert_eq!(semio_s_artifact_norm_vdi3805_inferences::part_100::metadata().part1_edition, Some(EditionId::new(2011, 10)));

    for row in include_str!("../🔬️unit/🧫️fixtures/part-100-components.tsv").lines().skip(1) {
        let (component_ids, status) = row.split_once('\t').expect("fixture columns");
        let expected = match status {
            "pass" => CheckStatus::Pass,
            "fail" => CheckStatus::Fail,
            other => panic!("unknown expected verdict {other}"),
        };
        let mut document = conforming_valve_dataset();
        let mut component = document.catalog.products[0].clone();
        component.id = "component-a".into();
        document.catalog.products.push(component.clone());
        component.id = "component-b".into();
        document.catalog.products.push(component);
        let package = &mut document.catalog.products[0];
        package.id = "package".into();
        package.sheet = SheetId(100);
        package.configuration.attributes = SheetAttributes::Generic(GenericAttributes::default());
        package.components = component_ids.split(',').filter(|id| !id.is_empty()).map(|id| CompositionLink { component_id: id.into(), quantity: 1 }).collect();

        let report = evaluate(&document);
        let result = report.checks.iter().find(|check| check.id == "vdi3805.100.componentReferences.package").expect("Part 100 §1 component check");
        assert_eq!(result.status, expected, "{row}");
        assert!(report.unverified().any(|check| check.id == "vdi3805.100.recordSchema.package"));
        let part_expected = if expected == CheckStatus::Fail { CheckStatus::Fail } else { CheckStatus::UnverifiedBasis };
        assert_eq!(semio_s_artifact_norm_vdi3805_inferences::part_100::check(&document).status, part_expected, "{row}");
        if expected == CheckStatus::Fail {
            assert!(!result.remedies.is_empty(), "{row}");
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn part_66_requires_an_electrical_box_record_schema() {
    use semio_s_artifact_norm_vdi3805_model::{conforming_valve_dataset, EditionProfileChoice, GenericAttributes, SheetAttributes, SheetId};

    let mut document = conforming_valve_dataset();
    let product = &mut document.catalog.products[0];
    product.id = "box".into();
    product.sheet = SheetId(66);
    product.configuration.attributes = SheetAttributes::Generic(GenericAttributes::default());
    document.edition_profile.cold_insert("66".into(), EditionProfileChoice::Current);

    let report = evaluate(&document);
    assert!(report.unverified().any(|check| check.id == "vdi3805.66.recordSchema.box"));
    assert!(!report.checks.iter().any(|check| check.id.starts_with("vdi3805.66.mandatory")
        || check.id == "vdi3805.66.edition_profile"));
    assert!(!report.complies());
    assert_eq!(semio_s_artifact_norm_vdi3805_inferences::part_66::check(&document).status, CheckStatus::UnverifiedBasis);
}

#[semio_framework_async_macros::async_test]
async fn published_sheets_keep_distinct_product_scopes() {
    use semio_s_artifact_norm_vdi3805_model::{conforming_blatt_dataset, Domain, EditionId, SHEET_ENTRIES};

    for row in include_str!("../🔬️unit/🧫️fixtures/published-sheet-scopes.tsv").lines().skip(1) {
        let f: Vec<_> = row.split('\t').collect();
        let sheet: u16 = f[0].parse().unwrap();
        let metadata = SHEET_ENTRIES.iter().find(|entry| entry.id.0 == sheet).unwrap();
        assert_eq!(metadata.current_edition, Some(EditionId::new(f[1].parse().unwrap(), f[2].parse().unwrap())));
        assert_eq!((metadata.title_de, metadata.title_en), (f[3], f[4]));
        if matches!(sheet, 2 | 26) { assert_eq!(metadata.part1_edition, Some(EditionId::new(2011, 10))); }
        if sheet == 38 { assert_eq!(metadata.domains, &[Domain::Sanitary]); }
        if sheet == 1 { continue; }
        let document = conforming_blatt_dataset(sheet);
        let prefix = format!("vdi3805.{sheet}.");
        let report = evaluate(&document);
        let product = &document.catalog.products[0];
        match sheet {
            10 => assert_eq!(semio_s_artifact_norm_vdi3805_inferences::part_10::check(&document).status, CheckStatus::UnverifiedBasis),
            19 => assert_eq!(semio_s_artifact_norm_vdi3805_inferences::part_19::check(&document).status, CheckStatus::UnverifiedBasis),
            _ => {}
        }
        assert!(report.unverified().any(|check| check.id == format!("{prefix}recordSchema.{}", product.id)), "sheet {sheet}");
        assert!(report.checks.iter().all(|check| !check.id.starts_with(&format!("{prefix}mandatory"))), "sheet {sheet}");
    }
}

#[test]
fn typed_attributes_follow_the_published_sheet_numbers() {
    use semio_s_artifact_norm_vdi3805_model::{NativeRecord, RecordFamilyId, SheetAttributes, SheetId, attributes_from_records};

    for line in include_str!("../🔬️unit/🧫️fixtures/typed-sheet-routing.tsv").lines().skip(1) {
        let row: Vec<_> = line.split('\t').collect();
        let sheet = SheetId(row[0].parse().unwrap());
        let record = NativeRecord { family: RecordFamilyId("210".into()), fields: vec!["210".into(), row[2].into(), row[3].into()], extensions: Default::default() };
        let kind = match attributes_from_records(sheet, &[record]) {
            SheetAttributes::ValveHeating(_) => "valve",
            SheetAttributes::HeatGenerator(_) => "generator",
            SheetAttributes::PumpHeating(attrs) => {
                assert_eq!(attrs.nominal_flow_m3_s, row[4].parse::<f64>().unwrap());
                "pump"
            }
            SheetAttributes::Radiator(_) => "radiator",
            SheetAttributes::Generic(_) => "generic",
        };
        assert_eq!(kind, row[1], "sheet {}", sheet.0);
    }
}

#[test]
fn part27_exposes_record_100_identity_encoding_gap() {
    use semio_s_artifact_norm_vdi3805_model::{conforming_blatt_dataset, EditionId};
    for line in include_str!("../🔬️unit/🧫️fixtures/part27-identity-scope.tsv").lines().skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(semio_s_artifact_norm_vdi3805_checks::part27_identity_scope(fields[0].parse().unwrap(), fields[1], fields[2].parse().unwrap()), fields[3] == "1");
    }
    let mut document = conforming_blatt_dataset(27);
    document.correction_as_of = EditionId::new(2025, 6);
    assert!(!evaluate(&document).unverified().any(|check| check.id.starts_with("vdi3805.27.identityEncodingBasis.")));
    document.correction_as_of = EditionId::new(2025, 7);
    let report = evaluate(&document);
    let check = report.unverified().find(|check| check.id.starts_with("vdi3805.27.identityEncodingBasis.")).expect("identity conflict");
    assert!(check.explanation.en.contains("field 2") && check.explanation.de.contains("Feld 2"));
}

#[test]
fn part27_function_declaration_follows_current_edition_and_correction_date() {
    use semio_s_artifact_norm_vdi3805_model::{conforming_blatt_dataset, EditionId, EditionProfileChoice};
    for line in include_str!("../🔬️unit/🧫️fixtures/part27-function-declaration.tsv").lines().skip(1) {
        let [case, sheet, date, profile, selected]: [&str; 5] = line.split('\t').collect::<Vec<_>>().try_into().unwrap();
        let date: u32 = date.parse().unwrap();
        let mut document = conforming_blatt_dataset(sheet.parse().unwrap());
        document.correction_as_of = EditionId::new((date / 100) as u16, (date % 100) as u8);
        match profile {
            "current" => { document.edition_profile.cold_insert("27".into(), EditionProfileChoice::Current); }
            "legacy" => { document.edition_profile.cold_insert("27".into(), EditionProfileChoice::Legacy); }
            "" => { document.edition_profile.cold_remove("27"); }
            _ => panic!("unknown fixture profile"),
        }
        let report = evaluate(&document);
        let check = report.checks.iter().find(|check| check.id == format!("vdi3805.27.functionDeclarationBasis.{}", document.catalog.products[0].id));
        assert_eq!(check.map(|check| check.status), (selected == "1").then_some(CheckStatus::UnverifiedBasis), "{case}");
        for token in ["PART27_Schraeganordnung", "Winkel, Betriebsart, Korrektur", "CHARACTER(256)"] {
            assert!(check.is_none_or(|check| check.explanation.en.contains(token) && check.explanation.de.contains(token)), "{case}: {token}");
        }
        assert!(report.unverified().any(|check| check.id.starts_with(&format!("vdi3805.{sheet}.recordSchema."))), "{case}");
    }
}

#[test]
fn part27_connection_fields_apply_only_to_the_published_correction() {
    use semio_s_artifact_norm_vdi3805_model::{conforming_blatt_dataset, EditionId, NativeRecord, RecordFamilyId};
    for line in include_str!("../🔬️unit/🧫️fixtures/part27-module-connection.tsv").lines().skip(1).chain(include_str!("../🔬️unit/🧫️fixtures/part27-headpiece.tsv").lines().skip(1)).chain(include_str!("../🔬️unit/🧫️fixtures/part27-collector.tsv").lines().skip(1)) {
        let [case, sheet, date, family, fields, invalid]: [&str; 6] = line.split('\t').collect::<Vec<_>>().try_into().unwrap();
        let date: u32 = date.parse().unwrap();
        let mut document = conforming_blatt_dataset(sheet.parse().unwrap());
        document.correction_as_of = EditionId::new((date / 100) as u16, (date % 100) as u8);
        let product = &mut document.catalog.products[0];
        let id = format!("vdi3805.27.record.{}.{}.{}", family, product.id, product.records.len());
        product.records.push(NativeRecord { family: RecordFamilyId(family.into()), fields: fields.split('|').map(str::to_owned).collect(), extensions: Default::default() });
        document.catalog.file.record_count += 1;
        let report = evaluate(&document);
        let result = report.checks.iter().find(|check| check.id == id);
        let expected = match invalid { "none" => None, "" => Some(CheckStatus::Pass), _ => Some(CheckStatus::Fail) };
        assert_eq!(result.map(|check| check.status), expected, "{case}");
        if let Some(result) = result.filter(|result| result.status == CheckStatus::Fail) {
            assert!(result.explanation.en.contains(&format!("Fields {} are ", invalid.replace(',', ", "))), "{case}");
            assert!(result.remedies.iter().all(|remedy| !remedy.applicable), "{case}");
        }
        if sheet == "27" { assert!(report.unverified().any(|check| check.id.starts_with("vdi3805.27.recordSchema.")), "{case}"); }
        if sheet == "27" && family == "710.03" && date >= 202507 { assert!(report.unverified().any(|check| check.id.starts_with("vdi3805.27.connectionBasis.")), "{case}"); }
        if case == "retired-preserved" { assert!(report.unverified().any(|check| check.id.starts_with("vdi3805.27.retiredWidthBasis."))); }
        if sheet == "27" && matches!(family, "710.03" | "710.04" | "710.31" | "710.32") {
            let index = document.catalog.products[0].records.len() - 1;
            let prefix = format!("vdi3805.1.records.field.{}.{index}.", document.catalog.products[0].id);
            assert!(!report.checks.iter().any(|check| check.id.starts_with(&prefix)), "{case}");
        }
    }
}

#[test]
fn corrected_sheet_lifecycles_and_citations() {
    use semio_s_artifact_norm_vdi3805_model::{Domain, EditionId, SchemaStatus, PART_37_DRAFT, SHEET_ENTRIES};
    for sheet in [34, 41, 42] {
        let entry = &SHEET_ENTRIES[sheet - 1];
        assert_eq!(entry.status, SchemaStatus::Project);
        assert_eq!(entry.current_edition, None);
        assert_eq!(entry.part1_edition, None);
    }
    assert_eq!(SHEET_ENTRIES[35].status, SchemaStatus::Draft);
    assert_eq!(SHEET_ENTRIES[35].current_edition, Some(EditionId::new(2026, 1)));
    assert_eq!(SHEET_ENTRIES[36].status, SchemaStatus::Checked);
    assert_eq!(SHEET_ENTRIES[36].current_edition, Some(EditionId::new(2011, 11)));
    assert_eq!(PART_37_DRAFT.status, SchemaStatus::Draft);
    assert_eq!(PART_37_DRAFT.current_edition, Some(EditionId::new(2022, 11)));
    assert_eq!(SHEET_ENTRIES[34].part1_edition, Some(EditionId::new(2001, 11)));
    assert_eq!(SHEET_ENTRIES[42].part1_edition, Some(EditionId::new(2011, 10)));
    for sheet in [28, 33, 36, 37, 38, 40] { assert_eq!(SHEET_ENTRIES[sheet - 1].part1_edition, None); }
    assert_eq!(SHEET_ENTRIES[27].domains, &[Domain::Heating, Domain::Electrical]);
    assert_eq!(SHEET_ENTRIES[32].domains, &[Domain::BuildingAutomation]);
    assert_eq!(SHEET_ENTRIES[34].domains, &[Domain::Ventilation]);
    assert_eq!(SHEET_ENTRIES[36].domains, &[Domain::Ventilation]);
    assert_eq!(SHEET_ENTRIES[39].domains, &[Domain::Sanitary]);
    assert_eq!(SHEET_ENTRIES[42].domains, &[Domain::Heating]);
}

#[test]
fn part29_interfaces_follow_current_edition_and_correction_date() {
    use semio_s_artifact_norm_vdi3805_model::{conforming_blatt_dataset, EditionId, EditionProfileChoice};
    use semio_s_plugin_norm_compliance::CheckStatus;

    let mut document = conforming_blatt_dataset(29);
    let interfaces = |document: &semio_s_artifact_norm_vdi3805_model::Vdi3805Snapshot| {
        evaluate(document).checks.into_iter().filter(|row| row.id.starts_with("vdi3805.29.functionInterface.")).collect::<Vec<_>>()
    };
    document.edition_profile.cold_insert("29".into(), EditionProfileChoice::Current);
    document.correction_as_of = EditionId::new(2026, 3);
    assert!(interfaces(&document).is_empty());
    document.correction_as_of = EditionId::new(2026, 4);
    let checks = interfaces(&document);
    assert_eq!(checks.len(), 4);
    assert!(checks.iter().all(|row| row.status == CheckStatus::Info));
    assert!(checks[2].explanation.en.contains("P29_MaxBetriebstemperatur(LifeTime, MaxPressure, MaxTemp)"));
    assert!(checks[3].explanation.de.contains("MaxPressure · Ausgabe · hPa"));
    document.edition_profile.cold_remove("29");
    assert!(interfaces(&document).is_empty());
}

#[test]
fn part5_native_air_direction_disclosure_follows_edition_and_correction_date() {
    use semio_s_artifact_norm_vdi3805_model::{conforming_blatt_dataset, EditionId, EditionProfileChoice, NativeRecord, RecordFamilyId};
    for line in include_str!("../🔬️unit/🧫️fixtures/part05-air-direction.tsv").lines().skip(1) {
        let [case, sheet, profile, date, family, payload, code, expected]: [&str; 8] = line.split('\t').collect::<Vec<_>>().try_into().unwrap();
        let sheet = sheet.parse().unwrap();
        let date: u32 = date.parse().unwrap();
        let mut document = conforming_blatt_dataset(sheet);
        document.correction_as_of = EditionId::new((date / 100) as u16, (date % 100) as u8);
        match profile {
            "current" => { document.edition_profile.cold_insert("5".into(), EditionProfileChoice::Current); }
            "legacy" => { document.edition_profile.cold_insert("5".into(), EditionProfileChoice::Legacy); }
            "none" => { document.edition_profile.cold_remove("5"); }
            _ => panic!("unknown fixture profile"),
        }
        let product = &mut document.catalog.products[0];
        let id = format!("vdi3805.5.airDirection.{}.{}", product.id, product.records.len());
        product.records.push(NativeRecord { family: RecordFamilyId(family.into()), fields: vec![payload.into(), "1".into(), code.into(), "10".into(), "20".into()], extensions: Default::default() });
        document.catalog.file.record_count += 1;
        let result = evaluate(&document).checks.into_iter().find(|check| check.id == id);
        if expected == "none" { assert!(result.is_none(), "{case}"); continue; }
        let result = result.expect(case);
        assert_eq!(result.status, CheckStatus::Info, "{case}");
        let entry = result.explanation.en.contains("outlet to the room");
        let exit = result.explanation.en.contains("room to the outlet");
        assert_eq!((entry, exit), (expected != "exit", expected != "entry"), "{case}");
        assert!(!result.explanation.de.is_empty(), "{case}");
    }
}

#[test]
fn part24_connection_basis_requires_matching_native_record_and_current_edition() {
    use semio_s_artifact_norm_vdi3805_model::{conforming_blatt_dataset, EditionId, EditionProfileChoice, NativeRecord, RecordFamilyId};
    for line in include_str!("../🔬️unit/🧫️fixtures/part24-connection-basis.tsv").lines().skip(1) {
        let [case, sheet, profile, date, family, payload, expected]: [&str; 7] = line.split('\t').collect::<Vec<_>>().try_into().unwrap();
        let date: u32 = date.parse().unwrap();
        let mut document = conforming_blatt_dataset(sheet.parse().unwrap());
        document.correction_as_of = EditionId::new((date / 100) as u16, (date % 100) as u8);
        match profile {
            "current" => { document.edition_profile.cold_insert("24".into(), EditionProfileChoice::Current); }
            "legacy" => { document.edition_profile.cold_insert("24".into(), EditionProfileChoice::Legacy); }
            "none" => { document.edition_profile.cold_remove("24"); }
            _ => panic!("unknown fixture profile"),
        }
        let product = &mut document.catalog.products[0];
        let id = format!("vdi3805.24.connectionDesignationBasis.{}.{}", product.id, product.records.len());
        product.records.push(NativeRecord { family: RecordFamilyId(family.into()), fields: vec![payload.into(), "opaque".into(), "AD".into(), "MSA".into()], extensions: Default::default() });
        document.catalog.file.record_count += 1;
        let before = document.clone();
        let result = evaluate(&document).checks.into_iter().find(|check| check.id == id);
        assert_eq!(document, before, "{case}");
        assert_eq!(result.as_ref().map(|check| check.status), if expected == "yes" { Some(CheckStatus::UnverifiedBasis) } else { None }, "{case}");
        if let Some(result) = result {
            for token in ["ADP", "MSA"] { assert!(result.explanation.en.contains(token) && result.explanation.de.contains(token), "{case}: {token}"); }
        }
    }
}

#[test]
fn part18_native_fitting_diameter_follows_edition_and_date() {
    use semio_s_artifact_norm_vdi3805_model::{conforming_blatt_dataset, EditionId, EditionProfileChoice, NativeRecord, RecordFamilyId};
    for line in include_str!("../../🧱️sheet-checks/🔩️part18-fitting/cases.tsv").lines().skip(1) {
        let c: Vec<_> = line.split('\t').collect();
        let sheet = c[0].parse().unwrap();
        let mut document = conforming_blatt_dataset(sheet);
        document.correction_as_of = EditionId::new(c[2].parse().unwrap(), c[3].parse().unwrap());
        if c[1] == "1" { document.edition_profile.cold_insert("18".into(), EditionProfileChoice::Current); }
        else { document.edition_profile.cold_insert("18".into(), EditionProfileChoice::Legacy); }
        let product = &mut document.catalog.products[0];
        let id = format!("vdi3805.18.fittingDiameter.{}.{}", product.id, product.records.len());
        product.records.push(NativeRecord { family: RecordFamilyId(c[4].into()), fields: vec![c[4].into(), "1".into(), "".into(), "".into(), "".into(), c[5].into(), "25".into()], extensions: Default::default() });
        document.catalog.file.record_count += 1;
        let result = evaluate(&document).checks.into_iter().find(|check| check.id == id);
        match c[6] {
            "Scope" => assert!(result.is_none(), "{line}"),
            "Unverified" => assert_eq!(result.unwrap().status, CheckStatus::UnverifiedBasis, "{line}"),
            "Nominal" | "Outside" => {
                let result = result.unwrap();
                assert_eq!(result.status, CheckStatus::Info, "{line}");
                assert!(result.explanation.en.contains(if c[6] == "Nominal" { "nominal diameter" } else { "outside pipe diameter" }), "{line}");
            }
            _ => panic!("unknown fixture verdict"),
        }
    }
}

#[test]
fn part18_fitting_requires_profile_and_native_record_marker() {
    use semio_s_artifact_norm_vdi3805_model::{conforming_blatt_dataset, EditionId, EditionProfileChoice, NativeRecord, RecordFamilyId};
    let mut document = conforming_blatt_dataset(18);
    document.correction_as_of = EditionId::new(2020, 1);
    document.edition_profile.cold_remove("18");
    let product = &mut document.catalog.products[0];
    let id = format!("vdi3805.18.fittingDiameter.{}.{}", product.id, product.records.len());
    product.records.push(NativeRecord { family: RecordFamilyId("710.12".into()), fields: vec!["710.12".into(), "1".into(), "".into(), "".into(), "".into(), "DN".into()], extensions: Default::default() });
    document.catalog.file.record_count += 1;
    assert!(!evaluate(&document).checks.iter().any(|check| check.id == id));
    document.edition_profile.cold_insert("18".into(), EditionProfileChoice::Current);
    document.catalog.products[0].records.last_mut().unwrap().fields[0] = "710.11".into();
    assert!(!evaluate(&document).checks.iter().any(|check| check.id == id));
}


#[test]
fn part22_storage_connection_basis_requires_matching_native_record_and_current_edition() {
    use semio_s_artifact_norm_vdi3805_model::{conforming_blatt_dataset, EditionId, EditionProfileChoice, NativeRecord, RecordFamilyId};
    for line in include_str!("../🔬️unit/🧫️fixtures/part22-storage-connection.tsv").lines().skip(1) {
        let [case, sheet, profile, date, family, payload, expected]: [&str; 7] = line.split('\t').collect::<Vec<_>>().try_into().unwrap();
        let date: u32 = date.parse().unwrap();
        let mut document = conforming_blatt_dataset(sheet.parse().unwrap());
        document.correction_as_of = EditionId::new((date / 100) as u16, (date % 100) as u8);
        match profile {
            "current" => { document.edition_profile.cold_insert("22".into(), EditionProfileChoice::Current); }
            "legacy" => { document.edition_profile.cold_insert("22".into(), EditionProfileChoice::Legacy); }
            "none" => { document.edition_profile.cold_remove("22"); }
            _ => panic!("unknown fixture profile"),
        }
        let product = &mut document.catalog.products[0];
        let id = format!("vdi3805.22.storageConnectionBasis.{}.{}", product.id, product.records.len());
        if family != "missing" {
            product.records.push(NativeRecord { family: RecordFamilyId(family.into()), fields: vec![payload.into(), "opaque".into(), "VSP".into()], extensions: Default::default() });
            document.catalog.file.record_count += 1;
        }
        let before = document.clone();
        let result = evaluate(&document).checks.into_iter().find(|check| check.id == id);
        assert_eq!(document, before, "{case}");
        assert_eq!(result.as_ref().map(|check| check.status), if expected == "yes" { Some(CheckStatus::UnverifiedBasis) } else { None }, "{case}");
        if let Some(result) = result {
            for token in ["VSP", "RSP"] { assert!(result.explanation.en.contains(token) && result.explanation.de.contains(token), "{case}: {token}"); }
        }
    }
}


#[test]
fn part22_temperature_basis_requires_applicable_populated_native_record() {
    use semio_s_artifact_norm_vdi3805_model::{conforming_blatt_dataset, EditionId, EditionProfileChoice, NativeRecord, RecordFamilyId};
    for line in include_str!("../🔬️unit/🧫️fixtures/part22-temperature-basis.tsv").lines().skip(1) {
        let [case, sheet, profile, date, family, payload, value, expected]: [&str; 8] = line.split('\t').collect::<Vec<_>>().try_into().unwrap();
        let date: u32 = date.parse().unwrap();
        let mut document = conforming_blatt_dataset(sheet.parse().unwrap());
        document.correction_as_of = EditionId::new((date / 100) as u16, (date % 100) as u8);
        match profile {
            "current" => { document.edition_profile.cold_insert("22".into(), EditionProfileChoice::Current); }
            "legacy" => { document.edition_profile.cold_insert("22".into(), EditionProfileChoice::Legacy); }
            "none" => { document.edition_profile.cold_remove("22"); }
            _ => panic!("unknown fixture profile"),
        }
        let product = &mut document.catalog.products[0];
        let id = format!("vdi3805.22.temperatureBasis.{}.{}", product.id, product.records.len());
        if family != "missing" {
            product.records.push(NativeRecord { family: RecordFamilyId(family.into()), fields: vec![payload.into(), "1".into(), "1".into(), value.into()], extensions: Default::default() });
            document.catalog.file.record_count += 1;
        }
        let before = document.clone();
        let result = evaluate(&document).checks.into_iter().find(|check| check.id == id);
        assert_eq!(document, before, "{case}");
        assert_eq!(result.as_ref().map(|check| check.status), if expected == "yes" { Some(CheckStatus::UnverifiedBasis) } else { None }, "{case}");
        if let Some(result) = result {
            assert!(result.explanation.en.contains("inlet") && result.explanation.en.contains("fluid"), "{case}");
            assert!(result.explanation.de.contains("Lufteintritt") && result.explanation.de.contains("Vorlauf"), "{case}");
        }
    }
}
