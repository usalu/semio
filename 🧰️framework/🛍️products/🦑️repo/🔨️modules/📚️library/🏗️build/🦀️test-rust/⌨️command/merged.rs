//! 🧩 Executes the exact Cargo test selections published by one admitted scheduler ticket.

use super::{POLICY, command, message, owned_child, planner, run_record};
use planner::{Package, Part};
use semio_framework_checkout_snapshot_lease::ClosedCheckout;
use semio_framework_repo_cargo_request::retained_test;
use semio_framework_agent_sessions as session_store;
use semio_framework_repo_scheduler_command as scheduler;
use semio_framework_repo_scheduler_identity as identity;
use semio_framework_repo_scheduler_ticket::{
    Completion, Exit, MergedWorkDone, Notice, PartExit, Progress, TicketOutcome, TicketPorts,
    TicketRequest, WorkContext,
};
use serde_json::json;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    hash::{BuildHasher, RandomState},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::Command,
};

type Evidence = BTreeMap<(String, String), Option<bool>>;
const SCHEDULED_JOB: &str = "SEMIO_SCHEDULED_JOB";

pub(super) struct Run<'a> {
    pub root: &'a Path,
    pub executable: &'a Path,
    pub language: &'a str,
    pub test: Option<&'a str>,
    pub workspace: &'a [Package],
    pub workspace_root: &'a Path,
    pub source: Option<&'a ClosedCheckout<'a>>,
}

struct Batch {
    filters: BTreeSet<String>,
    parts: Vec<Part>,
}

fn batches<'a>(parts: impl Iterator<Item = &'a Part>) -> Vec<Batch> {
    let mut owners: BTreeMap<_, BTreeSet<String>> = BTreeMap::new();
    for part in parts {
        owners.entry((&part.package, &part.binary)).or_default().extend(part.filters.iter().cloned());
    }
    let mut batches: Vec<Batch> = Vec::new();
    for ((package, binary), filters) in owners {
        let part = Part {
            package: package.clone(),
            binary: binary.clone(),
            filters: filters.iter().cloned().collect(),
        };
        if let Some(batch) = batches.iter_mut().find(|batch| {
            batch.filters == filters && batch.parts.iter().all(|other| other.binary != *binary)
        }) {
            batch.parts.push(part);
        } else {
            batches.push(Batch { filters, parts: vec![part] });
        }
    }
    batches
}

fn verdict(evidence: impl Iterator<Item = Option<bool>>, shared: bool) -> PartExit {
    let mut missing = false;
    for result in evidence {
        match result {
            Some(false) => return PartExit::Failed,
            None => missing = true,
            Some(true) => {}
        }
    }
    match (missing, shared) {
        (false, _) => PartExit::Ok,
        (true, false) => PartExit::Failed,
        (true, true) => PartExit::Split,
    }
}

fn trusted_evidence(passed: bool, result: Option<bool>) -> Option<bool> {
    result.filter(|success| passed || !success)
}

/// 🚪 Opens a Cargo child without a scheduler grant claim. Cargo uses its normal capacity owner.
pub(super) fn cargo_child(executable: &Path, root: &Path, language: &str) -> Command {
    let mut child = command(executable, root, language);
    child.env_remove(SCHEDULED_JOB);
    child
}

impl Run<'_> {
    fn valid(&self, part: &Part) -> bool {
        !part.filters.is_empty() && part.filters.iter().all(|filter| {
            if filter.starts_with('-') || filter.chars().any(|character| character.is_whitespace() || character.is_control()) {
                return false;
            }
            let path = match self.test {
                Some(name) => format!("{}::{name}::{filter}", part.package),
                None => format!("{}::{filter}", part.package),
            };
            planner::select(&path, self.workspace).is_ok_and(|row| {
                row.package == part.package && row.test.as_deref() == self.test
                    && row.binary == part.binary && row.filter == *filter
            })
        })
    }

    fn judge(
        &self,
        parts: &[Part],
        address: (&str, &str),
        stopped: &(dyn Fn() -> bool + Sync),
        capture: &mut Vec<u8>,
    ) -> io::Result<Evidence> {
        let mut child = cargo_child(self.executable, self.root, self.language);
        let arguments = match self.source {
            Some(held) => {
                held.recheck(stopped)?;
                let packages: Vec<_> = parts.iter().map(|part| part.package.as_str()).collect();
                let filters: Vec<_> = parts.first().ok_or(io::ErrorKind::InvalidInput)?.filters.iter().map(String::as_str).collect();
                child.current_dir(held.root()).env("SEMIO_BUILD_MODE", "prototype").env("SEMIO_LANGUAGE", self.language);
                retained_test::arguments(held.root(), held.digest(), &packages, self.test, &filters).ok_or(io::ErrorKind::InvalidInput)?
            }
            None => planner::arguments(self.test, parts),
        };
        child.args(arguments).env(address.0, address.1);
        let mut evidence: Vec<_> = parts.iter().map(|part| {
            let filters: Vec<_> = part.filters.iter().map(String::as_str).collect();
            planner::HarnessEvidence::new(&part.binary, &filters)
        }).collect();
        let status = owned_child::stream_combined(child, None, Some(stopped), || {}, |bytes| {
            let _ = io::stderr().lock().write_all(bytes);
            run_record::retain_failure_prefix(capture, bytes);
            for harness in &mut evidence {
                harness.observe(bytes);
            }
        })?;
        if stopped() || matches!(status.interruption.or(status.child_signal), Some(2 | 15)) || status.exit == Some(130) {
            return Err(io::ErrorKind::Interrupted.into());
        }
        if let Some(held) = self.source { held.recheck(stopped)?; }
        let mut verdicts = BTreeMap::new();
        for (part, mut harness) in parts.iter().zip(evidence) {
            harness.finish();
            for filter in &part.filters {
                let found = trusted_evidence(status.exit == Some(0), harness.result(filter));
                verdicts.insert((part.package.clone(), filter.clone()), found);
            }
        }
        Ok(verdicts)
    }

    fn execute(
        &self,
        ctx: WorkContext<'_>,
        own: &[Part],
        address: (&str, &str),
        directory: &Path,
    ) -> io::Result<MergedWorkDone<Vec<u8>>> {
        let mut entries = BTreeMap::new();
        let mut results = BTreeMap::new();
        for (ticket, payload) in ctx.parts {
            match serde_json::from_str::<Vec<Part>>(payload) {
                Ok(parts) if !parts.is_empty() && parts.iter().all(|part| self.valid(part)) => {
                    entries.insert(ticket.as_str(), parts);
                }
                _ => { results.insert(ticket.clone(), PartExit::Failed); }
            }
        }
        let mut requests: Vec<_> = entries.iter().map(|(id, parts)| (*id, parts.as_slice())).collect();
        if ctx.parts.is_empty() {
            requests.push((ctx.ticket_id, own));
        }
        let batches = batches(requests.iter().flat_map(|(_, parts)| parts.iter()));
        let mut evidence = BTreeMap::new();
        let mut capture = Vec::new();
        for (index, batch) in batches.iter().enumerate() {
            (ctx.progress)(Progress { phase: "test-rust".into(), done: index as u64, total: batches.len() as u64 });
            match self.judge(&batch.parts, address, ctx.cancelled, &mut capture) {
                Ok(seen) => evidence.extend(seen),
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {
                    return Ok(MergedWorkDone { completion: Completion::from_exit(Exit::Cancelled), parts: BTreeMap::new(), value: capture });
                }
                Err(error) => return Err(error),
            }
        }
        if (ctx.cancelled)() {
            return Err(io::ErrorKind::Interrupted.into());
        }
        for (ticket, parts) in requests {
            let evidence = &evidence;
            let rows = || parts.iter().flat_map(|part| part.filters.iter().map(move |filter| {
                let result = evidence.get(&(part.package.clone(), filter.clone())).copied().flatten();
                (part.package.as_str(), filter.as_str(), result)
            }));
            let result = verdict(rows().map(|(_, _, result)| result), ctx.parts.len() > 1);
            if ticket != ctx.ticket_id && result != PartExit::Split {
                let path = output_path(directory, ctx.job_id, ticket)?;
                fs::create_dir_all(path.parent().ok_or(io::ErrorKind::InvalidData)?)?;
                let mut output = fs::File::create_new(path)?;
                for (package, filter, result) in rows() {
                    let path = format!("{package}::{filter}");
                    let state = if result == Some(true) { "ok" } else { "failed" };
                    writeln!(output, "{}", message(self.language, "verdict", &[("path", &path), ("verdict", state)]))?;
                }
                output.flush()?;
            }
            results.insert(ticket.to_owned(), result);
        }
        let exit = match results.get(ctx.ticket_id) {
            Some(PartExit::Ok) => Exit::Ok,
            _ => Exit::Failed,
        };
        Ok(MergedWorkDone { completion: Completion::from_exit(exit), parts: results, value: capture })
    }
}

fn output_path(directory: &Path, job: &str, ticket: &str) -> io::Result<PathBuf> {
    let safe = |name: &str| !name.is_empty() && name.len() <= 128
        && name.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'~'));
    if !safe(job) || !safe(ticket) { return Err(io::ErrorKind::InvalidData.into()); }
    let subdirectory = POLICY["merged"]["directory"].as_str().ok_or(io::ErrorKind::InvalidData)?;
    Ok(directory.join(subdirectory).join(job).join(format!("{ticket}.log")))
}

fn notice(language: &str, notice: Notice) {
    let report = |key: &str, fields: &[(&str, String)]| {
        let _ = writeln!(io::stderr().lock(), "{}", scheduler::ticket_message(language, key, fields));
    };
    match notice {
        Notice::Attached | Notice::Polled => {}
        Notice::Queued(position) => report("queuedAt", &[("position", position.to_string())]),
        Notice::Watching(None) => report("joined", &[]),
        Notice::Watching(Some(progress)) => report("watchProgress", &[
            ("phase", progress.phase), ("done", progress.done.to_string()), ("total", progress.total.to_string()),
        ]),
        Notice::Resubmitted(attempt) => report("resubmitted", &[
            ("attempt", attempt.to_string()), ("max", semio_framework_repo_scheduler_ticket::policy()["maxResubmits"].to_string()),
        ]),
        Notice::Writer { key, values } => {
            let fields: Vec<_> = values.as_object().into_iter().flatten().map(|(key, value)| {
                (key.as_str(), value.as_str().map_or_else(|| value.to_string(), str::to_owned))
            }).collect();
            report(&key, &fields);
        }
    }
}

fn group(run: &Run<'_>) -> Option<String> {
    let source = run.source?;
    let environment = std::env::vars_os().map(|(key, value)| {
        Some((key.into_string().ok()?, value.into_string().ok()?))
    }).collect::<Option<BTreeMap<_, _>>>()?;
    let material = planner::merge_material(run.root.to_str()?, &environment)?;
    let bytes = serde_json::to_vec(&(source.digest(), run.test, run.language, material)).ok()?;
    Some(format!("native-test-rust:{}", semio_framework_hash::sha256_hex(&bytes)))
}

/// 🎟️ Submits the caller's exact selection, sharing only a verified source cohort.
pub(super) fn schedule(
    run: &Run<'_>,
    paths: &[String],
    own: &[Part],
    stopped: &(dyn Fn() -> bool + Sync),
) -> io::Result<TicketOutcome<Vec<u8>>> {
    if stopped() { return Err(io::ErrorKind::Interrupted.into()); }
    if own.is_empty() || own.iter().any(|part| !run.valid(part)) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let source_root = run.source.map_or(run.root, ClosedCheckout::root);
    if std::fs::canonicalize(run.workspace_root)? != std::fs::canonicalize(source_root)? {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    if let Some(held) = run.source { held.recheck(stopped)?; }
    let env = |name: &str| std::env::var(name).ok();
    scheduler::supports(run.root, &env).ok_or(io::ErrorKind::Unsupported)?;
    let directory = scheduler::ticket_directory(&env).ok_or(io::ErrorKind::NotFound)?;
    if std::env::var_os(SCHEDULED_JOB).is_some() {
        let job = env(SCHEDULED_JOB).ok_or(io::ErrorKind::InvalidData)?;
        scheduler::inherited_runner(&env, &job).ok_or(io::ErrorKind::PermissionDenied)?;
        let session = session_store::scheduled_session(run.root, &env, semio_framework_repo_workspace::spawn_command)?;
        let cancelled = || stopped() || scheduler::inherited_runner(&env, &job).is_none();
        let done = run.execute(WorkContext {
            job_id: &job, ticket_id: "self", reserve_megabytes: 0, parts: &[], cancelled: &cancelled, progress: &|_| {},
        }, own, session.child_environment(), &directory)?;
        return Ok(TicketOutcome {
            exit: done.completion.exit, shared: false, job_id: String::new(), ticket_id: String::new(), value: Some(done.value),
        });
    }
    let session = session_store::scheduled_session(run.root, &env, semio_framework_repo_workspace::spawn_command)?;
    let root = run.root.to_str().ok_or(io::ErrorKind::InvalidData)?;
    let id = format!("test-{}-{:016x}", std::process::id(), RandomState::new().hash_one(session_store::now()));
    let payload = serde_json::to_string(own)?;
    let cohort = group(run).filter(|_| payload.encode_utf16().count() <= 4096);
    let args: Vec<_> = ["test-rust", "--"].into_iter().chain(paths.iter().map(String::as_str)).collect();
    let key = identity::key(&args, &id);
    let mut request = json!({
        "id": id, "agent": session.agent_id, "workspace": root, "class": "compile", "priority": "agent",
        "depth": 0, "weight": session.weight, "key": key, "estimate": POLICY["estimate"],
    });
    if let Some(group) = cohort {
        request["merge"] = json!({"group": group, "part": payload});
    }
    let request = TicketRequest::parse(&request.to_string())?;
    let ports = TicketPorts { cancelled: stopped, notice: &|value| notice(run.language, value) };
    let outcome = scheduler::run_merged_ticket(&directory, &env, request, ports, |ctx| {
        run.execute(ctx, own, session.child_environment(), &directory)
    }).map_err(|error| {
        if stopped() { io::ErrorKind::Interrupted.into() } else { io::Error::other(format!("{error:?}")) }
    })?;
    if let Some(held) = run.source.filter(|_| outcome.exit != Exit::Cancelled) { held.recheck(stopped)?; }
    if outcome.shared && outcome.exit != Exit::Cancelled {
        if let Ok(path) = output_path(&directory, &outcome.job_id, &outcome.ticket_id) {
            let mut output = String::new();
            if fs::File::open(&path).is_ok_and(|file| file.take(65_537).read_to_string(&mut output).is_ok())
                && output.len() <= 65_536
            {
                let mut diagnostics = io::stderr().lock();
                let _ = writeln!(diagnostics, "{}", message(run.language, "sharedOutput", &[("job", &outcome.job_id)]));
                let _ = diagnostics.write_all(output.as_bytes());
                let _ = fs::remove_file(&path);
                if let Some(directory) = path.parent() { let _ = fs::remove_dir(directory); }
            }
        }
    }
    Ok(outcome)
}

#[cfg(test)]
#[path = "../🧪️tests/native-merged.rs"]
mod tests;
