use super::*;

fn text(node: BuiltNode) -> String {
    semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |root| serde_json::to_string(root).expect("window projects"))
}
use semio_framework_tool_run::{ToolRunId, ToolRunIdentity};
use std::collections::BTreeSet;
use std::sync::Arc;

struct RunViewFixture{tool_id:String,identity:ToolRunIdentity,state:ToolRunState,progress:semio_framework_tool_run::ToolRunProgress,entities:semio_framework_tool_run_entities::EntityMap}
impl RunViewFixture{
 fn borrowed(&self)->ToolRunView<'_>{ToolRunView{tool_id:&self.tool_id,identity:self.identity,state:self.state,provisional_entities:&self.entities,progress:&self.progress,payload:None}}
}
fn view(state:ToolRunState)->RunViewFixture{
 let identity=ToolRunIdentity::new(ToolRunId{app_instance_id:1,run:4},[0;32]);
 RunViewFixture{tool_id:tools::simulation::TOOL_ID.into(),identity,state,entities:Default::default(),progress:semio_framework_tool_run::ToolRunProgress{identity,sequence:0,state,stage:0,completed:0,total:None,counters:Vec::new(),units_per_second:0.0,conflicts:0,steps:semio_framework_tool_run::ToolRunStepRing::new()}}
}

#[test]
fn actions_are_localized_and_registered_as_interactive() {
    let definition = definition();
    let own: Vec<_> = crate::window_shared_command_definitions().into_iter().filter(|action| [SET_SETTINGS_ACTION_ID, SET_RESULT_FIELD_ACTION_ID, crate::editor_commands::SET_RUN_PERIOD_ACTION_ID].contains(&action.id.as_str())).collect();
    assert_eq!(own.iter().map(|action| action.id.as_str()).collect::<Vec<_>>(), [SET_SETTINGS_ACTION_ID, SET_RESULT_FIELD_ACTION_ID, crate::editor_commands::SET_RUN_PERIOD_ACTION_ID]);
    assert!(own.iter().all(|action| action.semantics.execution.interactive_job == InteractiveJobClassification::Migrated));
    assert_eq!(definition.label, LocalizedLabel::native("Energy simulation", "Energiesimulation"));
    for action in &own {
        assert!(
            semio_ui_locale::Terminology::ALL.iter().all(|&terminology| action.label.resolve(terminology, Locale::En) != action.label.resolve(terminology, Locale::De)),
            "action {} is not really translated",
            action.id
        );
    }
}

#[test]
fn an_idle_window_still_renders_the_editable_run_settings_and_the_framework_start_chord() {
    let model = crate::model::Model::default();
    let text = text(render(None, &EnergyModelConfig::default(), &model.run_period, None, None, None, &Default::default(), Locale::En));
    assert!(text.contains("energy-settings"), "the settings block must render without a run");
    assert!(text.contains("energy-setting-run-period"));
    assert!(text.contains("energy-simulation-start-hint"));
    assert!(text.contains("mod+enter"));
}

#[test]
fn the_window_reads_the_run_state_from_the_framework_ledger_view() {
    let model = crate::model::Model::default();
    for state in ToolRunState::ALL {
        for locale in [Locale::En, Locale::De] {
            let text = text(render(Some(view(state).borrowed()), &EnergyModelConfig::default(), &model.run_period, None, None, None, &Default::default(), locale));
            assert!(text.contains(state.label().text(locale)), "state {state:?} renders its framework label in {locale:?}");
            assert!(!text.contains("aria-live="));
            assert!(!text.contains("role=status"));
            let tree: serde_json::Value = serde_json::from_str(&text).unwrap();
            fn status(node: &serde_json::Value) -> Option<&serde_json::Value> {
                if node["key"] == "energy-simulation-live-region" { return Some(node); }
                node["children"].as_array()?.iter().find_map(status)
            }
            let status = status(&tree).expect("status node exists");
            assert_eq!(status["accessibility"]["live"], "polite");
            if !state.is_terminal() { assert_eq!(status["activity"], "loading"); }
        }
    }
    let foreign = RunViewFixture { tool_id: "otherTool".into(), ..view(ToolRunState::Running) };
    assert!(text(render(Some(foreign.borrowed()), &EnergyModelConfig::default(), &model.run_period, None, None, None, &Default::default(), Locale::En)).contains("No energy simulation run"));
}

#[test]
fn aborted_energy_run_remains_visible_without_an_accepted_result(){
 let model=crate::model::Model::default();let run=view(ToolRunState::Aborted);
 for (locale,result) in [(Locale::En,"No result was accepted"),(Locale::De,"Kein Ergebnis wurde übernommen")]{let rendered=text(render(Some(run.borrowed()),&EnergyModelConfig::default(),&model.run_period,None,None,None,&Default::default(),locale));assert!(rendered.contains(ToolRunState::Aborted.label().text(locale)));assert!(rendered.contains(result));assert!(!rendered.contains("No energy simulation run"));assert!(!rendered.contains("Kein Energiesimulationslauf"));}
}

#[test]
fn both_authored_languages_produce_different_text_and_the_framework_chords() {
    let model = crate::model::Model::default();
    let english = text(render(None, &EnergyModelConfig::default(), &model.run_period, None, None, None, &Default::default(), Locale::En));
    let german = text(render(None, &EnergyModelConfig::default(), &model.run_period, None, None, None, &Default::default(), Locale::De));
    assert_ne!(english, german);
    assert!(german.contains("Laufeinstellungen"));
    assert!(english.contains("Run settings"));
    for action in [ToolRunAction::Start, ToolRunAction::Pause, ToolRunAction::Step, ToolRunAction::Abort, ToolRunAction::Finalize] {
        assert!(english.contains(action.chord()), "chord of {action:?} is rendered");
    }
}

#[test]
fn the_result_field_action_offers_exactly_the_published_fields_and_the_window_renders_the_current_one() {
    use crate::editor_config::ResultField;
    let declared = crate::window_shared_command_definitions();
    let action = declared.iter().find(|action| action.id == SET_RESULT_FIELD_ACTION_ID).expect("the editor declares set-result-field");
    assert_eq!(action.kind, ActionKind::View, "recolouring reads the document, it never mutates it");
    let arg = action.args.iter().find(|arg| arg.id == "field").expect("the field argument");
    let options: Vec<&str> = match &arg.schema {
        semio_plugin::ArgSchema::String { options, .. } => options.iter().map(|option| option.value.as_str()).collect(),
        other => panic!("the field argument is a single-choice select, found {other:?}"),
    };
    assert_eq!(options, ResultField::ALL.iter().map(|field| field.id()).collect::<Vec<_>>(), "every published field is offerable and nothing else is");

    let model = crate::model::Model::default();
    let mut settings = EnergyModelConfig::default();
    settings.result_field = ResultField::SolarTransmitted.id().into();
    let english = text(render(None, &settings, &model.run_period, None, None, None, &Default::default(), Locale::En));
    assert!(english.contains("Solar transmitted"), "the window reads back the field it will be recoloured by: {english}");
    assert!(english.contains(SET_RESULT_FIELD_ACTION_ID), "the settings node names the verb that changes it");
    let german = text(render(None, &settings, &model.run_period, None, None, None, &Default::default(), Locale::De));
    assert!(german.contains("Solare Transmission"), "and in German: {german}");
}

#[test]
fn the_window_kind_and_body_key_equal_the_run_session_literal() {
    assert_eq!(crate::session::ENERGY_SIMULATION_WINDOW_KIND_ID, crate::windows::simulation::WINDOW_KIND_ID);
    assert_eq!(crate::session::ENERGY_SIMULATION_WINDOW_KIND_ID, crate::windows::simulation::BODY_KEY, "the simulation window's body key IS its kind id");
}

#[test]
fn actual_weather_identity_and_native_select_clear_bindings_are_rendered(){
 fn find<'a>(node:&'a serde_json::Value,key:&str)->Option<&'a serde_json::Value>{
  if node["key"]==key{return Some(node);}
  node["children"].as_array()?.iter().find_map(|child|find(child,key))
 }
 let law:serde_json::Value=serde_json::from_str(include_str!("weather.json")).unwrap();
 let link=store::ArtifactLink { target:semio_framework_artifact_reference::ArtifactRef::parse_uri(law["target"].as_str().unwrap()).unwrap(),pin:store::LinkPin::Head,role:law["role"].as_str().unwrap().into() };
 let model=crate::model::Model::default();
 for (tag,locale) in [("en",Locale::En),("de",Locale::De)]{
  let rendered=text(render(None,&EnergyModelConfig::default(),&model.run_period,Some(&link),None,None, &Default::default(), locale));
  assert!(rendered.contains(law["target"].as_str().unwrap()));
  assert!(rendered.contains(law["selectAction"].as_str().unwrap()));
  assert!(rendered.contains(law["clearAction"].as_str().unwrap()));
  assert!(rendered.contains("energy-weather-clear"));
  let tree:serde_json::Value=serde_json::from_str(&rendered).unwrap();
  let parent=find(&tree,"energy-weather-address").expect("weather address row");
  let input=find(parent,"energy-weather-address-input").expect("weather address input");
  assert_eq!(input["accessibility"]["label"],law["accessibleNames"][tag]);
 }
}

#[test]
fn actual_meter_counters_render_kwh_in_both_languages(){
 let law:serde_json::Value=serde_json::from_str(include_str!("meters.json")).unwrap();
 let mut run=view(ToolRunState::Running);
 for (counter,key) in [(crate::session::EnergySimulationRunCounter::HeatingWh,"heatingWh"),(crate::session::EnergySimulationRunCounter::CoolingWh,"coolingWh"),(crate::session::EnergySimulationRunCounter::FacilityElectricityWh,"facilityWh")]{
  run.progress.counters.push(semio_framework_tool_run::ToolRunCounter{counter:counter.index(),value:law[key].as_u64().unwrap()});
 }
 for locale in [Locale::En,Locale::De]{
  let rendered=text(render(Some(run.borrowed()),&EnergyModelConfig::default(),&crate::model::Model::default().run_period,None,None,None, &Default::default(), locale));
  for key in ["heatingKwh","coolingKwh","facilityKwh"]{assert!(rendered.contains(law[key].as_str().unwrap()),"{rendered}");}
  assert!(rendered.contains(say(locale,"Heating","Heizen")));
  assert!(rendered.contains(say(locale,"Cooling","Kühlen")));
 }
}

fn states() -> serde_json::Value {
    serde_json::from_str(include_str!("weather-states.json")).unwrap()
}

#[test]
fn the_exact_portable_station_previews_and_enables_a_run_without_a_link_reply() {
    let rule: serde_json::Value = serde_json::from_str(include_str!("portable-preview.json")).unwrap();
    let selected = store::ArtifactLink {
        target: semio_framework_artifact_reference::ArtifactRef::parse_uri(rule["target"].as_str().unwrap()).unwrap(),
        pin: store::LinkPin::Checkpoint { id: rule["pin"].as_str().unwrap().into() },
        role: "weather".into(),
    };
    let capture = crate::snapshot::portable_weather::PortableWeather {
        link: selected.clone(),
        source: semio_framework_value::paged::PagedUtf8::try_from_str(rule["source"].as_str().unwrap()).unwrap(),
    };
    let mut different = selected.clone();
    different.pin = store::LinkPin::Head;
    let model = crate::model::Model::default();
    for (tag, locale) in [("en", Locale::En), ("de", Locale::De)] {
        for (link, usable) in [(&selected, true), (&different, false)] {
            let identity = semio_framework_pack_json::to_json_string(link);
            let refused = epw_binding::Station::refused(&identity, "unresolved");
            let station = transient::EnergySimulationWindowTransient { station: semio_framework_pack_json::to_json_string(&refused), ..Default::default() };
            let rendered = text(render(None, &EnergyModelConfig::default(), &model.run_period, Some(link), Some(&capture), None, &station, locale));
            assert_eq!(rendered.contains(rule["label"][tag].as_str().unwrap()), usable, "{rendered}");
            let storage = if usable { "included" } else { "separate" };
            assert!(rendered.contains(rule["storage"][storage][tag].as_str().unwrap()), "{rendered}");
            assert_eq!(rendered.contains("energy-run-start"), usable, "{rendered}");
            assert_eq!(rendered.contains("energy-weather-station-problem"), !usable, "{rendered}");
            assert_eq!(rendered.contains("energy-weather-preview-problem"), usable, "{rendered}");
        }
        let identity = semio_framework_pack_json::to_json_string(&selected);
        let reading = epw_binding::Station::reading(&identity);
        let station = transient::EnergySimulationWindowTransient { station: semio_framework_pack_json::to_json_string(&reading), ..Default::default() };
        let rendered = text(render(None, &EnergyModelConfig::default(), &model.run_period, Some(&selected), Some(&capture), None, &station, locale));
        assert!(rendered.contains("energy-weather-station-reading"), "{rendered}");
        assert!(rendered.contains("energy-run-start"), "{rendered}");
    }
}

#[test]
fn a_model_without_weather_says_so_and_offers_every_built_in_choice_and_the_import() {
    let law = states();
    let period = crate::model::Model::default().run_period;
    for (tag, locale) in [("en", Locale::En), ("de", Locale::De)] {
        let rendered = text(render(None, &EnergyModelConfig::default(), &period, None, None, None, &Default::default(), locale));
        assert!(rendered.contains(law["required"][tag].as_str().unwrap()), "{rendered}");
        assert!(rendered.contains(law["import"][tag].as_str().unwrap()), "{rendered}");
        for choice in law["choices"].as_array().unwrap() {
            assert!(rendered.contains(choice.as_str().unwrap()), "{rendered}");
        }
        assert!(!rendered.contains("energy-weather-preview"));
    }
    assert!(definition().actions.iter().any(|action| action.id == semio_framework::OPEN_ARTIFACT_FILE_ACTION_ID), "the shell performs the import only for a declared action");
}

#[test]
fn the_built_in_denver_source_previews_place_coverage_temperature_and_sun() {
    let law = states();
    let period = crate::model::Model::default().run_period;
    let link = EnergyWeatherSource::DenverTmy3.link().unwrap();
    for (tag, locale) in [("en", Locale::En), ("de", Locale::De)] {
        let rendered = text(render(None, &EnergyModelConfig::default(), &period, Some(&link), None, None, &Default::default(), locale));
        assert!(rendered.contains(law["preview"][tag].as_str().unwrap()), "{rendered}");
        assert!(rendered.contains("DENVER INTL AP"));
        assert!(rendered.contains("8760"));
        for leaf in law["previewLeaves"].as_array().unwrap() {
            assert!(rendered.contains(leaf.as_str().unwrap()), "{rendered}");
        }
        assert!(!rendered.contains("energy-weather-required"));
    }
}

#[test]
fn a_final_run_of_another_document_revision_is_marked_outdated_with_a_rerun() {
    let law = states();
    let period = crate::model::Model::default().run_period;
    let link = EnergyWeatherSource::DenverTmy3.link().unwrap();
    for (tag, locale) in [("en", Locale::En), ("de", Locale::De)] {
        let run = view(ToolRunState::Finalized);
        let current = text(render(Some(run.borrowed()), &EnergyModelConfig::default(), &period, Some(&link), None, Some([0; 32]), &Default::default(), locale));
        assert!(!current.contains("energy-results-outdated") && !current.contains("energy-results-rerun"));
        let changed = text(render(Some(run.borrowed()), &EnergyModelConfig::default(), &period, Some(&link), None, Some([9; 32]), &Default::default(), locale));
        assert!(changed.contains(law["outdated"][tag].as_str().unwrap()), "{changed}");
        assert!(changed.contains(law["rerun"][tag].as_str().unwrap()), "{changed}");
        assert!(changed.contains(ToolRunAction::Start.id()));
    }
}

#[test]
fn a_run_that_could_not_read_an_unopened_weather_file_says_to_open_it() {
    let law = states();
    let period = crate::model::Model::default().run_period;
    let link = EnergyWeatherSource::DenverTmy3.link().unwrap();
    for (tag, locale) in [("en", Locale::En), ("de", Locale::De)] {
        let mut run = view(ToolRunState::Faulted);
        run.progress.steps.push(semio_framework_tool_run::ToolRunStep { sequence: 1, kind: semio_framework_tool_run::ToolRunStepKind::Danger, stage: 0, reason: crate::session::EnergySimulationRunReason::WeatherNotOpen.code(), subject: None, repeat: 1, args: Vec::new() });
        let rendered = text(render(Some(run.borrowed()), &EnergyModelConfig::default(), &period, Some(&link), None, Some([0; 32]), &Default::default(), locale));
        assert!(rendered.contains(law["notOpen"][tag].as_str().unwrap()), "{rendered}");
    }
}

#[test]
fn every_control_sits_inside_a_tree_section() {
    fn holds(node: &serde_json::Value, key: &str) -> bool {
        node["key"] == key || node["children"].as_array().is_some_and(|children| children.iter().any(|child| holds(child, key)))
    }
    let law = states();
    let period = crate::model::Model::default().run_period;
    let link = EnergyWeatherSource::DenverTmy3.link().unwrap();
    let run = view(ToolRunState::Finalized);
    let rendered = text(render(Some(run.borrowed()), &EnergyModelConfig::default(), &period, Some(&link), None, Some([9; 32]), &Default::default(), Locale::En));
    let tree: serde_json::Value = serde_json::from_str(&rendered).unwrap();
    let sections = tree["children"].as_array().expect("the tree has sections");
    assert!(sections.iter().all(|section| section["component"]["type"] == "treeSection"), "{rendered}");
    for control in law["controls"].as_array().unwrap() {
        let key = control.as_str().unwrap();
        assert!(sections.iter().any(|section| holds(section, key)), "{key} is outside every section: {rendered}");
    }
}


#[test]
fn getting_started_uses_localized_tree_nodes_and_actual_run_actions() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("getting-started.json")).unwrap();
    let model = crate::model::Model::default();
    for (locale, tag) in [(Locale::En, "en"), (Locale::De, "de")] {
        let guide = getting_started::node(locale);
        assert_eq!(guide.id, fixture["id"].as_str().unwrap()); assert_eq!(guide.label, fixture["title"][tag].as_str().unwrap());
        let steps = fixture["steps"].as_array().unwrap(); assert_eq!(guide.children.len(), steps.len());
        for (node, expected) in guide.children.iter().zip(steps) { assert_eq!(node.id, expected["id"].as_str().unwrap()); assert!(node.label.starts_with(expected[tag].as_str().unwrap())); }
        let run = &guide.children[2].label;
        for action in [ToolRunAction::Start, ToolRunAction::Abort] { assert!(run.contains(action.chord())); assert!(run.contains(action.label().text(locale))); }
        let projected = text(render(None, &EnergyModelConfig::default(), &model.run_period, None, None, None, &Default::default(), locale));
        assert!(projected.contains(fixture["id"].as_str().unwrap()));
        for step in steps { assert!(projected.contains(step["id"].as_str().unwrap())); }
    }
}

#[test]
fn captured_station_is_rendered_only_for_its_selected_revision() {
    let law: serde_json::Value = serde_json::from_str(include_str!("captured-station.json")).unwrap();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("portable-preview.json")).unwrap();
    let selected = store::ArtifactLink {
        target: semio_framework_artifact_reference::ArtifactRef::parse_uri(fixture["target"].as_str().unwrap()).unwrap(),
        pin: store::LinkPin::Checkpoint { id: fixture["pin"].as_str().unwrap().into() },
        role: "weather".into(),
    };
    let capture = crate::snapshot::portable_weather::PortableWeather {
        link: selected.clone(),
        source: semio_framework_value::paged::PagedUtf8::try_from_str(fixture["source"].as_str().unwrap()).unwrap(),
    };
    let mut linked_weather = crate::session::denver_summary().unwrap().clone();
    linked_weather.location = "Wrong linked station".into();
    let linked = epw_binding::Station::ready(semio_framework_pack_json::to_json_string(&selected), linked_weather);
    let revision = serde_json::from_value(law["revision"].clone()).unwrap();
    let mut captured_weather = crate::session::denver_summary().unwrap().clone();
    captured_weather.location = law["location"].as_str().unwrap().into();
    let value = epw_binding::Station::ready(semio_framework_pack_json::to_json_string(&selected), &captured_weather);
    let station = transient::CapturedStation { revision, station: value };
    let answer = semio_framework_pack_json::to_json_string(&station);
    for (revision, expected) in [(Some(revision), true), (Some([8; 32]), false), (None, false)] {
        assert_eq!(!epw_binding::current_station_writes("station-window", &answer, Some(&selected), revision).is_empty(), expected);
    }
    let view = transient::EnergySimulationWindowTransient { station: semio_framework_pack_json::to_json_string(&linked), captured_station: Some(station) };
    let model = crate::model::Model::default();
    for locale in [Locale::En, Locale::De] {
        let show = |revision| text(render(None, &EnergyModelConfig::default(), &model.run_period, Some(&selected), Some(&capture), revision, &view, locale));
        let current = show(Some([7; 32]));
        assert!(current.contains("energy-weather-temperature"), "{current}");
        let stale = show(Some([8; 32]));
        assert!(!stale.contains("energy-weather-temperature"), "{stale}");
        assert!(!show(None).contains("energy-weather-temperature"));
        assert!(!stale.contains("Wrong linked station"));
        let mut other = selected.clone();
        other.pin = store::LinkPin::Head;
        let other_view = text(render(None, &EnergyModelConfig::default(), &model.run_period, Some(&other), Some(&capture), Some([7; 32]), &view, locale));
        assert!(!other_view.contains("energy-weather-temperature"));
    }
}
