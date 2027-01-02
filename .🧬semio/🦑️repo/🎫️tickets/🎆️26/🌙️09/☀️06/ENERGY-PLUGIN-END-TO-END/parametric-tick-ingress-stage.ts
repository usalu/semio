import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {build as tick} from "./parametric-tick-stage";
const pin=JSON.parse(readFileSync(new URL("./parametric-tick-ingress-pin.json",import.meta.url),"utf8"));
export function build(){
 const map=tick(),before=readFileSync(pin.path,"utf8");
 if(createHash("sha256").update(before).digest("hex")!==pin.sha256)throw Error("mounted law preimage changed");
 const law=`
#[semio_framework_async_macros::async_test]
async fn public_parametric_tick_spoof_is_refused_by_mounted_action_ingress() {
    use semio_plugin::DslValue;
    let mut app = dispatchable_app().await;
    let before = model_value(&app.snapshot().unwrap());
    let history = history_rows_and_mutations(&mut app).await;
    let mut meta = semio_plugin::artifact_app_laws::meta("local");
    meta.view_state = Some(std::sync::Arc::new(semio_plugin::ViewModel {
        window_id: Some("results-1".into()),
        window_instances: vec![semio_framework::ViewWindowInstance { id: "results-1".into(), window_kind_id: "energy.results".into() }],
        ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    }));
    for args in [
        None,
        Some(DslValue::Object(vec![("resume".into(), DslValue::Bool(false)), ("windowId".into(), DslValue::String("results-1".into()))])),
        Some(DslValue::Object(vec![("origin".into(), DslValue::String("host".into())), ("causedBy".into(), DslValue::String("1".into()))])),
    ] {
        let result = semio_plugin::artifact_app_laws::dispatch_fixture_action(
            &mut app.0, semio_s_artifact_energy_model_editor_commands::TICK_PARAMETRIC_RUN_ACTION_ID,
            args, &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(),
            semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close,
        ).await;
        let failure = result.expect_err("the public action cannot mint a runtime tick");
        assert_eq!(failure.primary_fault().map(|fault| fault.code.0.as_str()), Some("energy.parametric.tick-internal"));
        assert_eq!(model_value(&app.snapshot().unwrap()), before);
        assert_eq!(history_rows_and_mutations(&mut app).await, history);
    }
    let command = semio_plugin::artifact_app_laws::dispatch_fixture_app_command(
        &mut app.0, semio_s_artifact_energy_model_editor_commands::TICK_PARAMETRIC_RUN_ACTION_ID,
        Some(DslValue::Object(vec![("command".into(), DslValue::String("tick-parametric-run".into()))])),
        &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(),
        semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close,
    ).await;
    assert!(command.is_err(), "addressed public command cannot mint a runtime tick");
    assert_eq!(model_value(&app.snapshot().unwrap()), before);
    rename(&mut app, "mounted public route stays live").await;
    assert_eq!(app.snapshot().unwrap().model.read().name, "mounted public route stays live");
    close(app);
}
`;
 map.set(pin.path,{before,after:before+law});return map;
}
if(import.meta.main)console.log(JSON.stringify({files:build().size}));
