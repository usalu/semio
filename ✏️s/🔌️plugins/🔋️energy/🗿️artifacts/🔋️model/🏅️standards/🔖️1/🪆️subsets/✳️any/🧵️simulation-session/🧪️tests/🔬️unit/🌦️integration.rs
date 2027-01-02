//! 🌦️ Public Energy run definition and weather integration laws.
extern crate semio_os_kernel as store;
extern crate semio_s_plugin_energy_engine_model as model;
extern crate semio_s_artifact_energy_model_snapshot as snapshot;
extern crate semio_s_artifact_energy_model_examples as examples;
use semio_s_artifact_energy_model_session::*;
use semio_s_plugin_energy_engine_kernel::SimulationConfig;
use semio_s_plugin_energy_engine_model::Model;
use semio_s_plugin_energy_engine_sim_wire::EnergyJobStage;
use semio_s_artifact_energy_model_snapshot::original::EnergyModelSnapshot;
use semio_framework_artifact_reference::io::text::artifact_reference::ArtifactReferenceText;
use semio_framework_job::{InteractiveJob, InteractiveJobCloseStep, JobOutcomeBorrow, RetainedCloneGrant};
use semio_framework_value::RetirementDemand;
use semio_framework_tool_run::{ToolRunId, ToolRunIdentity, ToolRunProgress, ToolRunState, ToolRunStepRing, ToolRunTick};
use semio_ui_locale::{Locale, Terminology, LocalizedLabel};
use std::sync::Arc;
const RUN_SCHEMA: &str = include_str!("../../../✏️editor/🧵️simulation-session/🔣️.json");
include!("📋️support.rs");

//#region ⏯️Definition
#[test]
fn run_definition_matches_the_schema_source_of_record() {
    let schema: serde_json::Value = serde_json::from_str(RUN_SCHEMA).unwrap();
    let table = &schema["x-semio-toolRun"];
    let definition = energy_simulation_run_definition();
    definition.validate().expect("the run definition is valid");
    let text = |label: &LocalizedLabel, locale| label.resolve(Terminology::Native, locale).to_string();
    assert_eq!(definition.mutating, table["mutating"].as_bool().unwrap());
    assert_eq!(serde_json::to_value(definition.rebase).unwrap(), table["rebase"]);
    assert_eq!(serde_json::to_value(definition.reconfigure).unwrap(), table["reconfigure"]);
    assert_eq!(serde_json::to_value(definition.trace).unwrap(), table["trace"]);
    assert_eq!(definition.run_job.as_str(), table["runJob"]);
    assert!(definition.revalidate_job.is_none());
    assert_eq!(serde_json::to_value(&definition.settings).unwrap(), table["settings"]);
    assert_eq!((text(&definition.unit, Locale::En), text(&definition.unit, Locale::De)), (table["unit"]["en"].as_str().unwrap().to_string(), table["unit"]["de"].as_str().unwrap().to_string()));
    let rows = |key: &str| table[key].as_array().unwrap().clone();
    assert_eq!(definition.stages.len(), rows("stages").len());
    for (stage, row) in definition.stages.iter().zip(rows("stages")) {
        assert_eq!((stage.id.as_str(), text(&stage.label, Locale::En), text(&stage.label, Locale::De)), (row["id"].as_str().unwrap(), row["en"].as_str().unwrap().to_string(), row["de"].as_str().unwrap().to_string()));
    }
    assert_eq!(definition.counters.len(), rows("counters").len());
    for (counter, row) in definition.counters.iter().zip(rows("counters")) {
        assert_eq!((counter.id.as_str(), text(&counter.label, Locale::En), text(&counter.label, Locale::De)), (row["id"].as_str().unwrap(), row["en"].as_str().unwrap().to_string(), row["de"].as_str().unwrap().to_string()));
    }
    assert_eq!(definition.reasons.len(), rows("reasons").len());
    for (reason, row) in definition.reasons.iter().zip(rows("reasons")) {
        assert_eq!(u64::from(reason.code), number(&row["code"]));
        assert_eq!(reason.id, row["id"].as_str().unwrap());
        assert_eq!(serde_json::to_value(reason.verdict).unwrap(), row["verdict"]);
        assert_eq!((text(&reason.template, Locale::En), text(&reason.template, Locale::De)), (row["en"].as_str().unwrap().to_string(), row["de"].as_str().unwrap().to_string()));
        let placeholders = row["args"].as_array().unwrap().len();
        for locale in [Locale::En, Locale::De] {
            assert_eq!((0..4).filter(|index| text(&reason.template, locale).contains(&format!("{{{index}}}"))).count(), placeholders, "reason {} {locale:?} placeholders", reason.id);
        }
        assert_ne!(text(&reason.template, Locale::En), text(&reason.template, Locale::De), "reason {} is not really translated", reason.id);
    }
}

#[test]
fn every_numerical_stage_maps_into_the_declared_run_pipeline_in_order() {
    let stages = [
        EnergyJobStage::Validate,
        EnergyJobStage::ResolveWeather,
        EnergyJobStage::Precompute,
        EnergyJobStage::InitializeZones,
        EnergyJobStage::InitializeSurfaces,
        EnergyJobStage::InitializeWarmupHistory,
        EnergyJobStage::WarmupTimestep,
        EnergyJobStage::WarmupConvergence,
        EnergyJobStage::StartRun,
        EnergyJobStage::RunZoneTimestep,
        EnergyJobStage::AggregateZone,
        EnergyJobStage::AggregateFacility,
        EnergyJobStage::PublishTimestep,
        EnergyJobStage::Finalize,
        EnergyJobStage::Size,
        EnergyJobStage::FinalizeSummaries,
        EnergyJobStage::FinalizeMetrics,
        EnergyJobStage::FinalizeEconomics,
        EnergyJobStage::BuildResults,
        EnergyJobStage::PublishFinal,
        EnergyJobStage::EncodeOutput,
        EnergyJobStage::Complete,
    ];
    let mapped: Vec<u16> = stages.iter().map(|stage| EnergySimulationRunStage::of(*stage).index()).collect();
    assert!(mapped.windows(2).all(|pair| pair[0] <= pair[1]), "run stages advance monotonically with the numerical pipeline");
    assert_eq!(mapped.first(), Some(&EnergySimulationRunStage::Prepare.index()));
    assert_eq!(mapped.last(), Some(&EnergySimulationRunStage::Encode.index()));
}
//#endregion ⏯️Definition

//#region 🌦️WeatherSources
/// 🚪️ Starts the fixture scenario through the one document path, with the given weather slot and linked reply.
fn document_run(uri: Option<&str>, reply: Option<Vec<u8>>) -> Result<EnergySimulationRunJob, semio_framework::Fault> {
    document_run_replied(uri, reply.map(Ok))
}

fn document_run_replied(uri: Option<&str>, reply: Option<Result<Vec<u8>, semio_framework::Fault>>) -> Result<EnergySimulationRunJob, semio_framework::Fault> {
    let (_, template) = scenario();
    let mut model = crate::examples::bestest_600::model();
    model.run_period.end_month = model.run_period.start_month;
    model.run_period.end_day = model.run_period.start_day;
    let value = match uri {
        Some(uri) => EnergyModelSnapshot::weathered_document_value(&model, &weather_link(uri)),
        None => EnergyModelSnapshot::document_value(&model),
    };
    let snapshot = Arc::new(EnergyModelSnapshot::from_document(value).expect("scenario document"));
    let port = semio_plugin_decl_views::tool_run_contract::ToolRunJobPort::default();
    EnergySimulationRunJob::for_document(identity(), snapshot, template, port, |_, waker| {
        let registry = semio_plugin_actor_host::requests::RequestRegistry::new();
        let receiver = registry.for_instance(71).request_retained(waker, |req| semio_framework::kernel::Effect::LinkResolve { req, link: "law".into() })?;
        let requests = registry.drain();
        assert_eq!(requests.len(), 1, "a linked source asks the host exactly once");
        let mut reply = reply;
        assert!(registry.resolve_original(semio_framework::kernel::RequestId(1), &mut reply).is_ok());
        registry.release_completed(semio_framework::kernel::RequestId(1));
        Ok(receiver)
    })
}

fn settle(job: EnergySimulationRunJob) -> (Stepped, ToolRunProgress) {
    let mut fixture = RunFixture::from_job(job);
    let run = drive(&mut fixture, semio_framework_job::INTERACTIVE_LANE_FUEL);
    let mut progress = run.ticks.iter().rev().find_map(|tick| tick.progress.clone()).expect("a settled run published progress");
    progress.steps = ToolRunStepRing::new();
    for step in run.ticks.iter().flat_map(|tick| tick.steps.iter()) {
        progress.steps.push(step.clone());
    }
    close(&mut fixture);
    (run.settled, progress)
}


fn shifted_denver_pack(offset: f64) -> Vec<u8> {
    use pack::snapshot::ArtifactPack;
    let mut epw = semio_s_artifact_stdio_epw::standards::energyplus::subsets::any::io::decode_epw(DENVER_EPW).expect("Denver decodes");
    for row in &mut epw.records {
        row.dry_bulb_temp = (row.dry_bulb_temp.parse::<f64>().expect("dry bulb") + offset).to_string();
    }
    epw.encode_pack()
}

#[test]
fn built_in_weather_choices_are_the_declared_reserved_links() {
    for (source, row) in EnergyWeatherSource::BUILT_IN.into_iter().zip(weather_law()["builtIn"].as_array().unwrap()) {
        assert_eq!(source.artifact_id().unwrap(), row["artifactId"].as_str().unwrap());
        assert_eq!(source.uri().unwrap(), row["uri"].as_str().unwrap());
        assert_eq!(EnergyWeatherSource::of(&weather_link(row["uri"].as_str().unwrap())), source);
        assert_ne!(source.label().resolve(semio_ui_locale::Terminology::ALL[0], Locale::En), source.label().resolve(semio_ui_locale::Terminology::ALL[0], Locale::De));
    }
}

#[test]
fn a_document_without_a_usable_weather_link_never_starts_a_run() {
    for row in weather_law()["refusals"].as_array().unwrap() {
        let fault = document_run(row["link"].as_str(), None).err().expect("the run is refused");
        assert_eq!(fault.code.0, row["code"].as_str().unwrap());
        assert!(fault.message.contains(" / "), "the refusal is stated in both languages: {}", fault.message);
    }
}

#[test]
fn different_weather_through_the_document_run_path_gives_different_results_and_is_recorded() {
    let law = weather_law();
    let uri = |index: usize| law["builtIn"][index]["uri"].as_str().unwrap().to_string();
    let denver = settle(document_run(Some(&uri(0)), None).expect("Denver run"));
    let synthetic = settle(document_run(Some(&uri(1)), None).expect("synthetic run"));
    let linked_uri = law["linked"]["uri"].as_str().unwrap();
    let offsets: Vec<f64> = law["linked"]["dryBulbOffsetsC"].as_array().unwrap().iter().map(|value| value.as_f64().unwrap()).collect();
    let cold = settle(document_run(Some(linked_uri), Some(shifted_denver_pack(offsets[0]))).expect("linked run"));
    let warm = settle(document_run(Some(linked_uri), Some(shifted_denver_pack(offsets[1]))).expect("shifted linked run"));
    for (settled, _) in [&denver, &synthetic, &cold, &warm] {
        assert_eq!(*settled, Stepped::Complete);
    }
    let meters = |progress: &ToolRunProgress| (counter_value(progress, EnergySimulationRunCounter::HeatingWh), counter_value(progress, EnergySimulationRunCounter::CoolingWh));
    assert_ne!(meters(&denver.1), meters(&synthetic.1));
    assert_ne!(meters(&cold.1), meters(&warm.1));
    assert!(meters(&cold.1).0 > meters(&warm.1).0, "the colder file needs more heating");
    assert_eq!(meters(&cold.1), meters(&denver.1), "the linked and the built-in route read the same file alike");

    let record = run_record(&denver.1);
    let weather = record.weather.expect("recorded weather");
    assert_eq!(weather.source, EnergyWeatherSource::DenverTmy3);
    assert_eq!(weather.hours, Some(law["denverHours"].as_u64().unwrap()));
    let summary = crate::denver_summary().expect("Denver summary");
    assert!((weather.latitude_deg.unwrap() - summary.latitude_deg).abs() < 0.005);
    assert!((weather.mean_dry_bulb_c.unwrap() - summary.mean_dry_bulb_c).abs() < 0.005);
    let settings = record.settings.expect("recorded settings");
    assert_eq!(u64::from(settings.warmup_days), law["settings"]["warmupDays"].as_u64().unwrap());
    assert_eq!(run_record(&synthetic.1).weather.map(|weather| (weather.source, weather.hours)), Some((EnergyWeatherSource::SyntheticTestClimate, None)));
    assert_eq!(run_record(&warm.1).weather.map(|weather| weather.source), Some(EnergyWeatherSource::Linked));
}

#[test]
fn pinned_portable_weather_runs_without_resolving_its_original_artifact() {
    use semio_framework_value::ToValue;
    let (_,template)=scenario();let mut model=crate::examples::bestest_600::model();model.run_period.end_month=model.run_period.start_month;model.run_period.end_day=model.run_period.start_day;
    let mut link=weather_link(weather_law()["linked"]["uri"].as_str().unwrap());link.pin=store::LinkPin::Checkpoint{id:"captured-checkpoint".into()};
    let capture=crate::snapshot::portable_weather::PortableWeather{link:link.clone(),source:semio_framework_value::paged::PagedUtf8::try_from_str(DENVER_EPW).unwrap()};
    let value=semio_framework_value::DslValue::object([("schema".into(),semio_framework_value::DslValue::String(crate::snapshot::ENERGY_MODEL_DOCUMENT_SCHEMA.into())),("model".into(),model.to_value()),("referencedModel".into(),semio_framework_value::DslValue::Null),("weatherLink".into(),link.to_value()),("portableWeather".into(),capture.to_value())]);
    let snapshot=Arc::new(EnergyModelSnapshot::from_document(value).unwrap());
    let job=EnergySimulationRunJob::for_document(identity(),snapshot,template,semio_plugin_decl_views::tool_run_contract::ToolRunJobPort::default(),|_,_|panic!("a captured pin must not request the host")).unwrap();
    let (settled,progress)=settle(job);assert_eq!(settled,Stepped::Complete);assert_eq!(counter_value(&progress,EnergySimulationRunCounter::WeatherRecords),8760);assert_eq!(run_record(&progress).weather.unwrap().source,EnergyWeatherSource::Linked);
}

#[test]
fn design_conditions_select_their_engine_environment_and_differ() {
    let law = weather_law();
    let uri = |index: usize| law["builtIn"][index]["uri"].as_str().unwrap().to_string();
    let heating = settle(document_run(Some(&uri(2)), None).expect("heating design run"));
    let cooling = settle(document_run(Some(&uri(3)), None).expect("cooling design run"));
    assert!(counter_value(&heating.1, EnergySimulationRunCounter::HeatingWh) > counter_value(&cooling.1, EnergySimulationRunCounter::HeatingWh));
}

#[test]
fn an_unreadable_linked_file_settles_with_its_own_reason() {
    let law = weather_law();
    let (settled, progress) = settle(document_run(law["linked"]["uri"].as_str(), Some(b"not a snapshot pack".to_vec())).expect("linked run"));
    assert_eq!(settled, Stepped::Fault);
    assert!(progress.steps.original_steps().iter().any(|step| step.reason == EnergySimulationRunReason::WeatherUnreadable.code()));
}

#[test]
fn a_refused_weather_read_names_its_cause() {
    let law = weather_law();
    for row in law["unopened"].as_array().unwrap() {
        let code = semio_framework::FaultCode::new(row["code"].as_str().unwrap().to_string());
        let fault = semio_framework::Fault::new(semio_framework::FaultOrigin::Os, code, row["message"].as_str().unwrap().to_string());
        let (settled, progress) = settle(document_run_replied(law["linked"]["uri"].as_str(), Some(Err(fault))).expect("linked run"));
        assert_eq!(settled, Stepped::Fault);
        assert!(progress.steps.original_steps().iter().any(|step| EnergySimulationRunReason::from_code(step.reason).is_some_and(|reason| reason.id() == row["reason"].as_str().unwrap())));
    }
}

#[test]
fn only_a_final_result_can_be_outdated() {
    let settings = EnergyRunSettings { zone_timestep_minutes: 60, system_timestep_minutes: 60, warmup_days: 1 };
    let record = EnergyRunRecord { weather: None, settings: Some(settings), ..Default::default() };
    let changed = EnergyRunSettings { warmup_days: 2, ..settings };
    assert!(!results_staleness(ToolRunState::Finalized, [1; 32], Some([1; 32]), &record, settings).outdated());
    assert_eq!(results_staleness(ToolRunState::Finalized, [1; 32], Some([2; 32]), &record, settings), EnergyResultsStaleness { document: true, settings: false });
    assert_eq!(results_staleness(ToolRunState::Complete, [1; 32], Some([1; 32]), &record, changed), EnergyResultsStaleness { document: false, settings: true });
    assert!(!results_staleness(ToolRunState::Running, [1; 32], Some([2; 32]), &record, changed).outdated());
    assert!(!results_staleness(ToolRunState::Aborted, [1; 32], Some([2; 32]), &record, changed).outdated());
}
//#endregion 🌦️WeatherSources
