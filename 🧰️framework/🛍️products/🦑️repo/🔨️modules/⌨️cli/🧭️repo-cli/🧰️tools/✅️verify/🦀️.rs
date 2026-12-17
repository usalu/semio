//! ✅ Runs authored tool version verification under physical command scopes.

use super::{array, tool_resolver, trusted_registry, Host};
use crate::repo_cli::{capacity_observation, run_record::Run, script_runtime::{self, namespace}, version};
use semio_framework_repo_library_build_unit_exec::tool_admission::declared_request;
use semio_framework_repo_tool_report::{self as report, complete as completeness, complete::{Answer, Answers}, native_probe, Observation, Placement, Report, Verification, VersionProbe};
use serde_json::Value;
use std::io::{self, Write};
use std::path::Path;
use std::process::Command;

#[path = "🎭️chromium/🦀️.rs"]
mod chromium;

use semio_framework_print_tectonic_custody as print_custody;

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

struct RuntimeContext<'a> {
    launcher: &'a Value,
    args: &'a [String],
    env: version::Environment<'a>,
    frontend: &'a Path,
}

struct Workspace<'a> {
    root: &'a Path,
    tools: &'a Path,
    host: &'a str,
    resolver: inventory_registry::resolve::Resolver<'a>,
    language: &'a str,
    cancelled: &'a (dyn Fn() -> bool + Sync),
    runtimes: native_probe::RuntimeLocations,
    runtime: RuntimeContext<'a>,
}

use semio_framework_tool_registry as inventory_registry;

impl Workspace<'_> {
    fn verify_print(&self, plan: Plan<'_>, pin: &str) -> Result<Report, i32> {
        let result = |verified| plan.probe.observe(Observation::Print { pin, verified, message: print_custody::failure(self.language) });
        let Some(mut command) = script_runtime::prepare_print_custody(self.root, self.runtime.frontend, self.runtime.launcher, self.runtime.env)
        else { return Ok(result(false)); };
        command.env("SEMIO_LANGUAGE",self.language);
        plan.admission.run_scoped_with_cancellation(command, self.cancelled, |command, scope| {
            let cancelled = || scope.stop().is_some();
            semio_framework_repo_profile::mark("tools.verify.native-print.probe", Some(plan.id));
            let verified = print_custody::verify(command, pin, &cancelled,
                |child| scope.prepare(child).map(|_| ()).map_err(|error| io::Error::other(format!("{error:?}"))));
            if let Err(error) = &verified { eprintln!("{error}"); }
            (result(verified.unwrap_or(false)), if cancelled() { 130 } else { 0 })
        })
    }

    fn verify_node_addon(&self, probe: &VersionProbe) -> report::Report {
        let file = self.root.join(probe.row()["pin"]["file"].as_str().expect("authored Node addon schema"));
        let unavailable = || probe.pin_unavailable(Some(self.language), &file.to_string_lossy());
        let Some(source) = namespace::bounded_file(&file, native_probe::pin_source_limit(probe)) else { return unavailable(); };
        let Some(pin) = native_probe::decode_pin(probe, &source) else { return unavailable(); };
        let language = self.language;
        let pin = pin.version.as_str();
        semio_framework_repo_profile::mark("tools.verify.native-addon.probe", probe.row()["id"].as_str());
        let value = serde_json::from_slice(&source).ok().and_then(|schema| {
            let ((platform, arch), home) = self.host.split_once('-').zip(std::env::home_dir())?;
            native_probe::observe_node_addon(self.root, platform, arch, &home, &schema, |name| std::env::var_os(name))
        });
        let Some((_, path, present)) = value else { return probe.observe(Observation::AddonUnavailable { pin, language }); };
        let absent = (!present).then(|| path.to_string_lossy());
        probe.observe(Observation::Addon { pin, absent: absent.as_deref(), language })
    }

    fn verify_content(&self, plan: Plan<'_>, pin: &native_probe::Pin) -> Result<report::Report, i32> {
        let result = |verified| plan.probe.observe(Observation::Digest { pin: &pin.version, verified });
        if !native_probe::Installation::digest_required(&plan.probe, self.host) { return Ok(result(true)); }
        let Some(location) = native_probe::Installation::packaged(&plan.probe, pin, self.host,
            |distribution| self.resolver.provisioned_directory(plan.entry, &pin.version, distribution))
        else { return Ok(result(false)); };
        let mut command = Command::new(location.program());
        command.current_dir(self.root);
        plan.admission.run_scoped_with_cancellation(command, self.cancelled, |_, scope| {
            let cancelled = || scope.stop().is_some();
            semio_framework_repo_profile::mark("tools.verify.native-digest.probe", Some(plan.id));
            let verified = location.matches_digest(&plan.probe, pin, self.host, &cancelled);
            (result(verified), if cancelled() { 130 } else { 0 })
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn complete(&self, probe: &VersionProbe, spec: &Value, manifest: &[u8], pin: &str, path: &str, build: &dyn Fn(&[String]) -> Command, prepare: &dyn Fn(&mut Command) -> bool, cancelled: &(dyn Fn() -> bool + Sync), observed: Report) -> Report {
        let queries = completeness::queries(spec, pin);
        let ask = |arguments: &Vec<String>| {
            let mut command = build(arguments);
            if cancelled() || !prepare(&mut command) { return Answer::default(); }
            native_probe::ask(command, cancelled)
        };
        let answers = Answers { programs: queries.programs.iter().map(ask).collect(), components: ask(&queries.components), targets: ask(&queries.targets) };
        let missing = completeness::missing(spec, &String::from_utf8_lossy(manifest), &answers);
        if missing.is_empty() { return observed; }
        probe.observe(Observation::Incomplete { pin, path, missing: &missing.join(", "), language: Some(self.language) })
    }

    fn verify(&self, plan: Plan<'_>, record: Option<&Run>) -> Result<Report, i32> {
        if (self.cancelled)() { return Err(130); }
        if plan.probe.placement() == Placement::NodeAddon { return Ok(self.verify_node_addon(&plan.probe)); }
        if plan.probe.placement() == Placement::Chromium { return self.verify_chromium(plan, record); }
        let row = plan.probe.row();
        let file = row["pin"]["file"].as_str().map(|name| self.root.join(name));
        let source = file.as_deref().and_then(|file| namespace::bounded_file(file, native_probe::pin_source_limit(&plan.probe)));
        let Some(pin) = native_probe::decode_pin(&plan.probe, source.as_deref().unwrap_or_default()) else {
            return Ok(plan.probe.pin_unavailable(Some(self.language), &file.as_deref().unwrap_or(Path::new("-")).to_string_lossy()));
        };
        if plan.probe.placement() == Placement::PrintToolchain { return self.verify_print(plan, &pin.version); }
        if plan.probe.placement() == Placement::ContentDigest {
            return self.verify_content(plan, &pin);
        }
        let version = &pin.version;
        let missing = || plan.probe.observe(Observation::Missing { pin: version });
        let location = if plan.probe.placement() == Placement::PackagedRelease {
            native_probe::Installation::packaged(&plan.probe, &pin, self.host,
                |distribution| self.resolver.provisioned_directory(plan.entry, version, distribution))
        } else {
            native_probe::Installation::locate(&plan.probe, &pin, self.tools, self.host, &self.runtimes, self.cancelled)
        };
        let Some(location) = location else { return Ok(missing()); };
        if location.archive_binding().is_some_and(|(directory, binding)| {
            self.resolver.provisioned_directory(plan.entry, version, &binding).as_deref() != Some(directory)
        }) || !location.program().exists() { return Ok(missing()); }
        let toolchains = match plan.probe.placement() {
            Placement::Archive | Placement::Interpreter => None,
            _ => report::native_version()["toolchainsFile"].as_str().and_then(|path| read_document(&self.root.join(path))),
        };
        let build = |arguments: &[String]| {
            let mut command = Command::new(location.program());
            command.current_dir(self.root).env("SEMIO_LANGUAGE", self.language).args(arguments);
            plan.probe.configure_child(&mut command);
            native_probe::configure_path(&mut command, toolchains.as_ref().unwrap_or(&pin.document), self.tools, self.host, &self.runtimes);
            if let Some(record) = record { record.command_environment(&mut command); }
            command
        };
        let command = build(&plan.arguments);
        plan.admission.run_scoped_with_cancellation(command, self.cancelled, |mut command, scope| {
            let cancelled = || scope.stop().is_some();
            let observed = if !location.installed(self.tools, read_document, &cancelled) {
                Ok(missing())
            } else {
                scope.prepare(&mut command).map(|_| {
                    semio_framework_repo_profile::mark("tools.verify.native-version.probe", Some(plan.id));
                    let observed = native_probe::observe(&plan.probe, command, &plan.arguments, version, location.program(), &cancelled);
                    match plan.probe.completeness().filter(|_| observed.passed()) {
                        Some(spec) => {
                            semio_framework_repo_profile::mark("tools.verify.native-complete.probe", Some(plan.id));
                            self.complete(&plan.probe, spec, source.as_deref().unwrap_or_default(), version, &location.program().to_string_lossy(), &build, &|command| scope.prepare(command).is_ok(), &cancelled, observed)
                        }
                        None => observed,
                    }
                }).map_err(|error| { eprintln!("{error:?}"); 2 })
            };
            if cancelled() { return (Err(130), 130); }
            let code = observed.as_ref().err().copied().unwrap_or(0);
            (observed, code)
        }).and_then(|result| result)
    }
}

pub(super) fn publish(mut record: Option<Run>, result: Result<Verification, i32>) -> i32 {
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


fn runtime_locations(root: &Path, launcher: &Value, registry: &Value, frontend: &Path, env: version::Environment<'_>, plans: &[Plan<'_>], cancelled: &dyn Fn() -> bool) -> Option<native_probe::RuntimeLocations> {
    let mut locations = native_probe::RuntimeLocations::default();
    let bun = plans.iter().any(|plan| plan.probe.placement() == Placement::Bun);
    let dotnet = plans.iter().any(|plan| plan.probe.placement() == Placement::Dotnet);
    if plans.iter().any(|plan| plan.probe.placement() == Placement::CargoInstalled) {
        let partition = registry["partitions"][native_probe::RuntimeLocations::cargo_partition()].as_str()?;
        locations.establish_cargo(super::partition(root, partition, env))?;
    }
    let path_names = plans.iter().filter_map(|plan| plan.probe.path_name()).collect::<Vec<_>>();
    if !bun && path_names.is_empty() { return Some(locations); }
    let entry = &launcher["implementation"]["entries"]["build"];
    let name = entry["runtime"].as_str().filter(|name| !name.is_empty()).or_else(|| launcher["selected"].as_str())?;
    if name != "bun" { return None; }
    let runtime = &launcher["runtimes"][name];
    let stores = version::runtime_stores(root, &launcher["cache"], name, runtime, env).ok()?;
    if dotnet {
        let assets = read_document(&root.join(native_probe::RuntimeLocations::dotnet_asset_file()))?;
        let sdk_root = std::env::var_os("DOTNET_ROOT");
        locations.establish_dotnet(&assets, sdk_root.as_deref().map(Path::new))?;
    }
    if bun {
        let release = read_document(&root.join(native_probe::RuntimeLocations::bun_release_file()))?;
        locations.establish_bun(&release, runtime, stores.distribution, stores.tools.join(stores.executable))?;
    }
    if !path_names.is_empty() {
        if !cfg!(windows) && std::env::vars_os().any(|(key, _)| key.to_str().is_some_and(|key| key != "PATH" && key.eq_ignore_ascii_case("PATH"))) { return None; }
        let warm = stores.locate(true, Some(cancelled)).ok()?;
        if warm.is_none() && [&stores.tools, &stores.user].iter().any(|directory|
            path_names.iter().any(|name| directory.join(name).exists())) { return None; }
        let ambient = std::env::var_os("PATH").unwrap_or_default();
        locations.establish_search(std::env::home_dir()?, frontend.parent()?, warm.as_deref().and_then(Path::parent), &ambient)?;
    }
    Some(locations)
}

/// 🧪 Answers default and explicit tool version selections before script runtime lookup.
pub(crate) fn serve(root: &Path, args: &[String], launcher: &Value, env: version::Environment<'_>, frontend: &Path) -> Option<i32> {
    semio_framework_repo_profile::mark("tools.verify.plan", Some("request"));
    let protocol = version::language_protocol(root, launcher).ok()?;
    let ids = native_probe::select_ids(args, protocol["flag"].as_str()?)?;
    if env("SEMIO_KILL_LEDGER").is_some_and(|value| !value.is_empty())
        || !super::valid_build_options(env("SEMIO_BUILD_TOOL"), env("SEMIO_BUILD_WORKERS")) { return None; }
    let catalogue = read_document(&root.join(SETUP))?;
    let host = Host::current(None, env);
    let probes = native_probe::select_probes(&catalogue, ids, &host.platform)?;
    semio_framework_repo_profile::mark("tools.verify.plan", Some("registry"));
    let registry = trusted_registry(root)?;
    if let Some(code) = crate::repo_cli::help::refuse_build_syntax(args, launcher, env) { return Some(code); }
    let language = match version::language(&protocol, report::languages(), args, env, version::system_languages) {
        Ok(language) => language,
        Err(error) => { eprintln!("{error}"); return Some(2); }
    };
    semio_framework_repo_profile::mark("tools.verify.plan", Some("admission"));
    let plans = probes.into_iter().map(|(id, probe)| {
        let row = probe.row();
        let entry = array(&registry["tools"]).iter().find(|row| row["id"] == probe.registry_owner())?;
        let arguments = array(&row["probe"]["arguments"]).iter().map(|arg| arg.as_str().map(str::to_owned)).collect::<Option<Vec<_>>>()?;
        if probe.placement() == Placement::Rustup && !probe.read_only_verification(entry, &arguments) { return None; }
        let (operation, kind) = probe.verification_admission(entry).or_else(||
            declared_request(registry, entry, row["locate"][0]["executable"].as_str()?, &arguments, false))?;
        let admission = capacity_observation::tool_admission(root, operation, kind, language, None, false)?;
        Some(Plan { probe, entry, id, arguments, admission })
    }).collect::<Option<Vec<_>>>()?;
    let host_name = format!("{}-{}", host.platform, host.architecture);
    let tools = super::partition(root, registry["partitions"]["tools"].as_str()?, env);
    semio_framework_repo_profile::mark("tools.verify.plan", Some("namespace"));
    if native_probe::requires_workspace_namespace(plans.iter().map(|plan| &plan.probe)) {
        if let Err(code) = script_runtime::prepare_workspace(root, launcher, args, env, false)? { return Some(code); }
    }
    let cancelled = script_runtime::observe_cancellation()?;
    semio_framework_repo_profile::mark("tools.verify.plan", Some("locations"));
    let runtimes = runtime_locations(root, launcher, registry, frontend, env, &plans, &cancelled);
    if cancelled() { return Some(130); }
    let resolver = tool_resolver(root, registry, host);
    let runtime = RuntimeContext { launcher, args, frontend, env };
    let workspace = Workspace { root, tools: &tools, host: &host_name, resolver, language, cancelled: &cancelled, runtimes: runtimes?, runtime };
    let record = Run::start_build(root, args, env);
    semio_framework_repo_profile::mark("tools.verify.native-version.served", None);
    let result = plans.into_iter().map(|plan| workspace.verify(plan, record.as_ref())).collect::<Result<Vec<_>, _>>();
    let result = if cancelled() { Err(130) } else { result.map(|reports| report::render_native(Some(language), reports)) };
    Some(publish(record, result))
}
