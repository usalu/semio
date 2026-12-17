//! 🧰️ Serves verified warm tool setup before starting the managed build runtime.

use super::{partition, trusted_registry, valid_build_options, verified_native_provider, verify};
use crate::repo_cli::{help, run_record::Run, script_runtime::{self, namespace}, version};
use semio_framework_repo_tool_report::{self as report, native_warm_setup};
use serde_json::Value;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// 🏁️ Answers a read-only setup only when dependency, tool and cleanup authority are already present.
pub(crate) fn serve(root: &Path, args: &[String], launcher: &Value, env: version::Environment<'_>) -> Option<i32> {
    let protocol = version::language_protocol(root, launcher).ok()?;
    if !native_warm_setup::selects(args, protocol["flag"].as_str()?, env)
        || !valid_build_options(env("SEMIO_BUILD_TOOL"), env("SEMIO_BUILD_WORKERS"))
        || env("SEMIO_KILL_LEDGER").is_some_and(|value| !value.is_empty())
    { return None; }
    if let Some(code) = help::refuse_build_syntax(args, launcher, env) { return Some(code); }
    let language = match version::language(&protocol, report::languages(), args, env, version::system_languages) {
        Ok(language) => language,
        Err(error) => { eprintln!("{error}"); return Some(2); }
    };
    let registry = trusted_registry(root)?;
    let tools = partition(root, registry["partitions"]["tools"].as_str()?, env);
    let cancelled = script_runtime::observe_cancellation()?;
    let result = (|| {
        if !matches!(namespace::observe(root, root, |relative| machine_state::path(root, [relative], env), &cancelled).ok()?, Some(namespace::Namespace::Managed))
            || !native_warm_setup::contracts_current(root, &cancelled)
        { return None; }
        let source = verified_native_provider(root, "go", &cancelled)?;
        let now = u64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_millis()).ok()?;
        native_warm_setup::read(&tools, &source.program, &source.version, now, language, &cancelled)
    })();
    if cancelled() { return Some(130); }
    let report = result?;
    let record = Run::start_build(root, args, env);
    semio_framework_repo_profile::mark("tools.setup.native-warm.served", Some("go"));
    Some(verify::publish(record, Ok(report)))
}
