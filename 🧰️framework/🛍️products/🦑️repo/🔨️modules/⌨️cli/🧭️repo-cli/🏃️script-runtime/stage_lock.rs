//! 🚪 Connects native Stage operations to registered Cargo and terminal owners.

use super::{message_language, observe_cancellation};
use crate::repo_cli::{owned_child, run_record::Run, version};
use semio_framework_process_stdio::WorkerOutput;
use semio_framework_repo_stage_lock::{command, execution::ChildResult, ingress::{self, Operation}};
use std::{cell::RefCell, path::Path, process::Command, time::Duration};

pub(super) fn try_run(
    input: &crate::repo_cli::entrypoint::RuntimeArguments<'_>,
    root: &Path,
    cwd: &Path,
    executable: &Path,
    registry: &serde_json::Value,
    env: version::Environment<'_>,
) -> Option<i32> {
    let args = input.options;
    if !input.tail.is_empty() { return None; }
    let request = ingress::parse(args)?;
    let stage = cwd.join(request.stage);
    let (store, configuration) = request.operation.cargo_settings();
    let (cargo_phase, native_phase) = match request.operation {
        Operation::Lock => ("stage.lock.cargo", "stage.lock.native"),
        Operation::Cargo { .. } => ("stage.cargo.child", "stage.cargo.native"),
    };
    let base = env(command::override_name()).filter(|value| !value.is_empty()).map(|value| cwd.join(value));
    if base.as_ref().is_some_and(|path| !path.starts_with(root.join(".cache"))) { return None; }
    let home = std::env::home_dir();
    let placement = command::Placement { base: base.as_deref(), home: home.as_deref() };
    let language = message_language(root, registry, args, env).ok()?;
    let cancelled = observe_cancellation()?;
    let record = RefCell::new(None::<Run>);
    let begin_run = || {
        let mut current = record.borrow_mut();
        if current.is_none() { *current = Run::start_build(root, input.arguments, env); }
    };
    let result = command::run_selected(root, &stage, &placement, &language, &request.operation, &cancelled, |line| {
        begin_run();
        let bytes = format!("{line}\n").into_bytes();
        if let Some(record) = record.borrow_mut().as_mut() { record.copy(&bytes); }
        let _ = WorkerOutput::stderr(&cancelled).and_then(|output| output.send(bytes));
    }, |overlay, argv| {
        let _cargo = semio_framework_repo_profile::enter(cargo_phase, argv.first().copied());
        let mut cargo = Command::new(executable);
        cargo.arg("--repo").arg(root).arg("cargo").arg(format!("--store={store}")).arg(format!("--configuration={configuration}")).arg("--")
            .args(argv).current_dir(overlay);
        if let Some(record) = record.borrow().as_ref() { record.command_environment(&mut cargo); }
        if matches!(request.operation, Operation::Cargo { kind, .. } if kind.compiler()) {
            cargo.current_dir(root).env(semio_framework_repo_cargo_request::land_overlay_variable(), overlay);
            for name in ingress::cargo_run_variables() { cargo.env_remove(name); }
        }
        if matches!(request.operation, Operation::Cargo { .. }) {
            let result = owned_child::capture_combined_observed(cargo, Duration::from_secs(3600), 16 * 1024 * 1024, Some(&cancelled), || {}, |bytes| {
                let _ = WorkerOutput::stderr(&cancelled).and_then(|output| output.send(bytes.to_vec()));
            });
            return match result {
                Ok(result) if !result.overflow => {
                    if let Some(record) = record.borrow_mut().as_mut() { record.copy(&result.output); }
                    ChildResult { status: result.exit.or(result.signal.map(|signal| 128 + signal)), output: String::from_utf8_lossy(&result.output).into_owned() }
                }
                Ok(_) => ChildResult { status: None, output: "Cargo output exceeded capture bounds".into() },
                Err(error) => ChildResult { status: None, output: error.to_string() },
            };
        }
        match owned_child::capture_output_with_stderr(cargo, Duration::from_secs(3600), 16 * 1024 * 1024, Some(&cancelled), || {}, || WorkerOutput::stderr(&cancelled)) {
            Ok(result) if !result.overflow => ChildResult {
                status: result.exit.or(result.child_signal.map(|signal| 128 + signal)),
                output: String::from_utf8_lossy(&result.stderr).into_owned(),
            },
            Ok(_) => ChildResult { status: None, output: "Cargo output exceeded capture bounds".into() },
            Err(error) => ChildResult { status: None, output: error.to_string() },
        }
    });
    let code = match result {
        Some(result) => {
            begin_run();
            semio_framework_repo_profile::mark(native_phase, Some(result.status));
            let bytes = format!("{}\n", result.render(&language, request.json)).into_bytes();
            if let Some(record) = record.borrow_mut().as_mut() { record.copy(&bytes); }
            let written = WorkerOutput::stdout(&cancelled).and_then(|stream| stream.send(bytes));
            if cancelled() && result.code() != 0 { 130 }
            else if written.is_err() && result.code() == 0 { 1 }
            else { result.code() }
        }
        None if cancelled() => 130,
        None => return None,
    };
    if let Some(record) = record.into_inner() { record.finish(code); }
    Some(code)
}
