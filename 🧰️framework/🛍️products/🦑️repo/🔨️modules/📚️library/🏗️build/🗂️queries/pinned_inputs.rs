use crate::repo_cli::{run_record::Run, script_runtime::{namespace::bounded_file, observe_cancellation}, version};
use semio_framework_process_stdio::WorkerOutput;
use semio_framework_repo_graph_pinned_snapshot as pinned_snapshot;
use semio_framework_repo_library_build_graph::{public_catalogue, TaskInputSelection};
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

/// 🗂️ Answers the registered pinned Graph query before resolving a script runtime.
pub(crate) fn serve_catalogue(root:&Path,args:&[String],registry:&Value,env:version::Environment<'_>,run:&mut Option<Run>,
    (path,digest,query):(std::path::PathBuf,String,public_catalogue::PinnedQuery<'_>)) -> Option<i32> {
    use public_catalogue::{PinnedQuery,Subject};
    use semio_framework_repo_library_build_graph::{pinned_catalogue::{self,Document,View},projection::{catalogue_names,write_project}};
    const GRAPH:&str="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations/📖️documents/📡️worker/🔣️.json";
    const ADMISSION:&str="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧬️schema/🚪️admission.json";
    const STORE:&str="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph";
    run.as_ref()?;
    let stop=observe_cancellation()?;
    let report=query.file();
    let (phase,resources,served)=if report.is_some() {
        ("graph.native-pinned-report.ingress","graph.native-pinned-report.resource","graph.native-pinned-report.ingress-served")
    } else { match query {
        PinnedQuery::Project {..} => ("graph.native-pinned-project.ingress","graph.native-pinned-project.resource","graph.native-pinned-project.ingress-served"),
        PinnedQuery::Graph(_) => ("graph.native-pinned.ingress","graph.native-pinned.resource","graph.native-pinned.ingress-served"),
        PinnedQuery::Catalogue(_) => ("graph.native-pinned-catalogue.ingress","graph.native-pinned-catalogue.resource","graph.native-pinned-catalogue.ingress-served"),
    }};
    let changed=std::cell::Cell::new(false);
    let response=(|| {
        let same=|path:&Path,source:&str| bounded_file(path,source.len() as u64).is_some_and(|bytes|bytes==source.as_bytes());
        let contracts=|| same(&root.join(GRAPH),public_catalogue::CONTRACT)
            && same(&root.join(CONTRACT),pinned_snapshot::INGRESS)
            && same(&root.join(STORE).join("🔣️policy.json"),pinned_catalogue::RECORD_POLICY)
            && same(&root.join(STORE).join("📇️records/🧬️schema/🔣️manifest.json"),pinned_catalogue::MANIFEST_SCHEMA)
            && (!matches!(query,PinnedQuery::Project {..}) || same(&root.join(ADMISSION),public_catalogue::ADMISSION));
        if stop() || !contracts() { return None; }
        let protocol=version::language_protocol(root,registry).ok()?;
        let language=version::language(&protocol,registry["languages"].as_array()?,args,env,version::system_languages).ok()?;
        let backend=public_catalogue::storage_backend(root,env,&stop)?;
        let budget=machine_state::path(root,[".cache/b"],env);
        let whole=matches!(query,PinnedQuery::Graph(_));
        let maximum=if whole { public_catalogue::Query::maximum_output_bytes() } else { TaskInputSelection::maximum_output_bytes() };
        let maximum_input=if whole { maximum.saturating_mul(2) } else { TaskInputSelection::maximum_bytes() };
        let (view,owner,json)=match &query {
            PinnedQuery::Catalogue(query) => {
                let view=match query.subject { Subject::Targets=>View::Targets, Subject::Projects=>View::Projects };
                (view,None,query.json)
            }
            PinnedQuery::Project {name,..} => (View::Project(name),Some(public_catalogue::project_owner(root,name,&stop)?),true),
            PinnedQuery::Graph(_) => (View::Graph(maximum as usize),None,true),
        };
        let selection=query.selection();
        let progress=|detail:&str| semio_framework_repo_profile::mark(resources,Some(detail));
        let deadline=Instant::now()+public_catalogue::Query::duration();
        let recheck=|| contracts() && public_catalogue::storage_backend(root,env,&stop)==Some(backend)
            && owner.as_ref().is_none_or(|registry|registry.recheck(&stop).is_ok());
        semio_framework_repo_profile::phase(phase,None,||
            pinned_snapshot::read(&budget,backend,&path,&digest,maximum_input,deadline,&stop,&progress,
                |read,cancelled| {
                    let answer=pinned_catalogue::project(&digest,&selection,view,read,cancelled)?;
                    let (notices,output)=(|| {
                        let mut output=match answer.document {
                            Document::Names(names) => {
                                let sorted=catalogue_names(names.iter().map(String::as_str),cancelled)?;
                                if json { serde_json::to_string_pretty(&sorted).ok()? } else { sorted.join("\n") }
                            }
                            Document::Json(bytes) => {
                                let raw:&serde_json::value::RawValue=serde_json::from_slice(&bytes).ok()?;
                                write_project(raw,maximum as usize-1,cancelled).ok()?
                            }
                        };
                        let mut notices=public_catalogue::withheld_notices(&answer.unavailable,language)?.join("\n");
                        if !notices.is_empty() { notices.push('\n'); }
                        output.push('\n');
                        ((output.len().saturating_add(notices.len()) as u64)<maximum && !cancelled() && recheck()).then_some((notices,output))
                    })().ok_or(75)?;
                    #[cfg(not(unix))]
                    if report.is_some() { return Err(75); }
                    #[cfg(unix)]
                    let output=if let Some(name)=report {
                        use semio_framework_repo_library_build_graph::projection::current;
                        let manifest=format!("snapshots/{digest}.json");
                        let authorized=|| recheck() && read(&manifest,maximum_input).is_ok_and(|bytes|
                            semio_framework_hash::sha256_hex(&bytes)==digest);
                        let publication=|detail:&str| {
                            progress(detail);
                            if let Some(message)=current::report_wait_notice(detail,language) {
                                let _=WorkerOutput::stderr(cancelled).and_then(|mut output|writeln!(output,"{message}"));
                            }
                        };
                        let published=current::publish_existing_report_guarded(root,&budget,backend,name,output.as_bytes(),deadline,cancelled,&publication,&authorized)
                            .map_err(|error| {
                                changed.set(error.changed);
                                if error.changed { 1 } else { 75 }
                            })?;
                        changed.set(true);
                        format!("{}\n",published.to_str().ok_or(1)?)
                    } else { output };
                    Ok((notices,output))
                })).ok()
    })();
    let code=if stop() { 130 } else if response.is_none() && changed.get() { 1 } else {
        let (notices,output)=response?;
        let written=(notices.is_empty()||emit(notices.as_bytes(),true,run,&stop).is_ok())
            && emit(output.as_bytes(),false,run,&stop).is_ok();
        if stop() { 130 } else if written { 0 } else { 1 }
    };
    if code==0 { semio_framework_repo_profile::mark(served,None); }
    if let Some(record)=run.take() { record.finish(code); }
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
    use semio_framework_repo_library_build_graph::run_many_request::pinned_plan::Plan;
    let (path, digest) = pinned_snapshot::coordinates(env)?;
    let (task, policy) = task_words(args, env)?;
    if policy.as_deref().is_some_and(|policy| policy != "current") { return None; }
    let stop = observe_cancellation()?;
    let plan = Plan::parse(&task, env("SEMIO_BUILD_MODE").as_deref(), &stop).ok()??;
    Some((path,digest,plan))
}

/// 🧭️ The operation words of a plan invocation without the Repo-level options, and its graph policy; `None` when the tool, workers or environment keep the invocation on the full door.
pub(crate) fn task_words<'a>(args:&'a [String], env:version::Environment<'_>) -> Option<(Vec<&'a str>,Option<String>)> {
    plan_words(args, env).filter(|(_,_,tool)| tool == "semio").map(|(task,policy,_)| (task,policy))
}

/// 🧭️ The operation words, graph policy and selected build tool of a plan invocation: planning reads the sealed generation and is the same under every tool, so only a tool or worker value outside the registry keeps the invocation on the full door.
pub(crate) fn plan_words<'a>(args:&'a [String], env:version::Environment<'_>) -> Option<(Vec<&'a str>,Option<String>,String)> {
    use semio_framework_repo_library_build_graph::registered_default_tool;
    if !args.iter().take_while(|word| *word != "--").any(|word| matches!(word.as_str(), "run-many" | "affected" | "run"))
        || env("SEMIO_BUILD_PARALLEL").is_some() || env("SEMIO_OFFLOAD").is_some()
    { return None; }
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
            "--language" => None,
            _ => { task.push(word); continue; }
        };
        let value = value.or_else(|| words.next()).filter(|value| !value.is_empty() && !value.starts_with('-'))?;
        if let Some(destination) = destination { *destination = value.to_owned(); }
    }
    if !matches!(tool.as_str(), "nx" | "bazel" | "semio") || workers.as_deref().is_some_and(|workers| !matches!(workers, "" | "on" | "off")) { return None; }
    Some((task, policy, tool))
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
