//! 📦️ Publishes the selected repository export under its owning process control.

use semio_framework_repo_cli_command_framework::{CliError, CommandControl, Invocation};
use semio_framework_repo_cli_tree_source_and_search::collect_export_entities;
use semio_framework_repo_events::{Interrupt, Progress, Store, StoreError, encode_export_snapshot};
use serde_json::{Value, json};
use std::{cell::{Cell, RefCell}, io::Write, path::PathBuf, sync::LazyLock, time::{Duration, Instant}};

static PROTOCOL: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(include_str!("🧬️schema/🔣️.json"))
    .expect("authored export progress")["definitions"]["Protocol"]["const"].take());

struct Reporter<'a> {
    control: Option<CommandControl>,
    output: RefCell<&'a mut dyn Write>,
    phase: Cell<&'static str>,
    last: Cell<Instant>,
}

impl Reporter<'_> {
    fn start(&self, phase: &'static str) {
        self.phase.set(phase);
        self.emit("started", None);
    }

    fn emit(&self, step: &str, counts: Option<(usize, usize)>) {
        let Some(control) = &self.control else { return; };
        let phase = self.phase.get();
        let Some(text) = PROTOCOL["phases"][phase][step][control.language].as_str() else { return; };
        self.last.set(Instant::now());
        let mut output = self.output.borrow_mut();
        let _ = match counts {
            Some((current, total)) if total > 0 => writeln!(output, "[export.{phase}.{step}] {text} ({current}/{total})"),
            Some((current, _)) => writeln!(output, "[export.{phase}.{step}] {text} ({current})"),
            None => writeln!(output, "[export.{phase}.{step}] {text}"),
        };
        let _ = output.flush();
    }

    fn error(&self, error: StoreError) -> CliError {
        if error == StoreError::Cancelled {
            self.emit("cancelled", None);
            CliError::Exit(130)
        } else {
            CliError::Message(error.to_string())
        }
    }
}

impl Interrupt for Reporter<'_> {
    fn cancelled(&self) -> bool { self.control.as_ref().is_some_and(|control| (control.cancelled)()) }

    fn report(&self, progress: Progress) {
        if self.phase.get() == "append" && progress.step == "waiting" {
            self.emit("waiting", None);
        } else if self.phase.get() == "append" && matches!(progress.step.as_str(), "staged" | "writing" | "committed") {
            self.emit(&progress.step, Some((progress.current, progress.total)));
        } else if self.last.get().elapsed() >= Duration::from_millis(PROTOCOL["intervalMilliseconds"].as_u64().expect("export progress interval")) {
            self.emit("progress", Some((progress.current, progress.total)));
        }
    }
}

/// 📤️ Exports the typed snapshot while preserving committed and cancelled terminal outcomes.
pub fn export(invocation: &mut Invocation<'_>) -> Result<(), CliError> {
    let context = invocation.context();
    let output = invocation.args().first().map(|path| PathBuf::from(path.as_str())).unwrap_or_else(|| context.root().join("repo.events.jsonl"));
    let reporter = Reporter { control: invocation.control(), output: RefCell::new(&mut *invocation.err), phase: Cell::new("collect"), last: Cell::new(Instant::now()) };
    reporter.start("collect");
    let entities = collect_export_entities(&context, &reporter).map_err(|error| reporter.error(error))?;
    reporter.start("encode");
    let snapshot = encode_export_snapshot(entities, &reporter).map_err(|error| reporter.error(error))?;
    reporter.start("append");
    Store::new(&output).append(&snapshot.inputs, &reporter).map_err(|error| reporter.error(error))?;
    drop(reporter);
    let result = json!({
        "path": output.display().to_string(), "snapshot": snapshot.snapshot,
        "technologies": snapshot.count("technology"), "bundles": snapshot.count("bundle"),
        "folders": snapshot.count("folder"), "files": snapshot.count("file"),
        "sections": snapshot.count("section"), "definitions": snapshot.count("definition"),
    });
    invocation.println(&serde_json::to_string_pretty(&result).map_err(|error| error.to_string())?);
    Ok(())
}
