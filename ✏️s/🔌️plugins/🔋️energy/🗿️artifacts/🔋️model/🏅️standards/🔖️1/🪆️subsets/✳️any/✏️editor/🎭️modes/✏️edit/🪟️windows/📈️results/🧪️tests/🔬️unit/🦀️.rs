use super::*;

#[test]
fn every_choice_is_applied_or_refused() {
    let view = ResultsViewState::default();
    assert_eq!(with_choice(&view, "section", "peaks").expect("section").section, "peaks");
    assert_eq!(with_choice(&view, "electricityPerKwh", "0,31").expect("decimal comma").electricity_per_kwh, 0.31);
    assert_eq!(with_choice(&view, "electricityPerKwh", "").expect("cleared").electricity_per_kwh, 0.0);
    assert_eq!(with_choice(&view, "span", "week").expect("span").span, "week");
    for (field, value) in [("electricityPerKwh", "-1"), ("electricityPerKwh", "abc"), ("span", "decade"), ("zone", "-2"), ("unknown", "1")] {
        assert_eq!(with_choice(&view, field, value), None, "{field}={value}");
    }
}

#[test]
fn a_factor_is_set_only_by_entry_or_by_a_named_preset() {
    use crate::results::ledger::{Carrier, FactorKind, FactorSource, Factors};
    let factors = |view: &ResultsViewState| Factors::from_text(&view.factors).expect("factor set");
    let view = ResultsViewState::default();
    assert_eq!(factors(&view), Factors::default(), "none is assumed");
    let entered = with_choice(&view, "primaryFactor.electricity", "2,5").expect("decimal comma");
    assert_eq!(factors(&entered).get(FactorKind::PrimaryEnergy, Carrier::Electricity).map(|factor| (factor.value, factor.source)), Some((2.5, FactorSource::Entered)));
    assert_eq!(factors(&with_choice(&entered, "primaryFactor.electricity", "").expect("cleared")), Factors::default());
    let preset = with_choice(&view, "factorPreset", "gmodg9").expect("preset");
    assert_eq!(factors(&preset).get(FactorKind::Emission, Carrier::NaturalGas).map(|factor| (factor.value, factor.source)), Some((240.0, FactorSource::GmodgAnnex9)));
    assert_eq!(with_choice(&preset, "factorPreset", "clear").expect("cleared").factors, "");
    for (field, value) in [("primaryFactor.electricity", "-1"), ("primaryFactor.wood", "1"), ("factorPreset", "entered"), ("factorPreset", "guess")] {
        assert_eq!(with_choice(&view, field, value), None, "{field}={value}");
    }
}

#[test]
fn kept_runs_round_trip_through_the_window_config() {
    let run = Comparable { values: std::array::from_fn(|index| index as f64 + 0.25), basis: Some(report::cost_basis::CostBasis::new("CHF",[Some(0.0),Some(0.25),None,None,None,None,None,None]).unwrap()) };
    let view = ResultsViewState { kept: kept_text(&[("#1".to_string(), run), ("#2".to_string(), run)]), ..ResultsViewState::default() };
    assert_eq!(kept_runs(&view), vec![("#1".to_string(), run), ("#2".to_string(), run)]);
    assert!(kept_runs(&ResultsViewState { kept: "#1:1,2".into(), ..ResultsViewState::default() }).is_empty());
    let mut unpriced = run; unpriced.values[report::COMPARED - 1] = f64::NAN;
    let view = ResultsViewState { kept: kept_text(&[("#3".into(), unpriced)]), ..ResultsViewState::default() };
    let restored = kept_runs(&view); assert_eq!(restored.len(), 1); assert!(restored[0].1.values[report::COMPARED - 1].is_nan());
    assert_eq!(restored[0].1.values[0], run.values[0]);
}

#[test]
fn every_section_and_verb_is_named_in_english_and_german() {
    for section in Section::ALL {
        assert_eq!(Section::from_id(section.id()), section);
        assert!(!section.label(Locale::En).is_empty() && !section.label(Locale::De).is_empty());
    }
    assert_eq!(actions().len(), 4);
}

#[test]
fn without_results_every_section_still_renders_and_prices_stay_editable() {
    let snapshot = EnergyModelSnapshot::from_model(&crate::examples::demo::model()).expect("admissible model");
    for section in Section::ALL {
        for locale in [Locale::En, Locale::De] {
            let view = ResultsViewState { section: section.id().into(), ..ResultsViewState::default() };
            render(None, &EnergyModelConfig::default(), &view, None, &snapshot, None, &TreeWindows::unhosted(), locale).unwrap_or_else(|error| panic!("{}: {error:?}", section.id()));
        }
    }
}

#[test]
fn entered_figures_show_the_readers_decimal_mark_and_read_back() {
    let view = with_choice(&ResultsViewState::default(), "electricityPerKwh", "0.315").expect("decimal point");
    for (locale, shown) in [(Locale::En, "0.315"), (Locale::De, "0,315")] {
        assert_eq!(report::entry(view.electricity_per_kwh, locale), shown);
        assert_eq!(with_choice(&ResultsViewState::default(), "electricityPerKwh", shown).expect("read back").electricity_per_kwh, 0.315);
    }
}

#[test]
fn a_chart_is_described_by_a_sentence_in_one_language() {
    assert_eq!(chart_description("Heating", 2, "Month", 12, "Monthly end use", Locale::En), "Chart “Heating” with 2 data series along the axis “Month”. The table “Monthly end use” below lists its figures, number of rows: 12.");
    assert_eq!(chart_description("Heizen", 2, "Monat", 12, "Monatsverbrauch", Locale::De), "Diagramm „Heizen“ mit 2 Datenreihe(n) entlang der Achse „Monat“. Die Tabelle „Monatsverbrauch“ darunter nennt die Werte, Anzahl der Zeilen: 12.");
}


#[test]
fn price_controls_keep_blank_and_explicit_zero_distinct_for_every_rate() {
 let fixture:serde_json::Value=serde_json::from_str(include_str!("price-presence.json")).unwrap();
 for (index,field) in fixture["fields"].as_array().unwrap().iter().enumerate(){for case in fixture["cases"].as_array().unwrap(){let input=case["input"].as_str().unwrap();let view=with_choice(&ResultsViewState::default(),field.as_str().unwrap(),input);if case["valid"]==false{assert!(view.is_none());continue}let view=view.unwrap();assert_eq!(view.price_presence & (1 << index) != 0,case["present"].as_bool().unwrap());let actual=[view.electricity_per_kwh,view.electricity_per_kw_month,view.electricity_per_month,view.electricity_export_per_kwh,view.natural_gas_per_kwh,view.district_heating_per_kwh,view.district_cooling_per_kwh,view.other_fuel_per_kwh][index];assert_eq!(actual,case["value"].as_f64().unwrap());let assumptions=assumptions(&view);assert_eq!(assumptions.price_presence,view.price_presence);if case["present"]==true{let shown=price_text(actual,true,Locale::De);assert!(!shown.is_empty());}else{assert_eq!(price_text(0.0,false,Locale::En),"");}}
 }
 assert!(!ResultsViewState{price_presence:256,..ResultsViewState::default()}.is_valid());
 assert_eq!(price_text(0.0,true,Locale::En),"0");assert_eq!(price_text(0.25,true,Locale::De),"0,25");
}


#[test]
fn kept_ledger_captures_basis_and_compares_only_matching_currency_and_rates() {
 use crate::results::ledger::{Carrier,EndUse,Flow,Ledger,LedgerFigures,LedgerPlan};
 let plan=LedgerPlan{sizing:None,faces:0,zones:Vec::new(),series:Vec::new(),ignored_outputs:Vec::new(),approximations:Vec::new(),location:String::new(),synthetic_weather:false,start:(2026,1,1),hours:1};
 let mut ledger=Ledger::admit(&plan).unwrap();ledger.begin_hour(1,0.0);ledger.book(Carrier::Electricity,EndUse::InteriorLighting,1000.0);ledger.record_flow(Flow::Import,1000.0);ledger.end_hour();let source=ledger.bytes();let figures=LedgerFigures::read(&source).unwrap();
 let view=with_choice(&ResultsViewState::default(),"currency","CHF").unwrap();let view=with_choice(&view,"electricityPerKwh","0.25").unwrap();let kept_view=with_kept_run(&view,&figures,&source);let kept=kept_runs(&kept_view);assert_eq!(kept.len(),1);assert_eq!(kept[0].1.basis.unwrap().currency(),"CHF");assert_eq!(kept[0].1.basis.unwrap().rates()[0],Some(0.25));
 let measure=Measure{system:crate::editor_config::display_units::UnitSystem::Si,locale:Locale::En};let same=report::comparable(&figures,&source,&assumptions(&view));let table=report::comparison_table(same,&kept,measure);let row=&table.rows[report::COMPARED-1];assert_eq!(row[3],"0.0");assert!(row[1].ends_with(" CHF")&&row[2].ends_with(" CHF"));
 let other=with_choice(&view,"currency","USD").unwrap();let changed=report::comparable(&figures,&source,&assumptions(&other));let table=report::comparison_table(changed,&kept,measure);let row=&table.rows[report::COMPARED-1];assert_eq!(row[3],"–");assert!(row[1].ends_with(" USD")&&row[2].ends_with(" CHF"));
 let other=with_choice(&view,"electricityPerKwh","0.3").unwrap();let changed=report::comparable(&figures,&source,&assumptions(&other));assert_eq!(report::comparison_table(changed,&kept,measure).rows[report::COMPARED-1][3],"–");
}


#[test]
fn kept_cost_basis_uses_the_declared_bounded_encoding() {
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../../../../📊️results/📑️report/🧪️tests/🧫️fixtures/comparison-basis.json")).unwrap();let saved=&fixture["saved"];
 let values=std::array::from_fn(|i|saved["values"][i].as_f64().unwrap());let rates=std::array::from_fn(|i|saved["rates"][i].as_f64());let basis=report::cost_basis::CostBasis::new(saved["currency"].as_str().unwrap(),rates).unwrap();let run=Comparable{values,basis:Some(basis)};
 let encoded=kept_text(&[(saved["name"].as_str().unwrap().into(),run)]);assert_eq!(encoded,saved["text"].as_str().unwrap());assert_eq!(kept_runs(&ResultsViewState{kept:encoded,..ResultsViewState::default()})[0].1,run);
}

#[test]
fn variation_drafts_are_window_local_bounded_and_previewed_in_both_languages() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/variation-preview.json")).unwrap();
    for product in fixture["products"].as_array().unwrap() {
        let axes = product["axes"].as_array().unwrap().iter().map(|count| crate::session::variation::Axis { parameter: crate::session::variation::Parameter::NorthAxis, target: None, values: vec![0.0; count.as_u64().unwrap() as usize] }).collect::<Vec<_>>();
        assert_eq!(crate::session::variation::run_count(&axes), product["count"].as_u64().unwrap() as usize);
    }
    let untouched = ResultsViewState::default();
    for case in fixture["cases"].as_array().unwrap() {
        let view = with_choice(&untouched, "section", "variation").unwrap();
        let slot = case["slot"].as_u64().unwrap();
        let view = with_choice(&view, &format!("parametric.{slot}.parameter"), case["parameter"].as_str().unwrap()).unwrap();
        let view = with_choice(&view, &format!("parametric.{slot}.values"), case["values"].as_str().unwrap()).unwrap();
        let stored = serde_json::to_string(&view).unwrap();
        let restored: ResultsViewState = serde_json::from_str(&stored).unwrap();
        assert_eq!(view, restored);
        assert!(untouched.parametric_axes.is_empty());
        for (locale, key, variants) in [(Locale::En, "en", "variantsEn"), (Locale::De, "de", "variantsDe")] {
            let lines = variation_preview::preview(&restored, &crate::model::Model::default(), locale);
            assert_eq!(lines[0], case[key].as_str().unwrap());
            let expected: Vec<&str> = case[variants].as_array().unwrap().iter().map(|line| line.as_str().unwrap()).collect();
            assert!(lines[1..].iter().map(String::as_str).eq(expected));
        }
        assert!(with_choice(&view, "parametric.0.values", &"x".repeat(513)).is_none());
        assert!(with_choice(&view, "parametric.3.values", "2").is_none());
    }
}

#[test]
fn variation_preview_rejects_an_unknown_entity() {
    let model = crate::examples::demo::model();
    let view = with_choice(&ResultsViewState::default(), "parametric.2.parameter", "materialThickness").unwrap();
    let view = with_choice(&view, "parametric.2.target", &u32::MAX.to_string()).unwrap();
    let view = with_choice(&view, "parametric.2.values", "0.1").unwrap();
    assert_eq!(variation_preview::preview(&view, &model, Locale::En)[0], "Input 3: The chosen element is not in the model.");
}

#[test]
fn saved_journal_is_window_local_bounded_and_drives_the_visible_queue() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/journal-view.json")).unwrap();
    let original = ResultsViewState::default();
    assert!(variation_preview::recorded_queue(&original, Locale::En).is_none());
    let saved = ResultsViewState { parametric_journal: fixture["journal"].as_str().unwrap().into(), ..original.clone() };
    assert!(saved.is_valid());
    let decoded: ResultsViewState = serde_json::from_str(&serde_json::to_string(&saved).unwrap()).unwrap();
    assert_eq!(decoded.parametric_journal, saved.parametric_journal);
    assert!(original.parametric_journal.is_empty());
    for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
        assert!(variation_preview::recorded_queue(&decoded, locale).unwrap().ends_with(fixture[key].as_str().unwrap()));
    }
    let limit = fixture["maxBytes"].as_u64().unwrap() as usize;
    assert!(ResultsViewState { parametric_journal: "x".repeat(limit), ..original.clone() }.is_valid());
    assert!(!ResultsViewState { parametric_journal: "x".repeat(limit + 1), ..original.clone() }.is_valid());
    assert!(!ResultsViewState { parametric_journal: "é".repeat(limit / 2 + 1), ..original }.is_valid());
}

#[test]
fn zone_results_keep_the_requested_scope_or_explain_why_unavailable() {
    use crate::results::ledger::{Ledger, LedgerPlan, Period, Quantity, SeriesSpec, ZoneHour, ZoneSpec};
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/zone-address.json")).unwrap();
    for row in law.as_array().unwrap() {
        let count = row["zones"].as_u64().unwrap() as u16;
        let requested = row["requested"].as_u64().unwrap() as u32;
        let section = Section::from_id(row["section"].as_str().unwrap());
        let zones = (1..=count).map(|zone| ZoneSpec { id: u32::from(zone), name: format!("Zone {zone}"), floor_area_m2: 1.0, multiplier: 1, counts_floor_area: true, ideal: true }).collect();
        let series = (0..count).map(|zone| SeriesSpec { quantity: Quantity::AirTemperature, zone: Some(zone), period: Period::Hour }).collect();
        let plan = LedgerPlan { sizing: None, faces: 0, zones, series, ignored_outputs: Vec::new(), approximations: Vec::new(),
            location: String::new(), synthetic_weather: true, start: (2027, 1, 1), hours: 1 };
        let mut ledger = Ledger::admit(&plan).unwrap();
        ledger.begin_hour(1, 0.0);
        for zone in 0..count {
            ledger.record_zone(usize::from(zone), ZoneHour { air_temperature_c: 20.0 + f64::from(zone), radiant_temperature_c: 20.0, ..ZoneHour::default() });
        }
        ledger.end_hour();
        let source = ledger.bytes();
        let figures = LedgerFigures::read(&source).unwrap();
        let view = ResultsViewState { zone: requested, ..ResultsViewState::default() };
        for locale in [Locale::En, Locale::De] {
            let shown = body(section, &figures, &source, &view, Measure { system: crate::editor_config::display_units::UnitSystem::Si, locale }).unwrap();
            let expected = row["expected"].as_str().unwrap();
            if expected == "missing" || expected == "empty" {
                assert!(shown.table.is_none() && shown.chart.is_none());
                let message = if expected == "missing" {
                    say(locale, "This zone number is outside the results. Choose a zone from this run.", "Diese Zonennummer liegt außerhalb der Ergebnisse. Wählen Sie eine Zone dieses Laufs.")
                } else {
                    say(locale, "This run has no zone results.", "Dieser Lauf enthält keine Zonenergebnisse.")
                };
                assert_eq!(shown.notice, Some(message));
                continue;
            }
            assert!(shown.notice.is_none());
            let table = shown.table.expect("available selection");
            if let Some(zone) = expected.strip_prefix("zone-") {
                if matches!(section, Section::Balance) { assert!(table.title.ends_with(&format!("Zone {zone}"))); }
                else {
                    let temperature = 19 + zone.parse::<u16>().unwrap();
                    assert_eq!(table.rows[0][1], format!("{temperature}{}00", say(locale, ".", ",")));
                }
            } else {
                assert!(table.title.starts_with(say(locale, "Heating load", "Heizlast")));
            }
        }
    }
}

#[test]
fn saved_queue_refuses_corrupt_and_illegal_rows_without_partial_progress() {
    use crate::editor_results::parametric::journal::{self, JournalReadRefusal};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/journal-view.json")).unwrap();
    let valid = fixture["journal"].as_str().unwrap();
    for case in fixture["refusals"].as_array().unwrap() {
        let kind = case["kind"].as_str().unwrap();
        let journal = if kind == "capacity" { "x".repeat(fixture["maxBytes"].as_u64().unwrap() as usize + 1) } else { format!("{valid}{}", case["append"].as_str().unwrap()) };
        let reason = match kind { "malformed" => JournalReadRefusal::Malformed, "sequence" => JournalReadRefusal::Sequence, "capacity" => JournalReadRefusal::Capacity, _ => panic!("unknown case") };
        assert_eq!(journal::read_checked(&journal).err(), Some(reason));
        let view = ResultsViewState { parametric_journal: journal, ..Default::default() };
        for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
            assert_eq!(variation_preview::recorded_queue(&view, locale).as_deref(), case[key].as_str());
        }
    }
}

#[test]
fn saved_variation_status_table_uses_the_complete_saved_plan_and_is_not_live() {
    use crate::editor_results::parametric::journal;
    use crate::session::run_queue::QueueEvent;
    use crate::session::variation::{Parameter, Setting};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/journal-view.json")).unwrap();
    let saved = &fixture["savedStatus"];
    assert_eq!(saved["maxRuns"].as_u64(), Some(16));
    let plan = std::iter::once(Vec::new()).chain((1..16).map(|index| vec![if index == 1 { Setting { parameter: Parameter::MaterialThickness, target: Some(crate::model::EntityId(u32::MAX)), value: 0.1 } } else { Setting { parameter: Parameter::NorthAxis, target: None, value: index as f64 } }])).collect::<Vec<_>>();
    let events = [QueueEvent::<Comparable>::Queued { plan, base_revision: [7; 32], queue: 9 }, QueueEvent::Requested { index: 0 }, QueueEvent::Bound { index: 0, run: 13 }];
    let journal = journal::append("", &events).unwrap();
    let view = ResultsViewState { section: "variation".into(), parametric_journal: journal.clone(), ..Default::default() };
    let mut changed = view.clone();
    changed.parametric_axes = "unrelated new draft".into();
    for (locale, title, first, last) in [(Locale::En, saved["enTitle"].as_str().unwrap(), saved["enFirst"].as_str().unwrap(), saved["enLast"].as_str().unwrap()), (Locale::De, saved["deTitle"].as_str().unwrap(), saved["deFirst"].as_str().unwrap(), saved["deLast"].as_str().unwrap())] {
        let (_, table) = variation_preview::recorded(&view, locale);
        let table = table.unwrap();
        assert_eq!(table.title, title);
        assert_eq!(table.rows.len(), 16);
        assert_eq!(table.rows[0][0], first);
        assert_eq!(table.rows[15][0], last);
        assert_eq!(table.rows[0][1], if locale == Locale::En { "running" } else { "läuft" });
        assert_eq!(table.rows[15][1], if locale == Locale::En { "waiting" } else { "wartet" });
        assert_eq!(table.rows, variation_preview::recorded(&changed, locale).1.unwrap().rows);
        table_node("variation.saved-runs", &table, 0).unwrap();
        render(None, &EnergyModelConfig::default(), &view, None, &EnergyModelSnapshot::default(), None, &TreeWindows::unhosted(), locale).unwrap();
        for refused in [format!("{journal}|bad"), format!("{journal}|r~0"), "x~9".to_string()] {
            let refused = ResultsViewState { parametric_journal: refused, ..view.clone() };
            assert!(variation_preview::recorded(&refused, locale).1.is_none());
        }
        assert!(variation_preview::recorded(&ResultsViewState::default(), locale).1.is_none());
    }
}

#[test]
fn variant_preview_wraps_complete_unicode_labels_without_rejecting_the_window() {
    use crate::session::variation::Parameter;
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/variation-unicode-wrap.json")).unwrap();
    let capacity = law["maximumBytes"].as_u64().unwrap() as usize;
    for row in law["rows"].as_array().unwrap() {
        let prefix = row["prefix"].as_str().unwrap().repeat(row["repeat"].as_u64().unwrap() as usize);
        let text = prefix + row["rest"].as_str().unwrap();
        let parts = variation_preview::preview_parts(&text);
        assert_eq!(parts.concat(), text);
        let lengths = parts.iter().map(|part| part.len()).collect::<Vec<_>>();
        assert_eq!(serde_json::json!(lengths), row["bytes"]);
    }
    let mut model = crate::examples::bestest_650::model();
    let count = law["targetScalars"].as_u64().unwrap() as usize;
    let material = law["material"].as_str().unwrap().repeat(count);
    let opening = law["opening"].as_str().unwrap().repeat(count);
    model.materials[0].name = material.clone();
    model.fenestrations[0].name = opening.clone();
    let snapshot = EnergyModelSnapshot::from_model(&model).unwrap();
    let mut view = ResultsViewState::default();
    for (index, parameter, target, value) in [
        (0, Parameter::MaterialThickness, model.materials[0].id.0, "0.12"),
        (1, Parameter::WindowUValue, model.fenestrations[0].id.0, "1.1"),
    ] {
        for (field, input) in [("parameter", parameter.id().to_owned()), ("target", target.to_string()), ("values", value.to_owned())] {
            view = with_choice(&view, &format!("parametric.{index}.{field}"), &input).unwrap();
        }
    }
    for locale in [Locale::En, Locale::De] {
        let descriptions = variation_preview::preview(&view, &model, locale);
        let long = descriptions.iter().find(|text| text.contains(material.as_str()) && text.contains(opening.as_str())).unwrap();
        let parts = variation_preview::preview_parts(long);
        assert!(long.len() > capacity && parts.len() > 1);
        assert!(parts.iter().all(|part| part.len() <= capacity));
        assert_eq!(parts.concat().as_str(), long.as_str());
        variation_preview::render(&view, &snapshot, locale, Vec::new()).unwrap();
    }
}
