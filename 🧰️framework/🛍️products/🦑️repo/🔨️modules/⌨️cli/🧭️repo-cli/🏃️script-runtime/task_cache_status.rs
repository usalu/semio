//! 📊️ Serves public Semio task cache status under the normal run and language ports.

use super::message_language;
use crate::repo_cli::{run_record::Run, version};
use semio_framework_process_stdio::WorkerOutput;
use semio_framework_repo_task_cache_status as task_status;
use semio_framework_repo_profile as profile;
use serde_json::Value;
use std::path::Path;

pub(super) fn selects(args: &[String], registry: &Value, env: version::Environment<'_>) -> bool {
    task_status::selects(args, env("SEMIO_BUILD_TOOL").as_deref())
        && task_status::registered_entry(&registry["implementation"]["entries"]["build"])
        && std::env::var_os("SEMIO_SCRIPT_PROCESS_INVOCATION").is_none()
}

pub(super) fn serve(root: &Path, args: &[String], registry: &Value, env: version::Environment<'_>, record: &mut Option<Run>,
    cancelled: &(impl Fn() -> bool + Sync)) -> Option<i32> {
    record.as_ref()?;
    let budget = machine_state::path(root, [".cache/b"], env);
    let observed = profile::phase("cache.tasks.native-ingress", None, || {
        message_language(root, registry, args, env).ok()?;
        task_status::read(args, root, &budget, &|name| std::env::var_os(name), cancelled,
            &|phase| profile::mark("cache.tasks.native-resource", Some(phase)),
            &|entries| profile::mark("cache.tasks.native-entries", Some(&entries.to_string())))
    });
    let code = if cancelled() { 130 } else {
        let bytes = observed?;
        match WorkerOutput::stdout(cancelled).and_then(|output| output.send(bytes.clone())) {
            Ok(()) => {
                profile::mark("cache.tasks.native-served", None);
                record.as_mut()?.copy(&bytes);
                0
            }
            Err(_) if cancelled() => 130,
            Err(_) => 1,
        }
    };
    record.take()?.finish(code);
    Some(code)
}
