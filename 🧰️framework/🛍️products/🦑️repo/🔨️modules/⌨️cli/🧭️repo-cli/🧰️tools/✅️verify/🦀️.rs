//! ✅ Runs authored archive verification under physical command scopes.

use super::{array, tool_resolver, trusted_registry, Host};
use crate::repo_cli::{capacity_observation, run_record::Run, script_runtime::{self, namespace}, version};
use semio_framework_repo_library_build_unit_exec::tool_admission::declared_request;
use semio_framework_repo_tool_report::{self as report, native_archive as archive, Observation, Report, Verification, VersionProbe};
use serde_json::Value;
use std::io::{self, Write};
use std::path::Path;
use std::process::Command;

const SETUP: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧰️tool-setup/🔣️.json";

fn read_document(path: &Path) -> Option<Value> {
    serde_json::from_slice(&namespace::bounded_file(path, 1 << 20)?).ok()
}

struct Plan<'a> {
    probe: VersionProbe,
    entry: &'a Value,
    id: &'a str,
    arguments: Vec<String>,
    admission: capacity_observation::ToolAdmission,
}

struct Workspace<'a> {
    root: &'a Path,
    tools: &'a Path,
    host: &'a str,
    resolver: inventory_registry::resolve::Resolver<'a>,
    language: &'a str,
    cancelled: &'a (dyn Fn() -> bool + Sync),
}

use semio_framework_tool_registry as inventory_registry;

impl Workspace<'_> {
    fn verify(&self, plan: Plan<'_>, record: Option<&Run>) -> Result<Report, i32> {
        if (self.cancelled)() { return Err(130); }
        let row = plan.probe.row();
        let file = self.root.join(row["pin"]["file"].as_str().expect("attested pin file"));
        let document = read_document(&file);
        let pointer = row["pin"]["pointer"].as_str().expect("attested pin pointer");
        let Some((document, pin)) = document.as_ref().and_then(|document| Some((document, document.pointer(pointer)?.as_str()?))) else {
            return Ok(plan.probe.pin_unavailable(Some(self.language), &file.to_string_lossy()));
        };
        let missing = || plan.probe.observe(Observation::Missing { pin });
        let Some(location) = archive::Installation::from_pin(&plan.probe, document, self.tools, self.host) else { return Ok(missing()); };
        if !self.resolver.provisioned_directory(plan.entry, pin, &location.resolver_pin()).is_some_and(|path| path == location.directory())
            || !location.program().exists() { return Ok(missing()); }
        let mut command = Command::new(location.program());
        command.current_dir(self.root).env("SEMIO_LANGUAGE", self.language).args(&plan.arguments);
        archive::configure_path(&mut command, document, self.tools, self.host);
        if let Some(record) = record { record.command_environment(&mut command); }
        plan.admission.run_scoped_with_cancellation(command, self.cancelled, |mut child, scope| {
            let cancelled = || scope.stop().is_some();
            let observed = if !location.valid_receipt(self.tools, read_document, &cancelled) {
                Ok(missing())
            } else {
                scope.prepare(&mut child).map(|_| {
                    semio_framework_repo_profile::mark("tools.verify.native-version.probe", Some(plan.id));
                    archive::observe(&plan.probe, child, &plan.arguments, pin, location.program(), &cancelled)
                }).map_err(|error| { eprintln!("{error:?}"); 2 })
            };
            if cancelled() { return (Err(130), 130); }
            let code = observed.as_ref().err().copied().unwrap_or(0);
            (observed, code)
        }).and_then(|result| result)
    }
}

fn publish(mut record: Option<Run>, result: Result<Verification, i32>) -> i32 {
    let code = result.map_or_else(|code| code, |verification| {
        let output = format!("{}\n", verification.lines.join("\n"));
        let reported = match io::stdout().lock().write_all(output.as_bytes()) {
            Ok(()) => verification.exit,
            Err(error) if error.kind() == io::ErrorKind::BrokenPipe => verification.exit,
            Err(error) => { eprintln!("{error}"); 1 }
        };
        if let Some(record) = &mut record { record.copy(output.as_bytes()); }
        reported
    });
    if let Some(record) = record { record.finish(code); }
    code
}


/// 🧪 Answers explicit archive version selections before script runtime lookup.
pub(crate) fn serve(root: &Path, args: &[String], launcher: &Value, env: version::Environment<'_>) -> Option<i32> {
    let protocol = version::language_protocol(root, launcher).ok()?;
    let ids = archive::select_ids(args, protocol["flag"].as_str()?)?;
    if env("SEMIO_KILL_LEDGER").is_some_and(|value| !value.is_empty())
        || !super::valid_build_options(env("SEMIO_BUILD_TOOL"), env("SEMIO_BUILD_WORKERS")) { return None; }
    let catalogue = read_document(&root.join(SETUP))?;
    let probes = ids.into_iter().map(|id| Some((id, VersionProbe::select(&catalogue, id)?))).collect::<Option<Vec<_>>>()?;
    let registry = trusted_registry(root)?;
    if let Some(code) = crate::repo_cli::help::refuse_build_syntax(args, launcher, env) { return Some(code); }
    let language = match version::language(&protocol, report::languages(), args, env, version::system_languages) {
        Ok(language) => language,
        Err(error) => { eprintln!("{error}"); return Some(2); }
    };
    let plans = probes.into_iter().map(|(id, probe)| {
        let row = probe.row();
        let entry = array(&registry["tools"]).iter().find(|row| row["id"] == id)?;
        let executable = row["locate"][0]["executable"].as_str()?;
        let arguments = array(&row["probe"]["arguments"]).iter().map(|arg| arg.as_str().map(str::to_owned)).collect::<Option<Vec<_>>>()?;
        let (operation, kind) = declared_request(registry, entry, executable, &arguments, false)?;
        let admission = capacity_observation::tool_admission(root, operation, kind, language, None)?;
        Some(Plan { probe, entry, id, arguments, admission })
    }).collect::<Option<Vec<_>>>()?;
    let host = Host::current(None, env);
    let host_name = format!("{}-{}", host.platform, host.architecture);
    let tools = super::partition(root, registry["partitions"]["tools"].as_str()?, env);
    if let Err(code) = script_runtime::prepare_workspace(root, launcher, args, env, false)? { return Some(code); }
    let cancelled = script_runtime::observe_cancellation()?;
    let resolver = tool_resolver(root, registry, host);
    let workspace = Workspace { root, tools: &tools, host: &host_name, resolver, language, cancelled: &cancelled };
    let record = Run::start_build(root, args, env);
    semio_framework_repo_profile::mark("tools.verify.native-version.served", None);
    let result = plans.into_iter().map(|plan| workspace.verify(plan, record.as_ref())).collect::<Result<Vec<_>, _>>();
    let result = if cancelled() { Err(130) } else { result.map(|reports| report::render_native(Some(language), reports)) };
    Some(publish(record, result))
}
