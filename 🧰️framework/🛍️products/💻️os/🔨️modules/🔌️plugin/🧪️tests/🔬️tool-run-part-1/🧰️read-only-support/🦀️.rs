/// 🧰️ Projects the fixture using its original Source and paid retirement.
async fn render_text(app: &mut ToyApp, body_key: &str, caller:&mut ToyFixtureCaller<'_,'_,'_>) -> String {
    let view=ViewModel::new(semio_ui_locale::Locale::En,semio_ui_locale::Terminology::Native);
    semio_plugin_testing_instance_laws::render_registered_fixture_app(app,body_key,&view,caller.context).await.unwrap_or_else(|fault|panic!("render {body_key}: {fault:?}"))
}

/// 🆔️ A fixture panel id template scoped to run `run` (`{run}` substituted).
fn panel_id(template: &Value, run: u64) -> String {
    text(template).replace("{run}", &run.to_string())
}

#[doc(hidden)]
pub fn find_node<'a>(node: &'a Value, key: &str) -> Option<&'a Value> {
    if node["key"].as_str() == Some(key) {
        return Some(node);
    }
    node["children"].as_array()?.iter().find_map(|child| find_node(child, key))
}

async fn abort_and_close(app: &mut ToyApp, caller:&mut ToyFixtureCaller<'_,'_,'_>) {
    run_action(app, "toolRunAbort", caller).await;
    pump_until(app, "abort settles", |app| app.tool_runs.state() == Some(ToolRunState::Aborted) && !app.tool_runs.has_pending_work(), caller).await;
    close(app, caller);
}
