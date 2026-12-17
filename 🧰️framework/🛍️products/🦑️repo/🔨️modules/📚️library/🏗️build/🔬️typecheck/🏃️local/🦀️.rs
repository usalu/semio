//! 🏃️ Owns the admitted local TypeScript check using bounded workspace services.

use super::{configuration as layout, declarations, planner::{self, Refusal}, policy, text};
use semio_framework_repo_cli_launcher_context as version;
use semio_framework_repo_launcher_workspaces as namespace;
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use semio_framework_repo_typecheck_observations as generated;
use serde_json::{json, Value};
use std::cell::Cell;
use std::collections::HashSet;
use std::ffi::OsString;
use std::fs::{self, OpenOptions};
use std::io::{self, BufRead, Read, Write};
use std::path::Path;
use std::process::Command;
use std::sync::LazyLock;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const SCHEMA: &str = include_str!("🔣️.json");
static CONTRACT: LazyLock<Value> = LazyLock::new(|| {
    let mut contract: Value = serde_json::from_str(SCHEMA).expect("local typecheck contract");
    let generated: Value = serde_json::from_str(generated::SCHEMA).expect("generated source observations");
    contract["definitions"].as_object_mut().unwrap().extend(generated["definitions"].as_object().unwrap().clone());
    contract
});

fn port() -> &'static Value { &CONTRACT["definitions"]["Port"]["const"] }

/// 🎟️ Binds the workflow port to this exact public launcher.
pub fn configure(command: &mut Command, executable: &Path) {
    command.env(port()["environment"].as_str().unwrap(), executable);
}

fn read(input: &mut impl BufRead, definition: &str) -> io::Result<Value> {
    let maximum = port()["maximumFrameBytes"].as_u64().unwrap();
    let mut buffer = String::new();
    let count = input.take(maximum + 1).read_line(&mut buffer)?;
    if count == 0 || count as u64 > maximum || !buffer.ends_with('\n') {
        return Err(io::Error::other("Complete bounded typecheck frame required"));
    }
    let schema = json!({"$ref":format!("#/definitions/{definition}"),"definitions":CONTRACT["definitions"]});
    let validator = OwnedJsonSchemaValidator::compile(&schema.to_string()).map_err(io::Error::other)?;
    validator.validate_json(&buffer).map_err(|error| io::Error::other(error.to_string()))?;
    serde_json::from_str(&buffer).map_err(io::Error::other)
}

/// ⏳️ Active planning work against waiting: the budget counts the CPU time of this thread (starved or blocked time is no work); without a thread CPU clock it counts wall time minus service time. Vectors: `🧪️tests/active-budget.json`, shared with the TypeScript test.
fn local_budget(wall: Duration, service: Duration, cpu: Option<Duration>, limit: Duration) -> (Duration, Duration, bool) {
    let (active, waiting) = match cpu {
        Some(cpu) => (cpu, wall.saturating_sub(service).saturating_sub(cpu)),
        None => (wall.saturating_sub(service), Duration::ZERO),
    };
    (active, waiting, active >= limit)
}

struct Channel<'a, I, O> { input: I, output: O, service_time: &'a Cell<Duration> }

impl<I: BufRead, O: Write> Channel<'_, I, O> {
    fn send(&mut self, value: &Value) -> io::Result<()> {
        serde_json::to_writer(&mut self.output, value).map_err(io::Error::other)?;
        self.output.write_all(b"\n")?;
        self.output.flush()
    }

    fn call(&mut self, request: Value, response: &str) -> io::Result<Value> {
        self.send(&request)?;
        let started = Instant::now();
        let result = read(&mut self.input, response);
        self.service_time.set(self.service_time.get() + started.elapsed());
        let result = result?;
        if let Some(error) = result["error"].as_str() { return Err(io::Error::other(error.to_owned())); }
        Ok(result)
    }

    fn notice(&mut self, line: String) -> io::Result<()> {
        self.send(&json!({"version":1,"kind":"notice","line":line}))
    }
}

fn strings(value: &Value) -> impl Iterator<Item = &str> {
    value.as_array().into_iter().flatten().filter_map(Value::as_str)
}

fn cut(text: &str, maximum: usize) -> String {
    let last = text.char_indices().scan(0, |used, (offset, ch)| {
        *used += ch.len_utf16();
        Some((offset, *used))
    }).find(|(_, used)| *used > maximum);
    text[..last.map_or(text.len(), |(offset, _)| offset)].to_owned()
}

fn lexical_relative(root: &Path, path: &Path) -> String {
    let mut root = root.components().peekable();
    let mut path = path.components().peekable();
    while root.peek().is_some() && root.peek() == path.peek() { root.next(); path.next(); }
    let result = root.map(|_| std::ffi::OsStr::new("..")).chain(path.map(|p| p.as_os_str())).collect::<std::path::PathBuf>();
    planner::slash(&result)
}

pub(super) fn diagnostics(output: &str, root: &Path, checked: &HashSet<&str>, maximum: usize) -> Vec<Value> {
    let mut rows: Vec<Value> = Vec::new();
    for line in output.lines() {
        let diagnostic = (|| {
            let (prefix, tail) = if let Some(tail) = line.strip_prefix("error TS") { ("", tail) }
                else { line.split_once("): error TS")? };
            let (code, message) = tail.split_once(": ")?;
            if code.is_empty() || !code.bytes().all(|byte| byte.is_ascii_digit()) { return None; }
            let (file, row, column) = if prefix.is_empty() { (String::new(),0u64,0u64) }
                else {
                    let (file, position) = prefix.rsplit_once('(')?;
                    let (row, column) = position.split_once(',')?;
                    let path = Path::new(file);
                    let file = if path.is_absolute() { lexical_relative(root,path) } else { planner::slash(path) };
                    (file,row.parse().ok()?,column.parse().ok()?)
                };
            Some(json!({"checked":file.is_empty() || checked.contains(file.as_str()),"file":file,"line":row,
                "column":column,"code":format!("TS{code}"),"message":cut(message,maximum)}))
        })();
        if let Some(row) = diagnostic { rows.push(row); }
        else if line.starts_with(char::is_whitespace) && !line.trim().is_empty() {
            if let Some(row) = rows.last_mut() {
                let message = row["message"].as_str().unwrap_or_default();
                row["message"] = json!(cut(&format!("{message} {}", line.trim()),maximum));
            }
        }
    }
    rows
}

fn configuration(root: &Path, cache: &Path, project: &Value, files: &[&str], paths: &Value) -> io::Result<String> {
    let id = project["id"].as_str().unwrap();
    let type_roots=policy()["compiler"]["typeRoots"].as_str().unwrap();
    let selection=layout::variant(project,files,type_roots,paths);
    let path=layout::config(cache,id,&selection);
    let mut options = json!({"noEmit":true,"incremental":true,"tsBuildInfoFile":layout::incremental(cache,id,&selection),
        "typeRoots":[root.join(type_roots)],"pretty":false});
    if paths.as_object().is_some_and(|rows| !rows.is_empty()) { options["paths"] = paths.clone(); }
    let document = json!({"extends":root.join(project["tsconfig"].as_str().unwrap()),"compilerOptions":options,
        "include":[],"files":files.iter().map(|file| root.join(file)).collect::<Vec<_>>()});
    let body=serde_json::to_vec(&document).map_err(io::Error::other)?;
    if fs::symlink_metadata(&path).is_ok_and(|metadata| !metadata.is_file()) {return Err(io::Error::other("Invalid typecheck configuration file"));}
    let present=||namespace::bounded_file(&path,body.len().saturating_mul(2) as u64)
        .is_some_and(|bytes|bytes==body||serde_json::from_slice::<Value>(&bytes).is_ok_and(|value|value==document));
    if present(){return Ok(selection);}
    let suffix = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let temporary = cache.join(format!(".{}-{suffix}.tmp",std::process::id()));
    fs::create_dir_all(cache)?;
    let result=OpenOptions::new().create_new(true).write(true).open(&temporary)
        .and_then(|mut file|file.write_all(&body)).and_then(|_|fs::rename(&temporary,&path));
    if result.is_err() { let _ = fs::remove_file(&temporary); }
    result.or_else(|error|if present(){Ok(())}else{Err(error)}).map(|_|selection)
}

fn failure(key: &'static str, error: impl std::fmt::Display) -> Refusal {
    Refusal::new(key,json!({"reason":cut(&error.to_string(),policy()["limits"]["errorCharacters"].as_u64().unwrap() as usize)}))
}

fn unresolved_package(row: &Value) -> Option<&str> {
    if row["code"]!="TS2307" || row["file"]=="" { return None; }
    let specifier=row["message"].as_str()?.strip_prefix("Cannot find module '")?
        .strip_suffix("' or its corresponding type declarations.")?;
    (!specifier.is_empty()&&!specifier.starts_with("./")&&!specifier.starts_with("../")).then_some(specifier)
}

fn observation_failure(error: io::Error) -> Refusal {
    if error.kind()==io::ErrorKind::Interrupted { return Refusal::new("cancelled",Value::Null); }
    failure("generate.failed",error)
}

fn compile(channel: &mut Channel<impl BufRead, impl Write>, project: &str,selection:&str) -> Result<Value, Refusal> {
    let outcome = channel.call(json!({"version":1,"kind":"compile","project":project,"selection":selection}),"Compile")
        .map_err(|error|failure("compiler.failed",error))?;
    if outcome["status"].is_null() {
        return Err(Refusal::new("compiler.timeout",json!({"seconds":policy()["budgetMs"].as_u64().unwrap()/1000})));
    }
    Ok(outcome)
}

/// 🚦️ Judges a finished check: passed when no error is counted and no declaration drifted; a generated output that could not be refreshed is used as it is and listed as stale, it never fails a check (vectors: `🧪️tests/refresh-outcomes.json`, shared with the TypeScript workflow).
fn status(errors: usize, drift: usize, _unrefreshed: &[String]) -> &'static str {
    if errors==0 && drift==0 {"passed"} else {"failed"}
}

/// 🧾️ Gathers the targets a `Refreshed` answer reports as not refreshed.
fn collect_unrefreshed(answers: &[Value]) -> Vec<String> {
    answers.iter().flat_map(|answer| strings(&answer["unrefreshed"]).map(str::to_owned)).collect()
}

fn execute(
    channel: &mut Channel<impl BufRead, impl Write>, root: &Path, cache: &Path, start: &Value,
    now: Instant, cancelled: &dyn Fn() -> bool,
) -> Result<Value, Refusal> {
    let rules = policy();
    let language = start["language"].as_str().unwrap();
    let notice = |channel: &mut Channel<_,_>, key, fields: Value| {
        channel.notice(text(language,key,&fields)).map_err(|error|failure("compiler.failed",error))
    };
    let paths = strings(&start["paths"]).collect::<Vec<_>>();
    let directory = Path::new(start["directory"].as_str().unwrap());
    let live = Path::new(start["live"].as_str().unwrap());
    let touched = planner::touched(root,directory,&paths,Some(live),rules,cancelled)?;
    notice(channel,"progress.index",json!({"count":touched.files.len()}))?;
    let plan = planner::plan_touched(root,touched.files,start["noImporters"]==true,cache,rules,cancelled)?;
    if plan.truncated {
        notice(channel,"progress.truncated",json!({"count":plan.found,"maximum":rules["limits"]["maximumImporters"]}))?;
    }
    let named = plan.touched.iter().map(String::as_str).collect::<HashSet<_>>();
    let checked = plan.files.iter().map(String::as_str).collect::<HashSet<_>>();
    channel.call(json!({"version":1,"kind":"record","files":plan.files}),"Ack")
        .map_err(|error|failure("compiler.failed",error))?;
    let script = rules["compiler"]["script"].as_str().unwrap();
    if !plan.files.is_empty() && !root.join(script).is_file() {
        notice(channel,"compiler.ensuring",json!({"script":script}))?;
        channel.call(json!({"version":1,"kind":"ensure"}),"Ack").map_err(|error|failure("compiler.ensure-failed",error))?;
        if !root.join(script).is_file() { return Err(Refusal::new("compiler.missing",json!({"script":script}))); }
    }
    let mut all = Vec::new();
    let mut answers: Vec<Value> = Vec::new();
    let mut wasm = None;
    let maximum = rules["limits"]["errorCharacters"].as_u64().unwrap() as usize;
    for id in plan.project.split(',').filter(|id|*id!="none") {
        if cancelled() { return Err(Refusal::new("cancelled",Value::Null)); }
        let files = plan.files.iter().map(String::as_str).filter(|file|planner::project_of(file,rules)["id"]==id).collect::<Vec<_>>();
        let count = files.iter().filter(|file|named.contains(**file)).count();
        let project = planner::project_of(files[0],rules);
        notice(channel,"progress.run",json!({"files":files.len(),"touched":count,"importers":files.len()-count,"project":id}))?;
        let mut selection=configuration(root,cache,project,&files,&Value::Null).map_err(|error|failure("compiler.failed",error))?;
        let preparation = channel.call(json!({"version":1,"kind":"prepare","project":id,"selection":selection}),"Prepared")
            .map_err(|error|failure("generate.failed",error))?;
        let candidates = preparation["candidates"].as_array().unwrap().iter().map(|row| generated::Candidate {
            target: row["target"].as_str().unwrap(), roots: strings(&row["roots"]).collect(),
            patterns: strings(&row["patterns"]).collect(), sources: strings(&row["sources"]).collect(),
            asked: row["asked"].as_f64().unwrap(),
        }).collect::<Vec<_>>();
        let observed = generated::stale(live,&candidates,cancelled).map_err(observation_failure)?;
        if !observed.is_empty() {
            let rows = observed.iter().map(|row| json!({"target":row.target,"newestInput":row.newest_input})).collect::<Vec<_>>();
            let refreshed = channel.call(json!({"version":1,"kind":"produce-stale","rows":rows}),"Refreshed")
                .map_err(|error|failure("generate.failed",error))?;
            answers.push(refreshed);
        }
        let mut outcome = compile(channel,id,&selection)?;
        let mut rows = diagnostics(outcome["output"].as_str().unwrap(),root,&checked,maximum);
        let mut producers = Vec::new();
        if preparation["discoverWasm"]==true {
            let requested=rows.iter().filter_map(unresolved_package).collect::<std::collections::BTreeSet<_>>();
            if !requested.is_empty() {
                if wasm.is_none() {
                    notice(channel,"progress.wasm",Value::Null)?;
                    let roots=strings(&rules["producerRoots"]).collect::<Vec<_>>();
                    let excluded=strings(&rules["skipDirectories"]).collect::<Vec<_>>();
                    wasm=Some(generated::wasm::discover(root,&roots,&excluded,cancelled).map_err(observation_failure)?);
                }
                for specifier in requested {
                    if let Some(producer)=wasm.as_ref().and_then(|index|index.get(specifier)) {
                        let mut row=json!({"specifier":specifier,"target":producer.target,"record":producer.record});
                        if let Some(declarations)=&producer.declarations { row["declarations"]=json!(declarations); }
                        if let Some((source_owner,file))=&producer.managed_declaration {
                            row["managedDeclaration"]=json!({"sourceOwner":source_owner,"file":file});
                        }
                        producers.push(row);
                    }
                }
            }
        }
        let retry = channel.call(json!({"version":1,"kind":"missing","diagnostics":rows,"wasm":producers}),"Missing")
            .map_err(|error|failure("generate.failed",error))?;
        if retry["retry"]==true {
            selection=configuration(root,cache,project,&files,&retry["paths"]).map_err(|error|failure("compiler.failed",error))?;
            outcome = compile(channel,id,&selection)?;
            rows = diagnostics(outcome["output"].as_str().unwrap(),root,&checked,maximum);
        }
        if !rows.is_empty() {
            let retry = channel.call(json!({"version":1,"kind":"imported","diagnostics":rows}),"Imported")
                .map_err(|error|failure("generate.failed",error))?;
            let roots = strings(&retry["roots"]).collect::<Vec<_>>();
            if !roots.is_empty() {
                let before = generated::output_stamp(live,&roots,cancelled).map_err(observation_failure)?;
                let refreshed = channel.call(json!({"version":1,"kind":"produce-imported","targets":retry["targets"]}),"Refreshed")
                    .map_err(|error|failure("generate.failed",error))?;
                answers.push(refreshed);
                if generated::output_stamp(live,&roots,cancelled).map_err(observation_failure)?!=before {
                    outcome = compile(channel,id,&selection)?;
                    rows = diagnostics(outcome["output"].as_str().unwrap(),root,&checked,maximum);
                }
            }
        }
        all.extend(rows);
        if outcome["status"]!=0 && all.is_empty() {
            let output = outcome["output"].as_str().unwrap().trim();
            let reason = if output.is_empty() { format!("exit {}",outcome["status"]) } else { cut(output,maximum) };
            return Err(failure("compiler.failed",reason));
        }
    }
    if cancelled() { return Err(Refusal::new("cancelled",Value::Null)); }
    let drift = if start["declarations"]==true { declarations::check(root,rules,cancelled)? }
        else { declarations::check_pairs(root,touched.pairs,rules,cancelled)? };
    let elsewhere = all.iter().filter(|row| start["allErrors"]!=true && row["checked"]!=true).count();
    let errors = all.len()-elsewhere;
    all.retain(|row| start["allErrors"]==true || row["checked"]==true);
    all.truncate(rules["limits"]["maximumDiagnostics"].as_u64().unwrap() as usize);
    let unrefreshed = collect_unrefreshed(&answers);
    let status = status(errors,drift.len(),&unrefreshed);
    let mut result = json!({"version":1,"status":status,"seconds":(now.elapsed().as_secs_f64()*100.).round()/100.,
        "files":plan.files.len(),"importers":plan.importers.len(),"truncated":plan.truncated,"errors":errors,
        "elsewhere":elsewhere,"drift":drift,"diagnostics":all});
    if !unrefreshed.is_empty() { result["unrefreshed"]=json!(unrefreshed); }
    Ok(result)
}

fn run() -> io::Result<()> {
    let root = std::env::current_dir()?.canonicalize()?;
    if version::paired_root(&root).ok().flatten()!=Some(root.as_path()) { return Err(io::Error::other("Paired typecheck root required")); }
    let env = |name: &str| std::env::var(name).ok();
    let service_time = Cell::new(Duration::ZERO);
    let mut channel = Channel { input:io::stdin().lock(),output:io::stdout().lock(),service_time:&service_time };
    writeln!(channel.output,"{}",port()["ready"].as_str().unwrap())?;
    channel.output.flush()?;
    let start = read(&mut channel.input,"Start")?;
    let cache = planner::cache(&root,&root,policy(),&env).ok_or_else(||io::Error::other("Typecheck cache required"))?;
    if Path::new(start["cache"].as_str().unwrap())!=cache ||
        !Path::new(start["directory"].as_str().unwrap()).is_absolute() ||
        !Path::new(start["live"].as_str().unwrap()).is_absolute() {
        return Err(io::Error::other("Exact typecheck inputs required"));
    }
    let now = Instant::now();
    let cpu_start = semio_framework_trace::turn_time::thread_cpu_time().unwrap_or_default();
    let limit = Duration::from_millis(policy()["budgetMs"].as_u64().unwrap());
    let signal = version::observe_cancellation().ok_or_else(||io::Error::other("Typecheck cancellation unavailable"))?;
    let measure = || local_budget(now.elapsed(),service_time.get(),semio_framework_trace::turn_time::thread_cpu_time().map(|cpu|cpu.saturating_sub(cpu_start)),limit);
    let expired = || measure().2;
    let result = execute(&mut channel,&root,&cache,&start,now,&|| signal() || expired()).map_err(|error| {
        if error.key=="cancelled" && !signal() && expired() {
            let (active, waiting, _) = measure();
            Refusal::new("planner.timeout",json!({"seconds":active.as_secs(),"waiting":waiting.as_secs()}))
        } else { error }
    });
    let response = match result {
        Ok(result) => json!({"version":1,"kind":"result","result":result}),
        Err(error) => json!({"version":1,"kind":"refusal","line":text(start["language"].as_str().unwrap(),error.key,&error.fields)}),
    };
    channel.send(&response)
}

/// 🔬️ Runs the admitted local typecheck workflow over its original caller's channel.
pub fn try_run(args: &[OsString]) -> Option<i32> {
    if args.len()!=1 || args[0]!=port()["argument"].as_str()? { return None; }
    Some(run().map_or_else(|error|{eprintln!("{error}");2}, |_|0))
}

#[cfg(test)]
#[test]
fn the_local_budget_counts_active_work_and_reports_waiting() {
    let rows: Vec<Value> = serde_json::from_str(include_str!("🧪️tests/active-budget.json")).unwrap();
    for row in rows {
        let duration = |key: &str| Duration::from_millis(row[key].as_u64().unwrap());
        let cpu = row["cpu"].as_u64().map(Duration::from_millis);
        let (active, waiting, expired) = local_budget(duration("wall"),duration("service"),cpu,duration("limit"));
        assert_eq!((active.as_millis() as f64/1000.).round() as u64,row["activeSeconds"].as_u64().unwrap(),"{}",row["name"]);
        assert_eq!((waiting.as_millis() as f64/1000.).round() as u64,row["waitingSeconds"].as_u64().unwrap(),"{}",row["name"]);
        assert_eq!(expired,row["expired"],"{}",row["name"]);
    }
}

#[cfg(test)]
#[test]
fn a_refresh_outcome_is_judged_by_the_shared_vectors() {
    let rows: Vec<Value> = serde_json::from_str(include_str!("🧪️tests/refresh-outcomes.json")).unwrap();
    for row in rows {
        let unrefreshed = collect_unrefreshed(row["answers"].as_array().unwrap());
        assert_eq!(unrefreshed,strings(&row["unrefreshed"]).map(str::to_owned).collect::<Vec<_>>(),"{}",row["name"]);
        assert_eq!(status(row["errors"].as_u64().unwrap() as usize,row["drift"].as_u64().unwrap() as usize,&unrefreshed),row["status"].as_str().unwrap(),"{}",row["name"]);
    }
}
