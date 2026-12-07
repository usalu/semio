//! 🎭 Coordinates the pinned browser probe from the native Repo command.

use super::{namespace, native_probe, script_runtime, Observation, Plan, Report, Run, Workspace};
use semio_framework_repo_tool_report::chromium;

impl Workspace<'_> {
    pub(super) fn verify_chromium(&self, plan: Plan<'_>, record: Option<&Run>) -> Result<Report, i32> {
        let rule = &plan.probe.row()["pin"];
        let Some(package) = chromium::package(self.root, &plan.probe) else {
            let message = rule["package"].as_str().expect("authored browser package");
            return Ok(plan.probe.observe(Observation::ProbeFailed { pin: "-", message }));
        };
        #[cfg(windows)]
        let package = namespace::windows_spelling(&package).ok_or(2)?;
        let pin_file = package.join(rule["file"].as_str().expect("authored browser pin file"));
        let source = namespace::bounded_file(&pin_file, native_probe::pin_source_limit(&plan.probe));
        let Some(pin) = native_probe::decode_pin(&plan.probe, source.as_deref().unwrap_or_default()) else {
            return Ok(plan.probe.pin_unavailable(Some(self.language), &pin_file.to_string_lossy()));
        };
        let missing = || plan.probe.observe(Observation::Missing { pin: &pin.version });
        if (self.cancelled)() { return Err(130); }
        let context = &self.runtime;
        let launcher = context.launcher;
        let entry = &launcher["implementation"]["entries"]["build"];
        let cache = &launcher["cache"];
        let runtime_name = cache["runtimeEnvironment"].as_str().and_then(context.env).filter(|name| !name.is_empty())
            .or_else(|| entry["runtime"].as_str().filter(|name| !name.is_empty()).or_else(|| launcher["selected"].as_str()).map(str::to_owned))
            .ok_or(2)?;
        let runtime = &launcher["runtimes"][&runtime_name];
        let mut completed = None;
        let executable = script_runtime::runtime_executable(self.root, launcher, &runtime_name, context.args, context.env, &mut completed)
            .ok_or_else(|| completed.unwrap_or(2))?;
        let browsers = chromium::cache(self.root, plan.entry, std::env::var_os(chromium::browser_environment()).as_deref()).ok_or(2)?;
        let mut command = chromium::command(&executable, &package, &browsers, &pin.version).ok_or(2)?;
        command.current_dir(self.root).env("SEMIO_LANGUAGE", self.language);
        script_runtime::configure_launch_environment(&mut command, runtime, executable.parent().ok_or(2)?,
            context.frontend.parent().ok_or(2)?, std::env::var_os("PATH").as_deref()).ok_or(2)?;
        if let Some(record) = record { record.command_environment(&mut command); }
        plan.admission.run_scoped_with_cancellation(command, self.cancelled, |mut child, scope| {
            if let Err(error) = scope.prepare(&mut child) {
                eprintln!("{error:?}");
                return (missing(), 2);
            }
            let cancelled = || scope.stop().is_some();
            semio_framework_repo_profile::mark("tools.verify.native-chromium.probe", Some(plan.id));
            let location = chromium::observed_location(child, &cancelled);
            let observation = location.as_deref().map_or_else(missing, |location| {
                plan.probe.observe(Observation::Browser { pin: &pin.version, location })
            });
            (observation, if cancelled() { 130 } else { 0 })
        })
    }
}
