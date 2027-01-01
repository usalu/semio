/// 🧵️ Real action route dispatch, scrub gesture, simulation tool run and keybinding laws.

//#region 🧵️DispatchLaw
/// 🧬️ `artifact_app_laws::new_app_with_registry` needs the `App { definition, examples }` shape, which is
/// also the exact shape the plugin root registers — so a drift between the two would be caught
/// here rather than at boot.
pub(crate) fn energy_model_manifest_for_tests() -> semio_plugin::App {
    semio_plugin::App { definition: create_energy_model_editor(), examples: examples().into_iter().map(Into::into).collect() }
}



/// 🧵️ A registry-backed app bound to the live runtime instance `meta("local")` addresses. The
/// registry-LESS `artifact_app_laws::new_app` cannot be used here: it builds an app with no
/// `AppActionRegistry`, so `migrated_tool_ids()` is empty and `validate_tool_job_rows` fails
/// closed with `interactive-job.catalog-authority` the moment any proof is declared.
async fn dispatchable_app() -> EnergyEditorApp {
    use semio_plugin::PluginApp as _;
    let scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    let mut app = semio_plugin::artifact_app_laws::new_app_with_registry_and_members::<EditorApp<EnergyModelEditor>, semio_s_artifact_stdio_semio::SemioMembers>(energy_model_manifest_for_tests, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
    app.bind_instance_id(semio_plugin::artifact_app_laws::meta("local").instance_id).await;
    EnergyEditorApp(app, scope)
}


//#region 🎚️ScrubLaws
/// 🎚️ One dispatch of the site latitude slider as the hosts send it: `{field, value, gesture, commit}`, settled.
async fn slide_site(app: &mut EnergyEditorApp, extra: Vec<(&str, semio_plugin::DslValue)>) {
    slide_site_field(app, "latitudeDeg", extra).await;
}

/// 🎚️ One dispatch of the site control for `field` as the hosts send it, settled unless it is a host cancel.
async fn slide_site_field(app: &mut EnergyEditorApp, field: &str, extra: Vec<(&str, semio_plugin::DslValue)>) {
    use semio_plugin::{DslValue, PluginApp as _};
    let aborting = extra.iter().any(|(key, _)| *key == "abort");
    let mut args = vec![("field".to_string(), DslValue::String(field.into()))];
    args.extend(extra.into_iter().map(|(key, value)| (key.to_string(), value)));
    semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, SET_SITE_ACTION_ID, Some(DslValue::Object(args)), &semio_plugin::artifact_app_laws::meta("local"), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("the slider dispatch is admitted");
    if !aborting {
        semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, semio_plugin::artifact_app_laws::meta("local").instance_id, semio_plugin::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("the slider dispatch settles");
    }
}

fn press(value: f64, gesture: &str, commit: bool) -> Vec<(&'static str, semio_plugin::DslValue)> {
    use semio_plugin::DslValue;
    vec![("value", DslValue::float(value)), ("gesture", DslValue::String(gesture.into())), ("commit", DslValue::Bool(commit))]
}

/// 📜️ Every history row and every mutation row the projection lists, with no lane or edit filter — what L4 observes
/// (design §20.13): a config-lane edit may appear in neither.
async fn history_rows_and_mutations(app: &mut EnergyEditorApp) -> (usize, usize) {
    use semio_plugin::PluginApp as _;
    let upserts = app.history_snapshot().await.expect("history").upserts;
    (upserts.len(), upserts.iter().map(|entry| entry.mutations.len()).sum())
}

async fn transaction_rows(app: &mut EnergyEditorApp) -> Vec<semio_framework::kernel::HistoryEntry> {
    use semio_plugin::PluginApp as _;
    app.history_snapshot().await.expect("history").upserts.into_iter().filter(|entry| entry.edit_id.is_some()).collect()
}

fn latitude(app: &EnergyEditorApp) -> f64 {
    app.snapshot().expect("projection").model.read().site.latitude_deg
}


async fn history_edit(app: &mut EnergyEditorApp, verb: &str, args: Vec<(&str, semio_plugin::DslValue)>) {
    use semio_plugin::PluginApp as _;
    let args = semio_plugin::DslValue::Object(args.into_iter().map(|(key, value)| (key.to_string(), value)).collect());
    let result = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, verb, Some(args.clone()), &semio_plugin::artifact_app_laws::meta("local"), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap_or_else(|fault| panic!("{verb}: {fault:?}"));
    assert!(result.output.get("rejected").is_none(), "{verb} was refused: {:?}", result.output);
}

async fn pump_time_travel(app: &mut EnergyEditorApp, done: impl Fn(Option<semio_framework::kernel::HistoryTimeTravelStage>) -> bool) {
    use semio_plugin::PluginApp as _;
    for _ in 0..10_000 {
        let stage = app.history_snapshot().await.expect("history").time_travel.map(|status| status.stage);
        if done(stage) {
            return;
        }
        app.0.advance_typed_operation_publication(&mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("a driver turn");
        while app.take_typed_operation_ui_progress().is_some() {}
    }
    panic!("the history edit never settled");
}

async fn rename(app: &mut EnergyEditorApp, name: &str) {
    use semio_plugin::{DslValue, PluginApp as _};
    let args = DslValue::Object(vec![("id".to_string(), DslValue::String("name".to_string())), ("value".to_string(), DslValue::String(name.to_string()))]);
    semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, SET_NODE_ACTION_ID, Some(args.clone()), &semio_plugin::artifact_app_laws::meta("local"), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("the rename is admitted");
    semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, semio_plugin::artifact_app_laws::meta("local").instance_id, semio_plugin::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("the rename settles");
}

/// 🎛️ One settled dispatch of `action` addressed at the 3d model window `window-1`, `extra` merged into `args`; a host
/// cancel is settled by the runtime itself.
async fn press_in_window(app: &mut EnergyEditorApp, action: &str, args: Vec<(&str, semio_plugin::DslValue)>) {
    use semio_plugin::PluginApp as _;
    let aborting = args.iter().any(|(key, _)| *key == "abort");
    let mut meta = semio_plugin::artifact_app_laws::meta("local");
    meta.view_state = Some(std::sync::Arc::new(semio_plugin::ViewModel {
        window_id: Some("window-1".into()),
        window_instances: vec![semio_framework::ViewWindowInstance { id: "window-1".into(), window_kind_id: model_window::WINDOW_KIND_ID.into() }],
        ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    }));
    let args = semio_plugin::DslValue::Object(args.into_iter().map(|(key, value)| (key.to_string(), value)).collect());
    semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, action, Some(args.clone()), &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap_or_else(|fault| panic!("{action}: {fault:?}"));
    if !aborting {
        semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, semio_plugin::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap_or_else(|fault| panic!("{action} settles: {fault:?}"));
    }
}

fn gesture_args(gesture: &str, commit: Option<bool>) -> Vec<(&'static str, semio_plugin::DslValue)> {
    use semio_plugin::DslValue;
    match commit {
        Some(commit) => vec![("gesture", DslValue::String(gesture.into())), ("commit", DslValue::Bool(commit))],
        None => vec![("gesture", DslValue::String(gesture.into())), ("abort", DslValue::String("blur".into()))],
    }
}

//#endregion 🎚️ScrubLaws

//#region ⏯️SimulationToolRun
const RUN_FIXTURE: &str = include_str!("../../../🧵️simulation-session/🧪️tests/🧫️fixtures/🔣️.json");

fn run_fixture() -> serde_json::Value {
    serde_json::from_str(RUN_FIXTURE).expect("run fixture parses")
}

/// 🧩️ The editor over its real `SemioMembers` roster — `genesis_child_pack` mints the two composed
/// children at construction, and a `NoMembers` app would refuse their `s.stdio.semio` dialects.
/// Field `1` is the fixture's ONE original caller scope: every call that needs a `cx` threads `app.1.cx()`, and the
/// scope pays the caller's terminal retirement after the app's paid close.
struct EnergyEditorApp(pub semio_plugin::VcsArtifactApp<EditorApp<EnergyModelEditor>, semio_s_artifact_stdio_semio::SemioMembers>, pub semio_plugin::artifact_app_laws::OriginalFixtureScope);

impl std::ops::Deref for EnergyEditorApp {
    type Target = semio_plugin::VcsArtifactApp<EditorApp<EnergyModelEditor>, semio_s_artifact_stdio_semio::SemioMembers>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for EnergyEditorApp {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

/// 🧫️ A registry-backed editor over the fixture scenario: the ANSI/ASHRAE 140 case with the fixture run
/// period, and the fixture settings published through `set-simulation-settings`.
async fn simulation_app() -> EnergyEditorApp {
    use semio_plugin::PluginApp as _;
    let fixture = run_fixture();
    let scenario = &fixture["scenario"];
    let mut model = semio_s_artifact_energy_model_examples::bestest_600::model();
    let period = &scenario["runPeriod"];
    model.run_period.start_month = period["startMonth"].as_u64().unwrap() as u8;
    model.run_period.start_day = period["startDay"].as_u64().unwrap() as u8;
    model.run_period.end_month = period["endMonth"].as_u64().unwrap() as u8;
    model.run_period.end_day = period["endDay"].as_u64().unwrap() as u8;
    let snapshot = snapshot_of(&model);
    let pack = <EnergyModelSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&snapshot);
    let envelope = store::os_store::document_materialize::create_document_envelope::<EnergyModelSnapshot, EnergyModelMutation>(ENERGY_MODEL_DOCUMENT_SCHEMA, "model", snapshot, None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).into_owners();
    let spr = store::os_store::text_format::print_document_spr(&envelope).await.expect("fixture spr");
    let mut app = dispatchable_app().await;
    semio_plugin::artifact_app_laws::load_document(&mut app.0, &store::os_store::serialization::ArtifactPackFiles { pack, spr, ops: String::new() }, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("fixture document loads");
    let settings = &scenario["settings"];
    let args = semio_plugin::DslValue::Object(["zoneTimestepMinutes", "systemTimestepMinutes", "warmupDays"].iter().map(|key| (key.to_string(), semio_plugin::DslValue::String(settings[key].to_string()))).collect());
    semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, simulation::SET_SETTINGS_ACTION_ID, Some(args.clone()), &semio_plugin::artifact_app_laws::meta("local"), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("settings dispatch");
    settle(&mut app).await;
    let expected = format!("Warmup days: {}", settings["warmupDays"]);
    pump(&mut app, "settings publish", |text| text.contains(&expected), simulation::BODY_KEY).await;
    app
}

async fn render_text(app: &mut EnergyEditorApp, body_key: &str) -> String {
    use semio_plugin::PluginApp as _;
    semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, body_key, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), app.1.cx()).await.unwrap_or_else(|fault| panic!("render {body_key}: {fault:?}"))
}

fn presence(app: &EnergyEditorApp) -> Option<protocol::PresenceToolRun> {
    use semio_plugin::PluginApp as _;
    app.tool_run_presence()
}

fn state_of(app: &EnergyEditorApp) -> Option<&'static str> {
    presence(app).map(|presence| presence.state.wire_name())
}

async fn pump(app: &mut EnergyEditorApp, what: &str, done: impl Fn(&str) -> bool, body_key: &str) {
    use semio_plugin::PluginApp as _;
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(600);
    while std::time::Instant::now() < deadline {
        if done(&render_text(app, body_key).await) {
            return;
        }
        for _ in 0..32 {
            app.0.advance_typed_operation_publication(&mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap_or_else(|fault| panic!("{what}: driver turn faulted: {fault:?}"));
        }
    }
    panic!("{what} never settled; run {:?}", presence(app));
}

async fn pump_state(app: &mut EnergyEditorApp, what: &str, state: &str) {
    use semio_plugin::PluginApp as _;
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(600);
    while std::time::Instant::now() < deadline {
        if state_of(app) == Some(state) {
            settle(app).await;
            return;
        }
        app.0.advance_typed_operation_publication(&mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap_or_else(|fault| panic!("{what}: driver turn faulted: {fault:?}"));
    }
    panic!("{what} never reached {state}; run {:?}", presence(app));
}

/// 🪪️ The `{runId, generation}` the framework panel's buttons carry for the current run.
async fn run_arguments(app: &mut EnergyEditorApp) -> Vec<(String, semio_plugin::DslValue)> {
    fn find(value: &serde_json::Value) -> Option<(String, u64)> {
        if let Some(object) = value.as_object() {
            if let (Some(run), Some(generation)) = (object.get("runId"), object.get("generation")) {
                let run = run.as_str().map(str::to_string).or_else(|| run.get("text").and_then(serde_json::Value::as_str).map(str::to_string)).or_else(|| run.as_u64().map(|value| value.to_string()))?;
                let generation = generation.as_u64().or_else(|| generation.as_f64().map(|value| value as u64)).or_else(|| generation.get("number").and_then(serde_json::Value::as_f64).map(|value| value as u64))?;
                return Some((run, generation));
            }
            return object.values().find_map(find);
        }
        value.as_array()?.iter().find_map(find)
    }
    let panel: serde_json::Value = serde_json::from_str(&render_text(app, semio_plugin::FRAMEWORK_TOOL_RUN_BODY_KEY).await).expect("panel projection parses");
    let (run, generation) = find(&panel).unwrap_or_else(|| panic!("the run panel carries run arguments: {panel}"));
    vec![("runId".into(), semio_plugin::DslValue::String(run)), ("generation".into(), semio_plugin::DslValue::String(generation.to_string()))]
}

async fn run_action(app: &mut EnergyEditorApp, action: &str, arguments: Vec<(String, semio_plugin::DslValue)>) -> semio_plugin::DslValue {
    use semio_plugin::PluginApp as _;
    semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, action, Some(semio_plugin::DslValue::Object(arguments)), &semio_plugin::artifact_app_laws::meta("local"), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap_or_else(|fault| panic!("{action}: {fault:?}")).output
}

async fn start(app: &mut EnergyEditorApp) {
    let output = run_action(app, semio_framework_tool_run::TOOL_RUN_START_ACTION_ID, vec![("toolId".into(), semio_plugin::DslValue::String(tools::simulation::TOOL_ID.into()))]).await;
    assert_eq!(output.get("toolRun").and_then(semio_plugin::DslValue::as_str), Some("spawnJob"), "the framework starts the simulation run");
}

/// 🧾️ Everything durable a run may never touch unless it finalizes a mutating result.
async fn durable(app: &mut EnergyEditorApp) -> (Vec<u8>, Vec<u8>, String) {
    use semio_plugin::PluginApp as _;
    let pack = app.document_pack().await.expect("document pack");
    (pack.pack, pack.spr, format!("{:?}", app.history_snapshot().await.expect("history")))
}

/// 🔁️ Settles the retained settings operation through the host's exact continuation and ACK protocol.
async fn settle(app: &mut EnergyEditorApp) {
    semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, semio_plugin::artifact_app_laws::meta("local").instance_id, semio_plugin::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("the retained settings operation settles");
}

fn close(mut app: EnergyEditorApp) {
    semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app.0, semio_plugin::artifact_app_laws::fixture_mounted_policy(), app.1.cx()).expect("original caller paid app close");
}



async fn pump_presence(app: &mut EnergyEditorApp, what: &str, done: impl Fn(&protocol::PresenceToolRun) -> bool) {
    use semio_plugin::PluginApp as _;
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(600);
    while std::time::Instant::now() < deadline {
        if presence(app).as_ref().is_some_and(&done) {
            return;
        }
        app.0.advance_typed_operation_publication(&mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap_or_else(|fault| panic!("{what}: driver turn faulted: {fault:?}"));
    }
    panic!("{what} never settled; run {:?}", presence(app));
}



//#endregion 🧵️DispatchLaw


