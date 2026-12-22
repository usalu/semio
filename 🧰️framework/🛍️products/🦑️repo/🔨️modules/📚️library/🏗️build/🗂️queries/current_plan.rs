//! 🗓️ Plans one task from the sealed current graph generation and runs the narrow class of tasks the Rust side executes itself.

use super::task_plan_reply;
use crate::repo_cli::{run_record::Run, script_runtime::{self, namespace::bounded_file, observe_cancellation}, version};
use semio_framework_process_stdio::WorkerOutput;
use semio_framework_repo_library_build_graph::{projection, public_catalogue, run_many_request::pinned_plan::Plan};
use serde_json::{json, Value};
use std::{collections::HashSet, io::Write, path::{Path, PathBuf}, process::Command, sync::LazyLock, time::{Duration, Instant}};

const LIVE: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations/📖️documents/📡️worker/🔣️.json";

static CONTRACT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/current-plan.json")).expect("current plan contract"));

fn rule(name: &str) -> &'static Value { &CONTRACT["definitions"][name]["const"] }

fn say(language: &str, key: &str, fields: &[(&str, &str)]) -> String {
    fields.iter().fold(rule("Messages")[language][key].as_str().unwrap_or_default().to_owned(), |text, (name, value)| text.replace(&format!("{{{name}}}"), value))
}

/// 📜️ Whether a graph policy plans from the sealed generation: the explicit `current` and the unnamed default; `fresh` and every other policy keep the live tree and the TypeScript door.
fn sealed_policy(policy: Option<&str>) -> bool { policy.is_none_or(|name| Some(name) == rule("Policy")["graphPolicy"].as_str()) }

/// 🧾️ A parsed current-graph request with the tool it was made under.
pub(crate) type ReadOnlyPlan = (Plan, String);

/// ⏩️ Whether a command line may be a read-only plan that is answered before the mesh is ensured: an explicit dry run of `run` that nothing else claims.
pub(crate) fn before_mesh_candidate(args: &[String], claimed: impl FnOnce() -> bool) -> bool {
    crate::repo_cli::version::command_words(args).first().is_some_and(|word| word == "run")
        && args.iter().take_while(|word| *word != "--").any(|word| matches!(word.as_str(), "--dry-run" | "--dry-run=true"))
        && !claimed()
}

/// 📥️ Admits a single-task run or plan whose graph policy is the sealed generation, under the registered tool.
pub(crate) fn request(args: &[String], env: version::Environment<'_>) -> Option<ReadOnlyPlan> {
    let (task, policy, tool) = super::pinned_inputs::plan_words(args, env)?;
    if !sealed_policy(policy.as_deref()) { return None; }
    let stop = observe_cancellation()?;
    let plan = Plan::parse_current(&task, env("SEMIO_BUILD_MODE").as_deref(), &stop).ok()??;
    (plan.report.is_none() && plan.git.is_none()).then_some((plan, tool))
}

struct Refusal { task: String, executor: String, reason: &'static str }

struct Step { id: String, program: Option<String>, argv: Vec<String>, cwd: PathBuf, env: Vec<(String, String)> }

/// 🔤️ Whether JavaScript's `\s` matches the character: the set the TS launcher rejects (U+0085 is not in it, U+FEFF is).
fn javascript_space(part: char) -> bool {
    matches!(part, '\u{9}'..='\u{d}' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
}

fn literal(command: &str) -> Option<Vec<String>> {
    let script = &rule("Policy")["script"];
    let forbidden = script["forbidden"].as_str()?;
    if command.encode_utf16().count() > script["maximumBytes"].as_u64()? as usize { return None; }
    let mut words = command.split(' ');
    if words.next()? != script["program"].as_str()? { return None; }
    let words: Vec<&str> = words.collect();
    let first = *words.first()?;
    let extension = script["extensions"].as_array()?.iter().filter_map(Value::as_str).find(|extension| first.ends_with(extension))?;
    let prefix = script["prefix"].as_str()?;
    (first.starts_with(prefix) && first.len() > prefix.len() + extension.len()
        && words.iter().all(|word| !word.is_empty() && word.chars().all(|part| part > ' ' && part != '\u{7f}' && !javascript_space(part) && !forbidden.contains(part)))
    ).then(|| words.into_iter().map(str::to_owned).collect())
}

fn order(plan: &Value) -> Vec<String> {
    let edges = &plan["tasks"]["dependencies"];
    let mut done = HashSet::new();
    let mut order = Vec::new();
    let mut roots: Vec<_> = plan["tasks"]["roots"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    roots.extend(plan["selected"].as_array().into_iter().flatten().filter_map(Value::as_str));
    let mut stack: Vec<(&str, bool)> = roots.into_iter().rev().map(|id| (id, false)).collect();
    while let Some((id, expanded)) = stack.pop() {
        if expanded { order.push(id.to_owned()); continue; }
        if !done.insert(id) { continue; }
        stack.push((id, true));
        stack.extend(edges[id].as_array().into_iter().flatten().filter_map(Value::as_str).map(|next| (next, false)));
    }
    order
}

fn step(task: &Value, mode: &str, arguments: &[String], explicit: bool, root: &Path) -> Result<Option<Step>, (String, &'static str)> {
    let executors = &rule("Executors")["refused"];
    let refuse = |executor: &str, reason| Err((executor.to_owned(), reason));
    let name = |key: &'static str| executors[key].as_str().unwrap_or(key);
    let definition = &task["definition"];
    let execution = &definition["execution"];
    let semio = &definition["metadata"]["semio"];
    if definition["continuous"] == true { return refuse(name("continuous"), "executor"); }
    if semio["execution"]["kind"] == "orchestration" { return refuse(name("orchestration"), "executor"); }
    if !semio["rustUnit"].is_null() { return refuse(name("rustUnit"), "executor"); }
    let kind = execution["kind"].as_str().unwrap_or_default();
    for (field, key) in [("commands", "commands"), ("nativeOwnerCommand", "nativeOwnerCommand"), ("readyWhen", "readyWhen"), ("ownerArguments", "ownerArguments")] {
        if !execution[field].is_null() { return refuse(name(key), "executor"); }
    }
    if definition["cache"] != false { return refuse(kind, "cached"); }
    let receipt = rule("Policy")["receiptDirectory"].as_str().unwrap_or_default();
    if definition["outputs"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|output| output.starts_with(receipt)) { return refuse(kind, "receipt"); }
    let mut env = Vec::new();
    for (key, value) in execution["env"].as_object().into_iter().flatten() {
        if rule("Policy")["cargoDirectories"].as_array().into_iter().flatten().any(|directory| directory == key.as_str()) { return refuse(kind, "cargo"); }
        env.push((key.clone(), value.as_str().ok_or((kind.to_owned(), "executor"))?.to_owned()));
    }
    let configuration = task["configuration"].as_str();
    if let Some(configuration) = configuration.filter(|_| definition["configurations"].as_object().is_some_and(|rows| !rows.is_empty())) {
        let row = &definition["configurations"][configuration];
        let only_environment = row.as_object().is_some_and(|fields| fields.len() == 1) && row["execution"].as_object().is_some_and(|fields| fields.len() == 1 && fields.contains_key("env"));
        if !only_environment { return refuse(kind, "configuration"); }
        for (key, value) in row["execution"]["env"].as_object().into_iter().flatten() {
            env.retain(|(known, _)| known != key);
            env.push((key.clone(), value.as_str().ok_or((kind.to_owned(), "configuration"))?.to_owned()));
        }
    }
    if arguments.iter().len() > 0 && definition["dependsOn"].as_array().into_iter().flatten().any(|entry| entry["params"] == "forward") { return refuse(kind, "forwarded"); }
    if kind == "noop" { return Ok(None); }
    let program = execution["program"].as_str().filter(|name| !name.is_empty());
    if program.is_none() && kind != "command" { return refuse(if kind.is_empty() { name("shell") } else { kind }, "executor"); }
    let argv = match program { Some(_) => Some(Vec::new()), None => execution["command"].as_str().and_then(literal) };
    let Some(argv) = argv else { return refuse(name("shell"), "executor"); };
    let (project_root, project) = (task["root"].as_str().unwrap_or_default(), task["project"].as_str().unwrap_or_default());
    let workspace = root.to_str().ok_or_else(|| (kind.to_owned(), "directory"))?;
    let cwd = execution["cwd"].as_str().map(|text| if program.is_some() { text.to_owned() } else { text.replace("{workspaceRoot}", workspace).replace("{projectRoot}", project_root).replace("{projectName}", project) });
    if cwd.as_deref().is_some_and(|text| text.contains('{') && program.is_none()) { return refuse(kind, "directory"); }
    let cwd = root.join(cwd.as_deref().unwrap_or("."));
    let physical = root.canonicalize().ok();
    if !cwd.canonicalize().ok().zip(physical.as_ref()).is_some_and(|(directory, base)| directory.starts_with(base) && directory.is_dir()) { return refuse(kind, "directory"); }
    if program.is_none() && !cwd.join(&argv[0]).canonicalize().ok().zip(physical.as_ref()).is_some_and(|(file, base)| file.starts_with(base) && file.is_file()) { return refuse(kind, "script"); }
    let mut argv = argv;
    if program.is_some() || execution["forwardAllArgs"] != false {
        argv.extend(execution["args"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
        if explicit { argv.extend(arguments.iter().cloned()); }
    }
    env.extend([("SEMIO_BUILD_TOOL", "semio"), ("SEMIO_WORKSPACE_ROOT", workspace), ("SEMIO_TASK_PROJECT", project), ("SEMIO_TASK_TARGET", task["target"].as_str().unwrap_or_default()), ("SEMIO_BUILD_MODE", mode)]
        .map(|(key, value)| (key.to_owned(), value.to_owned())));
    if let Some(configuration) = configuration { env.push(("SEMIO_TASK_CONFIGURATION".to_owned(), configuration.to_owned())); }
    Ok(Some(Step { id: task["id"].as_str().unwrap_or_default().to_owned(), program: program.map(str::to_owned), argv, cwd, env }))
}

/// 🔗️ The selection namespace the TypeScript semio backend derives to detect a task that selects itself again: the first 16 hex digits of the digest of the selected ids, the arguments and the configuration.
fn namespace(selected: &[&str], arguments: &[String], configuration: Option<&str>) -> String {
    let tail = configuration.map(|name| format!(",\"configuration\":{}", Value::from(name))).unwrap_or_default();
    let body = format!("{{\"selected\":{},\"args\":{}{tail}}}", json!(selected), json!(arguments));
    semio_framework_hash::sha256_hex(body.as_bytes())[..16].to_owned()
}

/// 🔗️ The chain the children inherit, or `None` when the namespace already occurs in the incoming chain.
fn chain(incoming: &str, namespace: &str) -> Option<String> {
    let known: Vec<_> = incoming.split(':').filter(|part| !part.is_empty()).collect();
    if known.contains(&namespace) { return None; }
    Some(known.into_iter().chain([namespace]).collect::<Vec<_>>().join(":"))
}

fn admit(document: &Value, request: &Value, root: &Path, incoming: &str) -> Result<Vec<Step>, Vec<Refusal>> {
    let mode = request["authority"].as_str().unwrap_or_default();
    let arguments: Vec<String> = request["args"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect();
    let selected: Vec<_> = document["plan"]["selected"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let rows: Vec<&Value> = document["tasks"].as_array().into_iter().flatten().collect();
    let (mut steps, mut refusals) = (Vec::new(), Vec::new());
    let Some(chain) = chain(incoming, &namespace(&selected, &arguments, request["configuration"].as_str())) else { return Err(Vec::new()); };
    for id in order(&document["plan"]) {
        let Some(task) = rows.iter().find(|row| row["id"] == id.as_str()) else { refusals.push(Refusal { task: id, executor: "?".into(), reason: "executor" }); continue; };
        match step(task, mode, &arguments, selected.contains(&id.as_str()), root) {
            Ok(Some(mut step)) => { step.env.push(("SEMIO_BUILD_SELECTION_CHAIN".to_owned(), chain.clone())); steps.push(step); }
            Ok(None) => {}
            Err((executor, reason)) => refusals.push(Refusal { task: id, executor, reason }),
        }
    }
    if refusals.is_empty() { Ok(steps) } else { Err(refusals) }
}

#[cfg(unix)]
fn terminate(child: &mut std::process::Child) {
    unsafe extern "C" { fn kill(process: i32, number: i32) -> i32; }
    unsafe { kill(-(child.id() as i32), 15); }
}

#[cfg(not(unix))]
fn terminate(child: &mut std::process::Child) { let _ = child.kill(); }

fn plain(mut command: Command, stop: &(dyn Fn() -> bool + Sync)) -> std::io::Result<i32> {
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    let mut child = command.spawn()?;
    loop {
        if let Some(status) = child.try_wait()? { return Ok(status.code().unwrap_or(1)); }
        if stop() {
            terminate(&mut child);
            let _ = child.wait();
            return Ok(rule("Policy")["interruptedExit"].as_u64().unwrap_or(130) as i32);
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn execute(steps: Vec<Step>, language: &str, run: &mut Option<Run>, stop: &(dyn Fn() -> bool + Sync)) -> i32 {
    let count = steps.len();
    let write = |text: String| { if let Ok(mut output) = WorkerOutput::stderr(stop) { let _ = writeln!(output, "{text}"); } };
    write(say(language, "running", &[("count", &count.to_string())]));
    for (position, step) in steps.into_iter().enumerate() {
        if stop() { write(say(language, "cancelled", &[("task", &step.id)])); return 130; }
        write(say(language, "step", &[("index", &(position + 1).to_string()), ("count", &count.to_string()), ("task", &step.id)]));
        let Some(executable) = step.program.as_ref().map(PathBuf::from).or_else(|| std::env::current_exe().ok()) else { return 2; };
        let mut command = Command::new(executable);
        command.args(&step.argv).current_dir(&step.cwd).env_remove("SEMIO_TASK_RECEIPT");
        command.envs(step.env.iter().map(|(key, value)| (key, value)));
        if let Some(record) = run.as_ref() { record.command_environment(&mut command); }
        if position + 1 == count {
            let code = script_runtime::run(command, run.take());
            if code == 130 { write(say(language, "cancelled", &[("task", &step.id)])); }
            else if code != 0 { write(say(language, "failed", &[("task", &step.id), ("code", &code.to_string())])); }
            return code;
        }
        let code = match plain(command, stop) {
            Ok(code) => code,
            Err(error) => { write(say(language, "launch", &[("task", &step.id), ("error", &error.to_string())])); 2 }
        };
        if code != 0 {
            write(say(language, if code == 130 { "cancelled" } else { "failed" }, &[("task", &step.id), ("code", &code.to_string())]));
            if let Some(record) = run.take() { record.finish(code); }
            return code;
        }
    }
    if let Some(record) = run.take() { record.finish(0); }
    0
}

/// 🚀️ Plans from the sealed generation within one second of start; a dry run prints the plan, a run executes it natively or names the executor that keeps it on the TypeScript door.
pub(crate) fn serve(root: &Path, args: &[String], registry: &Value, env: version::Environment<'_>, run: &mut Option<Run>, (plan, tool): (Plan, String)) -> Option<i32> {
    let phase = rule("Policy")["phase"].as_str()?;
    let unavailable = format!("{phase}.unavailable");
    let skip = |reason: &str| semio_framework_repo_profile::mark(&unavailable, Some(reason));
    if run.is_none() { skip("run-record"); return None; }
    let Some(stop) = observe_cancellation() else { skip("cancellation"); return None; };
    if !matches!(public_catalogue::CapacityContext::from_environment(env), Some(public_catalogue::CapacityContext::Direct)) { skip("capacity-context"); return None; }
    let contract = || bounded_file(&root.join(LIVE), public_catalogue::CONTRACT.len() as u64).is_some_and(|bytes| bytes == public_catalogue::CONTRACT.as_bytes());
    if !contract() { skip("contract"); return None; }
    let Some(language) = version::language_protocol(root, registry).ok().and_then(|protocol| version::language(&protocol, registry["languages"].as_array()?, args, env, version::system_languages).ok()) else { skip("language"); return None; };
    let Some(backend) = public_catalogue::storage_backend(root, env, &stop) else { skip("storage-backend"); return None; };
    let budget = machine_state::path(root, [".cache/b"], env);
    let deadline = Instant::now() + public_catalogue::Query::duration();
    let executing = !plan.dry_run;
    if executing && tool != rule("Policy")["executingTool"].as_str()? { skip("tool-executor"); return None; }
    let resource = format!("{phase}.resource");
    let progress = |detail: &str| semio_framework_repo_profile::mark(&resource, Some(detail));
    let decline = |reason: &str| {
        semio_framework_repo_profile::mark(&format!("{phase}.declined"), Some(reason));
        if let Some(message) = public_catalogue::native_declined(language, reason) {
            if let Ok(mut output) = WorkerOutput::stderr(&stop) { let _ = writeln!(output, "{message}"); }
        }
        None
    };
    let attempt = || semio_framework_repo_profile::phase(&format!("{phase}.ingress"), None, || projection::current::read_task_plan(root, &budget, backend, &plan, projection::current::TaskPlanScope::Current, deadline, &stop, &progress));
    let mut read = attempt();
    for _ in 0..rule("Policy")["maximumRetries"].as_u64().unwrap_or(0) {
        if matches!(read, Err(projection::current::HeadError::Changed | projection::current::HeadError::Incomplete)) && !stop() && Instant::now() < deadline { read = attempt(); }
    }
    if stop() { return finish(run, 130); }
    let answer = match read { Ok(answer) => answer, Err(error) => return decline(&format!("{error:?}")) };
    if executing && answer.stale { return decline("Changed"); }
    if !contract() || public_catalogue::storage_backend(root, env, &stop) != Some(backend) { return decline("Changed"); }
    let Some(notices) = answer.notices(language, crate::repo_cli::session_store::now()) else { return decline("Unsupported"); };
    if let Ok(mut output) = WorkerOutput::stderr(&stop) { for notice in notices { let _ = writeln!(output, "{notice}"); } }
    if !executing {
        let mut bytes = answer.document.into_bytes();
        if !bytes.ends_with(b"\n") { bytes.push(b'\n'); }
        let written = WorkerOutput::stdout(&stop).and_then(|mut output| {
            for chunk in bytes.chunks(32 * 1024) {
                if stop() { return Err(std::io::ErrorKind::Interrupted.into()); }
                output.write_all(chunk)?;
                if let Some(record) = run.as_mut() { record.copy(chunk); }
            }
            Ok(())
        });
        let code = if stop() { 130 } else if written.is_ok() { 0 } else { 1 };
        if code == 0 { semio_framework_repo_profile::mark(&format!("{phase}.served"), None); }
        return finish(run, code);
    }
    let document: Value = serde_json::from_str(&answer.document).ok()?;
    match admit(&document, &plan.request, root, &env("SEMIO_BUILD_SELECTION_CHAIN").unwrap_or_default()) {
        Ok(steps) => {
            semio_framework_repo_profile::mark(&format!("{phase}.executing"), Some(&steps.len().to_string()));
            let code = execute(steps, language, run, &stop);
            Some(code)
        }
        Err(refusals) => {
            let reasons = rule("Reasons")[language].clone();
            if let Ok(mut output) = WorkerOutput::stderr(&stop) {
                for refusal in refusals {
                    let reason = reasons[refusal.reason].as_str().unwrap_or(refusal.reason);
                    let _ = writeln!(output, "{}", say(language, "refused", &[("task", &refusal.task), ("executor", &refusal.executor), ("reason", reason)]));
                }
            }
            semio_framework_repo_profile::mark(&format!("{phase}.refused"), None);
            None
        }
    }
}

static HANDOFF: std::sync::Mutex<Vec<(&'static str, String)>> = std::sync::Mutex::new(Vec::new());

/// 🤝️ Hands the planned graph slice and the task plan to the executor of another tool and leaves the process to the TypeScript door, which then neither asks the host service nor plans again; `Some(())` once both pointers are set. Not routed from `serve` yet: the handoff makes the TypeScript door skip the host service, whose cache keys, up-to-date short-circuit and scheduler admission nx and bazel runs must keep, so the routing waits until those are native and tested.
#[cfg_attr(not(test), allow(dead_code))]
fn hand_over(document: &Value, tool: &str, generation: u64, budget: &Path) -> Option<()> {
    let plans = budget.join("plans");
    let plan = task_plan_reply::envelope(document, tool, generation, document["assembly"].as_str()?);
    if task_plan_reply::refusal(&plan).is_some() { return None; }
    let slice = task_plan_reply::store(&plans, &json!({"graph": document["graph"]}).to_string()).ok()?;
    let task = task_plan_reply::store(&plans, &plan.to_string()).ok()?;
    *HANDOFF.lock().ok()? = vec![(task_plan_reply::SLICE, slice.to_string()), (task_plan_reply::HANDOFF, task.to_string())];
    semio_framework_repo_profile::mark(&format!("{}.handoff", rule("Policy")["phase"].as_str()?), Some(tool));
    Some(())
}

/// 🔌️ Gives the executor child the pointers of the handed plan, if one was written.
pub(crate) fn configure(command: &mut Command) {
    for (name, value) in HANDOFF.lock().into_iter().flat_map(|rows| rows.clone()) { command.env(name, value); }
}

fn finish(run: &mut Option<Run>, code: i32) -> Option<i32> {
    if let Some(record) = run.take() { record.finish(code); }
    Some(code)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn early_plan_candidates_match_shared_vectors() {
        let rows: Value = serde_json::from_str(include_str!("🧪️tests/⏩️before-mesh/🔣️.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let args: Vec<String> = serde_json::from_value(row["args"].clone()).unwrap();
            assert_eq!(before_mesh_candidate(&args, || row["claimed"] == true), row["candidate"] == true, "{row}");
        }
    }

    #[test]
    fn literal_commands_follow_the_typescript_native_launch() {
        let rows: Value = serde_json::from_str(include_str!("🧪️tests/literal-commands.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let expected = row["arguments"].as_array().map(|words| words.iter().map(|word| word.as_str().unwrap().to_owned()).collect::<Vec<_>>());
            assert_eq!(literal(row["command"].as_str().unwrap()), expected, "{row}");
        }
    }

    #[test]
    fn admission_runs_only_cache_free_literal_scripts_and_names_every_other_executor() {
        let fixture: Value = serde_json::from_str(include_str!("🧪️tests/admission.json")).unwrap();
        let root = std::env::temp_dir().join(format!("current-plan-{}", std::process::id()));
        std::fs::create_dir_all(root.join("pkg/app")).unwrap();
        std::fs::write(root.join("pkg/app/run.ts"), "").unwrap();
        let mut results = Vec::new();
        for case in fixture["cases"].as_array().unwrap() {
            let mut task = json!({"id":"app:run:prototype","project":fixture["project"],"target":fixture["target"],"root":fixture["root"],"definition":case["definition"]});
            if let Some(configuration) = case.get("configuration") { task["configuration"] = configuration.clone(); }
            let arguments: Vec<String> = case["args"].as_array().into_iter().flatten().map(|word| word.as_str().unwrap().to_owned()).collect();
            let answer = step(&task, fixture["mode"].as_str().unwrap(), &arguments, case["explicit"] == true, &root);
            results.push((case["name"].as_str().unwrap().to_owned(), case.clone(), answer));
        }
        std::fs::remove_dir_all(&root).unwrap();
        for (name, case, answer) in results {
            match (&answer, case.get("step"), case.get("refusal")) {
                (Ok(None), None, None) => assert_eq!(case["skip"], true, "{name}"),
                (Ok(Some(step)), Some(expected), None) => {
                    assert_eq!(json!(step.argv), expected["argv"], "{name}");
                    assert_eq!(json!(step.program), expected.get("program").cloned().unwrap_or(Value::Null), "{name}");
                    if let Some(cwd) = expected["cwd"].as_str() { assert_eq!(step.cwd, std::env::temp_dir().join(format!("current-plan-{}", std::process::id())).join(cwd), "{name}"); }
                    for (key, value) in expected["env"].as_object().unwrap() {
                        assert_eq!(step.env.iter().rev().find(|(known, _)| known == key).map(|(_, value)| value.as_str()), value.as_str(), "{name} {key}");
                    }
                }
                (Err((executor, reason)), None, Some(expected)) => {
                    assert_eq!(json!(executor), expected["executor"], "{name}");
                    assert_eq!(json!(reason), expected["reason"], "{name}");
                    for language in ["en", "de"] {
                        assert!(rule("Reasons")[language][*reason].is_string(), "{name} {language}");
                    }
                }
                _ => panic!("{name} does not match its vector"),
            }
        }
    }

    #[test]
    fn every_message_exists_in_english_and_german_with_the_same_fields() {
        let (english, german) = (&rule("Messages")["en"], &rule("Messages")["de"]);
        let fields = |text: &str| text.split('{').skip(1).filter_map(|rest| rest.split_once('}').map(|(name, _)| name.to_owned())).collect::<std::collections::BTreeSet<_>>();
        assert_eq!(english.as_object().unwrap().len(), german.as_object().unwrap().len());
        for (key, text) in english.as_object().unwrap() {
            assert_eq!(fields(text.as_str().unwrap()), fields(german[key].as_str().unwrap()), "{key}");
        }
        assert_eq!(rule("Reasons")["en"].as_object().unwrap().keys().collect::<Vec<_>>(), rule("Reasons")["de"].as_object().unwrap().keys().collect::<Vec<_>>());
    }

    #[test]
    fn dependencies_run_before_the_tasks_that_wait_for_them() {
        let plan = json!({"tasks":{"roots":["a"],"dependencies":{"b":["a"],"c":["a","b"]}},"selected":["c"]});
        assert_eq!(order(&plan), ["a", "b", "c"]);
    }

    #[test]
    fn planning_is_tool_neutral_and_only_the_pinned_plan_keeps_the_semio_gate() {
        let fixture: Value = serde_json::from_str(include_str!("🧪️tests/tools.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let args: Vec<String> = case["args"].as_array().unwrap().iter().map(|word| word.as_str().unwrap().to_owned()).collect();
            let environment = |name: &str| case["env"][name].as_str().map(str::to_owned);
            let answer = super::super::pinned_inputs::plan_words(&args, &environment);
            let expected = case["tool"].as_str().map(|tool| if tool == "default" { semio_framework_repo_library_build_graph::registered_default_tool() } else { tool });
            assert_eq!(answer.as_ref().map(|(_, _, tool)| tool.as_str()), expected, "{case}");
            if let Some((_, policy, _)) = &answer { assert_eq!(policy.as_deref(), Some(case["policy"].as_str().unwrap_or("current")), "{case}"); }
            let pinned = super::super::pinned_inputs::task_words(&args, &environment).is_some();
            assert_eq!(pinned, case["pinned"] == true, "{case}");
        }
        assert_eq!(rule("Policy")["executingTool"], "semio");
        for row in fixture["sealedPolicy"].as_array().unwrap() { assert_eq!(sealed_policy(row["policy"].as_str()), row["sealed"] == true, "{row}"); }
    }

    #[test]
    fn other_tools_receive_the_graph_slice_and_the_task_plan_instead_of_replanning() {
        let vectors: Value = serde_json::from_str(include_str!("../🧭️invocation/🛰️plan/🧾️task-plan/🧪️tests/vectors.json")).unwrap();
        let (case, generation) = (&vectors["fromExecuteDocument"], &vectors["generation"]);
        let mut document = case["document"].clone();
        document["assembly"] = generation["manifest"].clone();
        document["graph"] = json!({"version":1,"projects":{},"dependencies":[]});
        let budget = std::env::temp_dir().join(format!("semio-handoff-{}", std::process::id()));
        assert_eq!(hand_over(&document, case["tool"].as_str().unwrap(), generation["number"].as_u64().unwrap(), &budget), Some(()));
        let mut command = Command::new("true");
        configure(&mut command);
        let environment: std::collections::HashMap<_, _> = command.get_envs().filter_map(|(name, value)| Some((name.to_str()?.to_owned(), value?.to_str()?.to_owned()))).collect();
        for (name, expected) in [(task_plan_reply::SLICE, json!({"graph": document["graph"]})), (task_plan_reply::HANDOFF, case["envelope"].clone())] {
            let pointer: Value = serde_json::from_str(&environment[name]).unwrap();
            let body = std::fs::read_to_string(pointer["path"].as_str().unwrap()).unwrap();
            assert_eq!(pointer, task_plan_reply::pointer(pointer["path"].as_str().unwrap(), &body), "{name}");
            assert_eq!(serde_json::from_str::<Value>(&body).unwrap(), expected, "{name}");
        }
        document["assembly"] = Value::Null;
        assert_eq!(hand_over(&document, "bazel", 1, &budget), None);
        std::fs::remove_dir_all(&budget).unwrap();
    }

    #[test]
    fn the_selection_chain_matches_the_namespace_the_typescript_backend_derives() {
        let vectors: Value = serde_json::from_str(include_str!("🧪️tests/selection-chain.json")).unwrap();
        for case in vectors["cases"].as_array().unwrap() {
            let selected: Vec<_> = case["selected"].as_array().unwrap().iter().map(|id| id.as_str().unwrap()).collect();
            let arguments: Vec<String> = case["args"].as_array().unwrap().iter().map(|word| word.as_str().unwrap().to_owned()).collect();
            assert_eq!(namespace(&selected, &arguments, case["configuration"].as_str()), case["namespace"].as_str().unwrap(), "{case}");
        }
        for case in vectors["chains"].as_array().unwrap() {
            assert_eq!(chain(case["incoming"].as_str().unwrap(), case["namespace"].as_str().unwrap()).as_deref(), case["outgoing"].as_str().filter(|_| case["recursive"] == false), "{case}");
        }
    }
}
