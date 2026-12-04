use crate::repo_cli::{machine_state, run_record::Run, script_runtime::{namespace::bounded_file, observe_cancellation}, version};
use semio_framework_process_stdio::WorkerOutput;
use semio_framework_repo_library_build_graph::{pinned_snapshot, public_catalogue, TaskInputSelection};
use serde_json::Value;
use std::io::{self, Write};
use std::path::Path;
use std::time::Instant;

const CONTRACT: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/⌨️command/ingress.json";

/// 📌️ Completes the registered pinned Inputs request through the admitted Run before selecting a script runtime.
pub(crate) fn serve(root: &Path, args: &[String], registry: &Value, env: version::Environment<'_>, run: &mut Option<Run>, request: pinned_snapshot::Request<'_>) -> Option<i32> {
    let task = TaskInputSelection::parse(request.target)?;
    run.as_ref()?;
    let protocol = version::language_protocol(root, registry).ok()?;
    version::language(&protocol, registry["languages"].as_array()?, args, env, version::system_languages).ok()?;
    let stop = observe_cancellation()?;
    let outcome = (|| {
        let contract = || bounded_file(&root.join(CONTRACT), pinned_snapshot::INGRESS.len() as u64)
            .is_some_and(|bytes| bytes == pinned_snapshot::INGRESS.as_bytes());
        if stop() || !contract() { return None; }
        let backend = public_catalogue::storage_backend(root, env, &stop)?;
        let budget = machine_state::path(root, [".cache/b"], env);
        let progress = |detail: &str| semio_framework_repo_profile::mark("inputs.native-ingress.resource", Some(detail));
        let projected = semio_framework_repo_profile::phase("inputs.native-ingress", None, || {
            pinned_snapshot::read(&budget, backend, &request.path, &request.digest, TaskInputSelection::maximum_bytes(),
                Instant::now() + public_catalogue::Query::duration(), &stop, &progress,
                |files, cancelled| task.project(&request.digest, files, cancelled))
        });
        if matches!(projected, Err(130)) { return Some((130, None)); }
        let response = projected.ok()?;
        if response.len() as u64 >= TaskInputSelection::maximum_output_bytes()
            || !contract() || public_catalogue::storage_backend(root, env, &stop) != Some(backend)
        { return None; }
        let response: Value = serde_json::from_slice(&response).ok()?;
        let (text, refused) = match (response["document"].as_str(), response["reason"].as_str()) {
            (Some(document), None) => (format!("{document}\n"), false),
            (None, Some(reason)) => (format!("error: {reason}\n"), true),
            _ => return None,
        };
        let result = emit(text.as_bytes(), refused, run, &stop);
        Some(match result {
            Ok(()) if refused => (1, Some("inputs.native-ingress.refused")),
            Ok(()) => (0, Some("inputs.native-ingress.served")),
            Err(_) => (1, None),
        })
    })();
    let (code, marker) = if stop() { (130, None) } else { outcome? };
    if let Some(marker) = marker { semio_framework_repo_profile::mark(marker, None); }
    if let Some(record) = run.take() { record.finish(code); }
    Some(code)
}

fn emit(text:&[u8], refused:bool, run:&mut Option<Run>, stop:&dyn Fn()->bool) -> io::Result<()> {
    let mut stream = if refused { WorkerOutput::stderr(stop)? } else { WorkerOutput::stdout(stop)? };
    for chunk in text.chunks(32 * 1024) {
        if stop() { return Err(io::ErrorKind::Interrupted.into()); }
        stream.write_all(chunk)?;
        if let Some(record) = run { record.copy(chunk); }
    }
    Ok(())
}

pub(crate) fn pinned_plan_request(args:&[String], env:version::Environment<'_>) -> Option<(std::path::PathBuf,String,semio_framework_repo_library_build_graph::run_many_request::pinned_plan::Plan)> {
    use semio_framework_repo_library_build_graph::{registered_default_tool, run_many_request::pinned_plan::Plan};
    if !args.iter().take_while(|word| *word != "--").any(|word| matches!(word.as_str(), "run-many" | "affected" | "run"))
        || env("SEMIO_BUILD_PARALLEL").is_some() || env("SEMIO_OFFLOAD").is_some()
    { return None; }
    let (path, digest) = pinned_snapshot::coordinates(env)?;
    let mut tool = env("SEMIO_BUILD_TOOL").unwrap_or_else(|| registered_default_tool().into());
    let mut policy = env("SEMIO_BUILD_GRAPH_POLICY");
    let mut workers = env("SEMIO_BUILD_WORKERS");
    let mut task = Vec::new();
    let mut words = args.iter().map(String::as_str);
    while let Some(word) = words.next() {
        if word == "--" { task.push(word); task.extend(words); break; }
        let (flag,value) = word.split_once('=').map_or((word,None), |(key,value)|(key,Some(value)));
        let destination = match flag {
            "--tool" => Some(&mut tool),
            "--graph-policy" => Some(policy.get_or_insert_with(String::new)),
            "--workers" => Some(workers.get_or_insert_with(String::new)),
            "--lang" => None,
            _ => { task.push(word); continue; }
        };
        let value = value.or_else(|| words.next()).filter(|value| !value.is_empty() && !value.starts_with('-'))?;
        if let Some(destination) = destination { *destination = value.to_owned(); }
    }
    if tool != "semio" || policy.as_deref().is_some_and(|policy| policy != "current")
        || workers.as_deref().is_some_and(|workers| !matches!(workers, "" | "on" | "off"))
    { return None; }
    let stop = observe_cancellation()?;
    let plan = Plan::parse(&task, env("SEMIO_BUILD_MODE").as_deref(), &stop).ok()??;
    Some((path,digest,plan))
}

pub(crate) fn serve_plan(
    root:&Path, args:&[String], registry:&Value, env:version::Environment<'_>, run:&mut Option<Run>,
    (path,digest,mut plan):(std::path::PathBuf,String,semio_framework_repo_library_build_graph::run_many_request::pinned_plan::Plan),
) -> Option<i32> {
    use semio_framework_repo_library_build_graph::{pinned_dry_run, projection, run_many_request::{self, pinned_plan}};
    const BASE: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
    let phase = format!("{}.native-ingress",plan.operation);
    let unavailable = format!("{phase}.unavailable");
    let resources = format!("{phase}.resource");
    let decline = |reason| semio_framework_repo_profile::mark(&unavailable, Some(reason));
    if run.is_none() { decline("run-record"); return None; }
    let protocol = version::language_protocol(root, registry).ok()?;
    let language = version::language(&protocol, registry["languages"].as_array()?, args, env, version::system_languages).ok()?;
    let stop = observe_cancellation()?;
    let agrees = |path:&Path, contract:&str| bounded_file(path, contract.len() as u64)
        .is_some_and(|bytes| bytes == contract.as_bytes());
    let contracts = || agrees(&root.join(CONTRACT), pinned_snapshot::INGRESS)
        && agrees(&root.join(BASE).join("🧭️selection/🏃️run-many/🧬️schema/🔣️.json"), run_many_request::SCHEMA)
        && agrees(&root.join(BASE).join("🧬️schema/🚪️admission.json"), pinned_plan::ADMISSION);
    #[cfg(not(unix))]
    if plan.report.is_some() { return None; }
    #[cfg(not(unix))]
    let _ = language;
    let response = (|| {
        if stop() { return None; }
        if !contracts() { decline("source-contract"); return None; }
        let backend = public_catalogue::storage_backend(root, env, &stop)
            .or_else(|| { decline("storage-backend"); None })?;
        let budget = machine_state::path(root, [".cache/b"], env);
        if let Some(git) = &plan.git {
            plan.request["selection"]["files"] = capture_changes(root,git,env,&stop)?;
        }
        let deadline = Instant::now()+public_catalogue::Query::duration();
        let observation = if let Some(single) = &plan.single {
            let observed = pinned_snapshot::RunMode::observe(root,&single.project,&single.target,pinned_plan::maximum_manifest_bytes(),&stop)?;
            let mode = single.mode(observed.fixed,observed.default)?;
            plan.request["authority"] = Value::String(mode.into());
            plan.request["selection"]["mode"] = Value::String(mode.into());
            Some(observed)
        } else { None };
        let progress = |detail:&str| semio_framework_repo_profile::mark(&resources, Some(detail));
        let result = semio_framework_repo_profile::phase(&phase, None, || {
            pinned_snapshot::read(&budget, backend, &path, &digest, TaskInputSelection::maximum_bytes(),
                deadline, &stop, &progress,
                |files,cancelled| pinned_dry_run(&digest,&plan.admission,plan.request,files,cancelled))
        }).ok()?;
        if stop() || !contracts() || public_catalogue::storage_backend(root,env,&stop) != Some(backend)
            || observation.is_some_and(|observed| !observed.recheck(root,&stop))
        { return None; }
        let limit = TaskInputSelection::maximum_output_bytes() as usize;
        if result.len() >= limit { return None; }
        let raw: &serde_json::value::RawValue = serde_json::from_str(&result).ok()?;
        let mut document = projection::write_project(raw,limit-1,&stop).ok()?;
        document.push('\n');
        #[cfg(unix)]
        if let Some(report) = plan.report.as_deref() {
            let report_progress = |detail:&str| {
                progress(detail);
                if let Some(notice) = projection::current::report_wait_notice(detail, language) {
                    let _ = WorkerOutput::stderr(&stop).and_then(|mut output| writeln!(output,"{notice}"));
                }
            };
            match projection::current::publish_existing_report(root,&budget,backend,report,document.as_bytes(),deadline,&stop,&report_progress) {
                Ok(path) => return Some(Ok(format!("{}\n",path.display()))),
                Err(error) if !error.changed && !stop() => return None,
                Err(_) => return Some(Err(1)),
            }
        }
        Some(Ok(document))
    })();
    let code = if stop() { 130 } else {
        let response = match response? {
            Ok(document) => document,
            Err(status) => {
                if let Some(record) = run.take() { record.finish(status); }
                return Some(status);
            }
        };
        let output = emit(response.as_bytes(),false,run,&stop);
        if stop() { 130 } else if output.is_ok() { 0 } else { 1 }
    };
    if code == 0 { semio_framework_repo_profile::mark(&format!("{phase}.served"),None); }
    if let Some(record) = run.take() { record.finish(code); }
    Some(code)
}

fn capture_changes(root:&Path, query:&semio_framework_repo_library_build_graph::run_many_request::pinned_plan::GitObservation,
    env:version::Environment<'_>, stop:&(dyn Fn()->bool+Sync)) -> Option<Value> {
    use crate::repo_cli::owned_child::capture_output_scoped;
    use std::{collections::BTreeSet,time::Duration};
    if env("GIT_WORK_TREE").is_some_and(|tree| Path::new(&tree) != root)
        || ["GIT_DIR","GIT_COMMON_DIR","GIT_INDEX_FILE","GIT_OBJECT_DIRECTORY"].into_iter().any(|key| env(key).is_some_and(|value| {
            let path=Path::new(&value);
            !path.is_absolute() || !path.canonicalize().is_ok_and(|physical|physical.starts_with(root))
        }))
        || env("GIT_ALTERNATE_OBJECT_DIRECTORIES").is_some()
    { return None; }
    let deadline = Instant::now()+Duration::from_millis(query.maximum_milliseconds);
    let mut remaining = query.maximum_bytes;
    let mut paths = Vec::new();
    let mut seen = BTreeSet::new();
    for words in &query.commands {
        if stop() || Instant::now() >= deadline { return None; }
        let mut command = semio_framework_repo_workspace::spawn_command(query.executable);
        if !Path::new(command.get_program()).is_absolute() { return None; }
        command.current_dir(root).args(words).envs(query.environment.iter().copied());
        let operation = words.get(2).map(String::as_str);
        semio_framework_repo_profile::mark("affected.native-git.capture",operation);
        let mut next = Instant::now()+Duration::from_secs(1);
        let result = capture_output_scoped(command,deadline.saturating_duration_since(Instant::now()),remaining,Some(stop),||{
            if Instant::now() >= next {
                semio_framework_repo_profile::mark("affected.native-git.wait",operation);
                next += Duration::from_secs(1);
            }
        }).ok()?;
        if result.exit != Some(0) || result.overflow || result.interruption.is_some()
            || !result.stderr.is_empty() || result.stdout.last().is_some_and(|byte|*byte != 0)
        { return None; }
        remaining = remaining.checked_sub(result.stdout.len())?;
        for path in std::str::from_utf8(&result.stdout).ok()?.split_terminator('\0') {
            if stop() || Instant::now() >= deadline || path.is_empty() { return None; }
            if seen.insert(path.to_owned()) {
                if paths.len() >= query.maximum_paths { return None; }
                paths.push(path.to_owned());
            }
        }
    }
    semio_framework_repo_profile::mark("affected.native-git.served",None);
    Some(serde_json::json!(paths))
}
