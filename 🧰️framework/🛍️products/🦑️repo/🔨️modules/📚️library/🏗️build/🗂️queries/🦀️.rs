//! 🗂️ Native rendering of read-only build catalogue queries.

use serde_json::Value;
use std::io::{self, Write};
use std::sync::LazyLock;

pub(super) use semio_framework_repo_build_query_catalogues::build_arguments;

const LANGUAGE: &str = semio_framework_runtime_language::PROTOCOL;

static LANGUAGE_PROTOCOL: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(LANGUAGE).expect("language protocol"));
static LANGUAGES: LazyLock<Value> = LazyLock::new(|| serde_json::json!(["en", "de"]));

#[path = "pinned_inputs.rs"]
pub(super) mod pinned_inputs;

#[path = "input_glob.rs"]
pub(super) mod input_glob;

#[path = "task_keys.rs"]
pub(super) mod task_keys;

#[path = "task_plan_reply.rs"]
pub(super) mod task_plan_reply;

#[path = "current_plan.rs"]
pub(super) mod current_plan;

/// 📤️ Prints the selected neutral catalogue query before starting the build backend.
pub fn show_fast_build_query(args: &[String]) -> Option<i32> {
    let output = render(args, |name| std::env::var(name).ok(), super::version::system_languages)?;
    Some(match io::stdout().lock().write_all(output.as_bytes()) {
        Ok(()) => 0,
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => 0,
        Err(error) => { eprintln!("{error}"); 1 }
    })
}

/// 📇️ Runs the admitted local current catalogue under the same run record as the prepared fallback.
pub(super) fn current_catalogue(root:&std::path::Path, args:&[String], registry:&Value,
    env:super::version::Environment<'_>, record:&mut Option<super::run_record::Run>,
    query:semio_framework_repo_library_build_graph::public_catalogue::Query<'_>) -> Option<i32> {
    let file=query.file;
    current(root,args,registry,env,record,Some(query),file,None,None)
}

pub(super) fn current_graph(root:&std::path::Path, args:&[String], registry:&Value,
    env:super::version::Environment<'_>, record:&mut Option<super::run_record::Run>,
    request:semio_framework_repo_library_build_graph::projection::current::Request<'_>) -> Option<i32> {
    current(root,args,registry,env,record,None,request.file,request.project,request.task)
}

#[derive(Debug)]
enum PreflightRejection { Authority, WorkerContract, Language, StorageBackend }

impl PreflightRejection {
    fn code(&self) -> &'static str {
        match self {
            Self::Authority => "authority",
            Self::WorkerContract => "worker-contract",
            Self::Language => "language",
            Self::StorageBackend => "storage-backend",
        }
    }
}

fn preflight<L, B>(authority:impl FnOnce()->bool, contract:impl FnOnce()->bool,
    language:impl FnOnce()->Option<L>, backend:impl FnOnce()->Option<B>) -> Result<(L,B),PreflightRejection> {
    if !authority() { return Err(PreflightRejection::Authority); }
    if !contract() { return Err(PreflightRejection::WorkerContract); }
    let language = language().ok_or(PreflightRejection::Language)?;
    let backend = backend().ok_or(PreflightRejection::StorageBackend)?;
    Ok((language,backend))
}

fn current(root:&std::path::Path, args:&[String], registry:&Value,
    env:super::version::Environment<'_>, record:&mut Option<super::run_record::Run>,
    query:Option<semio_framework_repo_library_build_graph::public_catalogue::Query<'_>>, file:Option<&str>, project:Option<&str>, task:Option<&str>) -> Option<i32> {
    use semio_framework_repo_library_build_graph::{projection,public_catalogue};
    use semio_framework_process_stdio::WorkerOutput;
    use super::{script_runtime::{namespace::bounded_file, observe_cancellation}, version};
    const LIVE: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations/📖️documents/📡️worker/🔣️.json";
    record.as_ref()?;
    let signal = observe_cancellation()?;
    let capacity = public_catalogue::CapacityContext::from_environment(env)?;
    let mut served_marker=None;
    let mut read = |interrupt:&dyn Fn()->bool, authority:&dyn Fn()->bool| {
        let contract = || bounded_file(&root.join(LIVE), public_catalogue::CONTRACT.len() as u64)
            .is_some_and(|bytes| bytes==public_catalogue::CONTRACT.as_bytes());
        let admission = preflight(authority, &contract, || {
            let protocol = version::language_protocol(root, registry).ok()?;
            version::language(&protocol, registry["languages"].as_array()?, args, env, version::system_languages).ok()
        }, || public_catalogue::storage_backend(root, env, interrupt));
        if interrupt() { return Some(130); }
        let (language, backend) = match admission { Ok(value) => value, Err(reason) => {
            if query.is_none() && project.is_none() && (task.is_some() || file.is_some()) { return None; }
            let both = ["en","de"].map(|language| public_catalogue::native_refused(language,reason.code()).unwrap_or_default());
            if let Ok(mut output)=WorkerOutput::stderr(interrupt) { let _=writeln!(output,"{} / {}",both[0],both[1]); }
            return Some(1);
        }};
        let budget = machine_state::path(root, [".cache/b"], env);
        let deadline = std::cell::Cell::new(std::time::Instant::now() + public_catalogue::Query::duration());
        let (phase,resource,served) = if task.is_some() {
            ("inputs.native-current.ingress","inputs.native-current.resource","inputs.native-current.ingress-served")
        } else if project.is_some() {
            ("graph.native-current-project.ingress","graph.native-current-project.resource","graph.native-current-project.ingress-served")
        } else if query.is_some() {
            ("graph.native-current-catalogue.ingress","graph.native-current-catalogue.resource","graph.native-current-catalogue.ingress-served")
        } else { ("graph.native-current.ingress","graph.native-current.resource","graph.native-current.ingress-served") };
        let spans = std::cell::RefCell::new(Vec::new());
        let observe = |detail:&str| {
            if let Some(name) = detail.strip_prefix("profile:begin:") {
                spans.borrow_mut().push(semio_framework_repo_profile::enter(&format!("graph.custody.{name}"), None));
            } else if detail.starts_with("profile:end:") {
                spans.borrow_mut().pop();
            } else { semio_framework_repo_profile::mark(resource, Some(detail)); }
        };
        let changed=std::cell::Cell::new(false);
        let current=|| authority() && contract() && public_catalogue::storage_backend(root, env, interrupt)==Some(backend);
        #[cfg(unix)]
        let publish=|name:&str,mut answer:public_catalogue::Catalogue,held:&dyn Fn()->bool| {
                use projection::current::HeadError;
                if answer.notices(language, super::session_store::now()).is_none() { return Err(HeadError::Corrupt); }
                if !answer.document.ends_with('\n') { answer.document.push('\n'); }
                let progress=|detail:&str| {
                    observe(detail);
                    if let Some(message)=projection::current::report_wait_notice(detail,language) {
                        let _=WorkerOutput::stderr(interrupt).and_then(|mut output|writeln!(output,"{message}"));
                    }
                };
                let path=projection::current::publish_existing_report_guarded(root,&budget,backend,name,answer.document.as_bytes(),
                    deadline.get(),interrupt,&progress,&|| current()&&held()).map_err(|error| {
                        changed.set(error.changed);
                        HeadError::Changed
                    })?;
                changed.set(true);
                answer.document=path.into_os_string().into_string().map_err(|_|HeadError::Unsupported)?;
                Ok(answer)
        };
        #[cfg(unix)]
        let publication_for=||file.map(|name| {
            let publish=&publish;
            Box::new(move |answer,held:&dyn Fn()->bool|publish(name,answer,held)) as public_catalogue::ReportConsumer<'_>
        });
        #[cfg(not(unix))]
        let publication_for=||None::<public_catalogue::ReportConsumer<'_>>;
        let publication=publication_for();
        let native_query=query.as_ref().filter(|query|query.file.is_none()).map(|query|(matches!(query.subject,public_catalogue::Subject::Targets),query.json));
        let attempt = |publication| semio_framework_repo_profile::phase(phase,None,|| match (query.as_ref(),project) {
            _ if task.is_some() => projection::current::read_task_inputs(root,&budget,backend,task.unwrap_or_default(),deadline.get(),interrupt,&observe),
            (Some(query),_) => public_catalogue::read(root, &budget, backend, query.subject, query.json, deadline.get(), interrupt, &observe,publication),
            (None,Some(name)) => projection::current::read_project(root,&budget,backend,name,file.is_some(),deadline.get(),interrupt,&observe,publication),
            (None,None) => projection::current::read(root, &budget, backend, file.is_some(), deadline.get(), interrupt, &observe,publication),
        });
        let sole_reader = query.is_some() || project.is_some() || (task.is_none() && file.is_none());
        let decline = |reason:&str| {
            semio_framework_repo_profile::mark("graph.native-current.declined",Some(reason));
            let message = if sole_reader { public_catalogue::native_refused(language,reason) } else { public_catalogue::native_declined(language,reason) };
            if let Some(message)=message {
                if let Ok(mut output)=WorkerOutput::stderr(interrupt) { let _=writeln!(output,"{message}"); }
            }
            if sole_reader { Some(1) } else { task.map(|_| 1) }
        };
        let repeatable = publication.is_none();
        let mut projected = attempt(publication);
        for _ in 0..2 {
            if repeatable && matches!(projected, Err(projection::current::HeadError::Changed | projection::current::HeadError::Incomplete))
                && !interrupt() && std::time::Instant::now() < deadline.get() {
                semio_framework_repo_profile::mark("graph.native-current.retry", Some(&format!("{:?}", projected.as_ref().err())));
                projected = attempt(None);
            }
        }
        if matches!(projected, Err(projection::current::HeadError::Unsupported)) && !changed.get() && !interrupt()
            && public_catalogue::unsupported_reason_is("stale-for-output") {
            semio_framework_repo_profile::mark("graph.native-current.reseal", None);
            let sealed = {
                let _seal = semio_framework_repo_profile::enter("graph.native-fresh.seal", None);
                std::env::current_exe().map_err(|error| { eprintln!("{error}"); 1 }).and_then(|executable| super::script_runtime::native_graph::with_seal(root, &executable, args, registry, env, &signal, |_, _| Ok(())))
            };
            match sealed {
                Ok(_) => {
                    deadline.set(std::time::Instant::now() + public_catalogue::Query::duration());
                    projected = attempt(publication_for());
                }
                Err(code) => return Some(code),
            }
        }
        let result = if interrupt() { Err(130) } else {
            let answer=match projected {
                Ok(answer)=>answer,
                Err(_) if changed.get()=>return Some(1),
                Err(projection::current::HeadError::NoLocalGeneration)=>{
                    let native=native_query.and_then(|(targets,json)|{
                        let names=semio_framework_repo_graph_producer::catalogue_names(root,if targets{"targets"}else{"projects"})?;
                        Some(if json{serde_json::to_string_pretty(&names).ok()?}else{names.join("\n")}+"\n")
                    });
                    if let Some(text)=native {
                        if interrupt() { return Some(130); }
                        let written=WorkerOutput::stdout(interrupt).and_then(|mut output|output.write_all(text.as_bytes()));
                        if let Some(record)=record { record.copy(text.as_bytes()); }
                        return Some(if written.is_ok(){0}else{1});
                    }
                    let message=public_catalogue::never_sealed(language,project)?+"\n";
                    if interrupt() { return Some(130); }
                    if let Ok(mut output)=WorkerOutput::stderr(interrupt) { let _=output.write_all(message.as_bytes()); }
                    if let Some(record)=record { record.copy(message.as_bytes()); }
                    return Some(1);
                }
                Err(projection::current::HeadError::Cancelled) if !interrupt() && std::time::Instant::now() >= deadline.get() => return decline("DeadlineExceeded"),
                Err(projection::current::HeadError::Unsupported)=>return decline(&public_catalogue::unsupported_reason(language,&public_catalogue::take_unsupported_reason())),
                Err(error)=>return decline(&format!("{error:?}")),
            };
            let still_current=current();
            if interrupt() { return Some(130); }
            if !still_current { return if changed.get(){Some(1)}else{decline("Changed")}; }
            let notices = answer.notices(language, super::session_store::now());
            if interrupt() { return Some(130); }
            let Some(notices)=notices else { return if changed.get(){Some(1)}else{decline("Unsupported")}; };
            let mut bytes=answer.document.into_bytes();
            if !bytes.ends_with(b"\n") { bytes.push(b'\n'); }
            let mut diagnostic = if notices.is_empty() { None } else { WorkerOutput::stderr(interrupt).ok() };
            for notice in notices {
                if interrupt() { break; }
                let notice = notice + "\n";
                if let Some(output) = &mut diagnostic {
                    if output.write_all(notice.as_bytes()).is_err() && interrupt() { break; }
                }
                if let Some(record) = record { record.copy(notice.as_bytes()); }
            }
            if interrupt() { Err(130) } else {
                let written = WorkerOutput::stdout(interrupt).and_then(|mut output| {
                    for chunk in bytes.chunks(32 * 1024) {
                        if interrupt() { return Err(io::ErrorKind::Interrupted.into()); }
                        output.write_all(chunk)?;
                        if let Some(record) = record { record.copy(chunk); }
                    }
                    Ok(())
                });
                match written { Ok(()) => Ok(()), Err(_) if interrupt() => Err(130), Err(_) => Err(1) }
            }
        };
        let code = result.err().unwrap_or(0);
        served_marker=Some(served);
        Some(code)
    };
    let code=match capacity {
        public_catalogue::CapacityContext::Direct=>read(&signal,&||true)?,
        public_catalogue::CapacityContext::Borrowed{grant,plan}=>{
            use semio_framework_capacity_run_admission::ScopedOutcome;
            let entered=std::cell::Cell::new(false);
            let held=super::capacity_observation::inherited_graph_read(root,env,&grant,&plan,&signal,|stop,current|{
                entered.set(true);
                semio_framework_repo_profile::mark("graph.native-current.borrowed",None);
                read(stop,current)
            });
            match held {
                Some(Ok(ScopedOutcome::Completed(code)))=>code?,
                Some(Ok(ScopedOutcome::Stopped(code)))=>code,
                _ if signal()=>130,
                _ if entered.get()=>1,
                _=>return None,
            }
        }
    };
    if code==0 {
        if let Some(marker)=served_marker { semio_framework_repo_profile::mark(marker,None); }
    }
    if let Some(run)=record.take(){run.finish(code);}
    Some(code)
}

include!(concat!(env!("OUT_DIR"), "/scenario-options.rs"));

const PUBLISHED: semio_framework_repo_build_query_catalogues::Published =
    semio_framework_repo_build_query_catalogues::Published {
        routes: include_str!(concat!(env!("OUT_DIR"), "/build-routes.json")),
        phases: PHASES,
        maximum_sessions: MAX_SESSIONS,
        scenario: scenario_document,
    };

fn render(argv: &[String], env: impl Fn(&str) -> Option<String>, system: impl FnOnce() -> Vec<String>) -> Option<String> {
    let language=|| super::version::language(&LANGUAGE_PROTOCOL, LANGUAGES.as_array()?, argv, &env, system).ok();
    semio_framework_repo_build_query_catalogues::render(argv,&env,language,&PUBLISHED)
}

fn scenario_document(operation:&str, language:&str, json:bool) -> Option<&'static str> {
    Some(match (operation, language) {
        ("concurrency", _) if json => include_str!(concat!(env!("OUT_DIR"), "/concurrency-list.json")),
        ("incremental", "en") if json => include_str!(concat!(env!("OUT_DIR"), "/incremental-list-en.json")),
        ("incremental", "de") if json => include_str!(concat!(env!("OUT_DIR"), "/incremental-list-de.json")),
        ("incremental", "en") => include_str!(concat!(env!("OUT_DIR"), "/incremental-list-en.txt")),
        ("incremental", "de") => include_str!(concat!(env!("OUT_DIR"), "/incremental-list-de.txt")),
        ("concurrency", "en") => include_str!(concat!(env!("OUT_DIR"), "/concurrency-list-en.txt")),
        ("concurrency", "de") => include_str!(concat!(env!("OUT_DIR"), "/concurrency-list-de.txt")),
        _ => return None,
    })
}

#[cfg(test)]
#[test]
fn native_preflight_matches_neutral_cases() {
    let rows: Value = serde_json::from_str(include_str!("🧪️tests/preflight.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let checks = row["checks"].as_array().unwrap();
        let result = preflight(|| checks[0] == true, || checks[1] == true,
            || checks[2].as_bool().unwrap().then_some(()), || checks[3].as_bool().unwrap().then_some(()));
        assert_eq!(result.err().as_ref().map(PreflightRejection::code), row["reason"].as_str());
    }
}

#[cfg(test)]
#[test]
fn native_query_output_matches_typescript_and_keeps_other_requests_on_their_existing_route() {
    let vectors: Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let read = |row: &Value| {
        let args = serde_json::from_value::<Vec<String>>(row["args"].clone()).unwrap();
        render(&args, |name| row["env"][name].as_str().map(str::to_string), || row["system"].as_array().into_iter().flatten().map(|locale| locale.as_str().unwrap().to_owned()).collect())
    };
    for row in vectors["render"].as_array().unwrap() {
        let output = read(row).expect("native query");
        assert_eq!(semio_framework_repo_mcp::sha256_hex(output.as_bytes()), row["sha256"].as_str().unwrap(), "{}", row["id"]);
    }
    for row in vectors["handoff"].as_array().unwrap() {
        assert!(read(row).is_none(), "{}", row["args"]);
    }
}
