//! 🎭 Coordinates the pinned browser probe from the native Repo command.

use super::{namespace, native_probe, script_runtime, Observation, Plan, Run, Work, Workspace};
use semio_framework_repo_tool_report::{bounded, chromium};

impl<'a> Workspace<'a> {
    pub(super) fn verify_chromium(&self, plan: Plan<'_>, record: Option<&Run>) -> Work<'a> {
        let probe = plan.probe;
        let rule = &probe.row()["pin"];
        let Some(package) = chromium::package(self.root, &probe) else {
            let message = rule["package"].as_str().expect("authored browser package");
            return done(probe.observe(Observation::ProbeFailed { pin: "-", message }));
        };
        #[cfg(windows)]
        let Some(package) = namespace::windows_spelling(&package) else { return done(probe.observe(Observation::ProbeFailed { pin: "-", message: "path" })); };
        let pin_file = package.join(rule["file"].as_str().expect("authored browser pin file"));
        let source = namespace::bounded_file(&pin_file, native_probe::pin_source_limit(&probe));
        let Some(pin) = native_probe::decode_pin(&probe, source.as_deref().unwrap_or_default()) else {
            return done(probe.pin_unavailable(Some(self.language), &pin_file.to_string_lossy()));
        };
        let command = self.script_host().and_then(|(executable, runtime)| {
            let browsers = chromium::cache(self.root, plan.entry, std::env::var_os(chromium::browser_environment()).as_deref())?;
            let mut command = chromium::command(&executable, &package, &browsers, &pin.version)?;
            command.current_dir(self.root).env("SEMIO_LANGUAGE", self.language);
            script_runtime::configure_launch_environment(&mut command, runtime, executable.parent()?,
                self.runtime.frontend.parent()?, std::env::var_os("PATH").as_deref())?;
            if let Some(record) = record { record.command_environment(&mut command); }
            Some(command)
        });
        let Some(command) = command else { return done(probe.observe(Observation::Missing { pin: &pin.version })); };
        let (language, id) = (self.language, plan.id);
        Box::new(move |cancelled: &(dyn Fn() -> bool + Sync)| {
            semio_framework_repo_profile::mark("tools.verify.native-chromium.probe", Some(id));
            let limit = probe.probe_timeout();
            let (location, expired) = bounded::within(limit, cancelled, |stop| chromium::observed_location(command, stop));
            match location {
                Some(location) => probe.observe(Observation::Browser { pin: &pin.version, location: &location }),
                None if expired => probe.timed_out(&pin.version, limit, language),
                None => probe.observe(Observation::Missing { pin: &pin.version }),
            }
        })
    }
}

fn done<'a>(report: super::Report) -> Work<'a> { Box::new(move |_| report) }
