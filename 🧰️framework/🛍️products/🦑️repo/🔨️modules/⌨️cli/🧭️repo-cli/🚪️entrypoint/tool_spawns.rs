//! 🔍️ Native entry for the read-only combined tool-spawn consultation.

pub(super) use semio_framework_repo_tool_spawn_policy::Command;
use semio_framework_repo_tool_spawn_policy::{Checkout, Documents, Listings};
use semio_framework_repo_tool_process::capture_output_scoped;
use std::sync::Mutex;
use std::io::{self, IsTerminal, Write};
use std::path::Path;
use std::time::{Duration, Instant};

fn git_files(root: &Path, args: &[String], original: &[String], cancelled: &(dyn Fn() -> bool + Sync), progress: &(dyn Fn() + Sync)) -> Result<Option<Vec<u8>>, i32> {
    let capture = super::super::tools::prepare_light_probe(root, root, "git", args, original)
        .and_then(|git| capture_output_scoped(git, Duration::from_secs(120), 512 * 1024 * 1024, Some(cancelled), progress).ok());
    if cancelled() {
        return Err(130);
    }
    let Some(capture) = capture else { return Ok(None) };
    if let Some(signal) = capture.interruption {
        return Err(128 + signal);
    }
    Ok((capture.exit == Some(0) && !capture.overflow && !capture.timed_out).then_some(capture.stdout))
}

/// 🧰️ Runs the read-only route when the checkout supplies the supported policy and source authority.
pub(super) fn run(operation: Command, root: Option<&Path>, language: &str, original: &[String]) -> Option<i32> {
    let updating = matches!(operation, Command::Prune { .. });
    let unavailable = || {
        if !updating { return None; }
        let message = if language == "de" { "Werkzeugaufrufregister konnte nicht sicher gelesen werden." }
            else { "Cannot establish source custody for the tool-spawn ledger." };
        eprintln!("[verify tool-spawns] {message}");
        Some(1)
    };
    let Some(root) = root else { return unavailable() };
    let Some(cancelled) = super::super::version::observe_cancellation() else { return unavailable() };
    let terminal = io::stderr().is_terminal();
    let last = Mutex::new(Instant::now());
    let progress = || {
        if !terminal {
            return;
        }
        let Ok(mut last) = last.lock() else { return };
        if last.elapsed() >= Duration::from_secs(2) {
            let message = if language == "de" { "Werkzeugaufrufe werden geprüft." } else { "Checking tool spawns." };
            eprintln!("[verify tool-spawns] {message}");
            *last = Instant::now();
        }
    };
    let missing = || if cancelled() { Some(130) } else { unavailable() };
    let Some(mut checkout) = Checkout::open(root, &cancelled, &progress) else { return missing() };
    let Some(documents) = Documents::read(&checkout) else { return missing() };
    if cancelled() { return Some(130); }
    let direct_args = ["ls-files", "-co", "--exclude-standard", "-z"].map(str::to_owned);
    let list = |arguments: &[String]| git_files(root, arguments, original, &cancelled, &progress);
    let result = match operation {
        Command::Inspect(options) => {
            let Some(consultation) = documents.select(&checkout, &cancelled) else { return missing() };
            let mut raw_args = direct_args.to_vec();
            raw_args.push("--".to_owned());
            raw_args.extend(consultation.raw_roots().iter().cloned());
            let direct = match list(&direct_args) { Ok(value) => value?, Err(code) => return Some(code) };
            let raw = match list(&raw_args) { Ok(value) => value?, Err(code) => return Some(code) };
            let listings = Listings { direct: &direct, raw: &raw };
            consultation.render(listings, options, &mut checkout, (io::stdout().lock(), io::stderr().lock()), &cancelled)
        }
        Command::Prune { accept_new } => {
            let Some(prune) = documents.prepare_prune(&cancelled) else { return missing() };
            let direct = match list(&direct_args) {
                Ok(Some(value)) => value,
                Ok(None) => return missing(),
                Err(code) => return Some(code),
            };
            prune.commit(&direct, accept_new, &checkout, &cancelled, &progress).and_then(|result| {
                let mut output = io::stdout().lock();
                if language == "de" {
                    writeln!(output, "[verify tool-spawns] Register geschrieben: {} Testdateien (zuvor {}).",
                        result.current_rows, result.prior_rows)?;
                } else {
                    writeln!(output, "[verify tool-spawns] ledger written: {} test files (was {}).",
                        result.current_rows, result.prior_rows)?;
                }
                semio_framework_repo_profile::mark("verify.tool-spawns.native-prune", None);
                Ok(Some(0))
            })
        }
    };
    match result {
        Ok(code) => {
            if code.is_some() {
                semio_framework_repo_profile::mark("verify.tool-spawns.native", None);
            }
            code
        }
        Err(error) if error.kind() == io::ErrorKind::Interrupted || cancelled() => Some(130),
        Err(error) => {
            let message = if language == "de" { "Werkzeugaufrufe konnten nicht geprüft werden" } else { "Cannot verify tool spawns" };
            eprintln!("[verify tool-spawns] {message}: {error}");
            Some(1)
        }
    }
}
