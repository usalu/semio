use super::*;

#[test]
fn every_catalogue_entry_evaluates_from_the_demo_document() {
    let rows = catalogue_demo_cases();
    assert_eq!(rows.len(), En1996Cases::entries().len() - TYPED_ENTRIES.len());
    for row in &rows {
        let results = evaluate_design_case(&design_case::DesignCase::from(row), AnnexChoice::De);
        assert!(!results.is_empty(), "entry {} yields no result", row.entry_id);
        let prefix = format!("cases[id={}]", row.id);
        for remedy in results.iter().flat_map(|result| &result.remedies) {
            assert!(remedy.target.path == prefix || remedy.target.path.starts_with(&format!("{prefix}.")), "{} remedy addresses {}", row.entry_id, remedy.target.path);
        }
        assert!(results.iter().all(|result| result.subject.path.starts_with(&prefix)), "entry {} is not addressed to its case row", row.entry_id);
    }
}

#[test]
fn demo_case_ids_are_unique_and_addressable() {
    let rows = catalogue_demo_cases();
    let ids: std::collections::BTreeSet<&str> = rows.iter().map(|row| row.id.as_str()).collect();
    assert_eq!(ids.len(), rows.len());
    assert!(ids.iter().all(|id| !id.contains(['.', ']', '='])));
}

#[test]
fn every_demo_case_evaluates_its_entry_instead_of_reporting_missing_or_invalid_inputs() {
    let silent: Vec<String> = catalogue_demo_cases()
        .iter()
        .filter(|row| {
            let results = evaluate_design_case(&design_case::DesignCase::from(*row), AnnexChoice::De);
            results.iter().all(|result| result.status == semio_s_plugin_norm_compliance::CheckStatus::NotApplicable) || results.iter().any(|result| result.id.contains(".input."))
        })
        .map(|row| row.entry_id.clone())
        .collect();
    assert!(silent.is_empty(), "entries whose demo case only reports not-applicable or invalid inputs: {silent:?}");
}

#[test]
fn the_committed_demo_document_equals_the_seeded_cases_and_covers_the_registry() {
    let fixture = include_str!("../../../../../🧪️tests/🧫️fixtures/📇️catalogue/📚️demo-document/🔣️.json");
    let rows = catalogue_demo_cases();
    assert_eq!(fixture.matches("\"entryId\":").count(), rows.len(), "the demo document has a different number of cases than the seeded demo");
    for row in &rows {
        assert!(fixture.contains(&format!("\"id\": \"{}\"", row.id)) && fixture.contains(&format!("\"entryId\": \"{}\"", row.entry_id)), "{} is missing from the demo document", row.id);
    }
    let rows_with_values: usize = rows.iter().map(|row| row.numbers.len() + row.texts.len()).sum();
    assert_eq!(fixture.matches("\"value\":").count(), rows_with_values, "the demo document values drifted from the seeded demo");
    for entry in En1996Cases::entries() {
        let typed = TYPED_ENTRIES.contains(&entry.id);
        assert_eq!(rows.iter().any(|row| row.entry_id == entry.id), !typed, "{}: a typed entry has no case in the demo document, every other entry has one", entry.id);
    }
}

#[test]
fn a_design_case_with_a_number_outside_its_range_names_the_input_and_calculates_nothing() {
    let full = [("M-20", "l_m", &[("l_m", 5.0), ("t_m", 0.365), ("n_ed_n", 300_000.0), ("m_ed_nm", 0.0), ("v_ed_n", 40_000.0), ("fb_pa", 12e6), ("fm_pa", 10e6), ("group", 1.0), ("gamma_m", 1.5)][..]), ("M-42", "fyd_pa", &[("b_m", 0.24), ("l_m", 2.0), ("fd_pa", 5e6), ("fyd_pa", 435e6), ("m_ed_nm", 20_000.0), ("n_ed_n", 0.0)][..])];
    for (entry, key, numbers) in full {
        for value in [0.0, -5.0, 1e13] {
            let mut values = numbers.iter().fold(design_case::CaseValues::default(), |values, (key, number)| values.with_number(key, *number));
            values = match entry {
                "M-20" => values.with_text("material", "clay").with_text("mortar", "gp"),
                _ => values.with_vector("bar_y_m", &[0.2, 1.8]).with_vector("bar_a_m2", &[2e-4, 2e-4]),
            };
            let case = DesignCase { id: "c".into(), label_en: "Case".into(), label_de: "Fall".into(), entry_id: entry.into(), values: values.with_number(key, value) };
            let results = evaluate_design_case(&case, AnnexChoice::De);
            let accepted = key == "fyd_pa" && value == 0.0;
            let input = results.iter().find(|result| result.id.ends_with(&format!(".input.c.{key}")));
            assert_eq!(input.is_none(), accepted, "{entry} {key} = {value}");
            if let Some(input) = input {
                assert!(input.status == CheckStatus::Fail && input.explanation.en.contains(key) && input.explanation.de.contains(key), "{input:?}");
                assert!(results.iter().all(|result| result.id.contains(".input.c.")), "{entry} {key} = {value} is calculated");
            }
        }
    }
}

#[test]
fn every_range_and_every_bed_joint_band_is_ordered() {
    for spec in En1996Cases::vocabulary() {
        assert!(spec.range.is_none_or(|(min, max)| min < max), "{}", spec.key);
    }
    for mortar in [semio_s_artifact_norm_en1996_model::MortarType::GeneralPurpose, semio_s_artifact_norm_en1996_model::MortarType::ThinLayer] {
        let (min, max) = bed_joint_range_m(mortar);
        assert!(0.0 < min && min < max, "{min} {max}");
    }
}

/// 🔢️ Every count and class of a design case is a whole number within its range, a fire duration any number within its range: a value outside it or the fraction of a count names the input in both languages and calculates nothing, however large it is.
#[test]
fn a_count_or_class_outside_its_range_or_with_a_fraction_is_refused_by_name() {
    let rows: [(&str, &str, &[(&str, f64)], &[f64], &[f64]); 4] = [
        ("M-02", "group", &[("fb_pa", 12e6), ("fm_pa", 10e6)], &[1.0, 4.0], &[0.0, 1.5, 7.0, 1e9, f64::MAX]),
        ("M-07", "class", &[], &[1.0, 5.0], &[0.0, 1.5, 9.0, 1e9, f64::MAX]),
        ("M-10", "sides", &[("h_m", 2.75), ("t_m", 0.24), ("l_m", 5.0)], &[0.0, 1.0, 4.0], &[-1.0, 2.5, 7.0, 1e9, f64::MAX]),
        ("M-90", "rei", &[("t_m", 0.24)], &[0.0, 1.0, 90.5, 240.0], &[-1.0, 241.0, 1e9, f64::MAX]),
    ];
    let started = std::time::Instant::now();
    for (entry, key, numbers, accepted, refused) in rows {
        assert!(design_case::spec::<En1996Cases>(entry, key).is_some_and(|spec| spec.whole || key == "rei"), "{entry} {key}");
        for value in accepted.iter().chain(refused) {
            let values = numbers.iter().fold(design_case::CaseValues::default(), |values, (name, number)| values.with_number(name, *number)).with_number(key, *value);
            let case = DesignCase { id: "c".into(), label_en: "Case".into(), label_de: "Fall".into(), entry_id: entry.into(), values };
            let results = evaluate_design_case(&case, AnnexChoice::De);
            let named = results.iter().find(|result| result.id == format!("case.{}.input.c.{key}", entry.to_ascii_lowercase()));
            assert_eq!(named.is_some(), refused.contains(value), "{entry} {key} = {value}");
            if let Some(row) = named {
                assert!(row.status == CheckStatus::Fail && row.subject.path.contains(&format!("[id={key}]")) && row.explanation.en != row.explanation.de && !row.remedies.is_empty(), "{row:?}");
                assert_eq!(results.len(), 1, "{entry} {key} = {value} is calculated");
            } else {
                assert!(!results.is_empty(), "{entry} {key} = {value} is not calculated");
            }
        }
    }
    assert!(started.elapsed().as_secs() < 10, "{:?}", started.elapsed());
}

/// ☯️ A yes or no input takes 0 and 1 only: another number is refused in both languages and nothing is calculated, instead of counting as yes.
#[test]
fn a_yes_or_no_input_takes_only_zero_and_one() {
    for (value, accepted) in [(0.0, true), (1.0, true), (0.5, false), (2.0, false), (-1.0, false)] {
        let values = design_case::CaseValues::default().with_number("hef_m", 2.5).with_number("t_m", 0.24).with_number("simplified", value);
        let case = DesignCase { id: "c".into(), label_en: "Case".into(), label_de: "Fall".into(), entry_id: "M-11".into(), values };
        let results = evaluate_design_case(&case, AnnexChoice::De);
        let refused = results.iter().find(|result| result.id == "case.m-11.input.c.simplified");
        assert_eq!(refused.is_none(), accepted, "{value}");
        assert!(refused.is_none_or(|row| results.len() == 1 && row.status == CheckStatus::Fail && row.explanation.en != row.explanation.de), "{value}: {results:?}");
    }
}
