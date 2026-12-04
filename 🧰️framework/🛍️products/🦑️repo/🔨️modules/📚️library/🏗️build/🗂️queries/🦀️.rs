//! 🗂️ Native rendering of read-only build catalogue queries.

use serde_json::Value;
use std::collections::BTreeMap;
use std::io::{self, Write};
use std::sync::LazyLock;

const SCENARIOS: &str = include_str!("../📐️conformance/📋️scenarios/🔣️.json");
const BACKENDS: &str = include_str!("../🔌️backends/📋️registry/🔣️.json");
const OBJECTIVES: &str = include_str!("../📏️incremental/🏎️bench/🎯️slo/🔣️.json");
const LANGUAGE: &str = semio_framework_runtime_language::PROTOCOL;

static BACKEND_REGISTRY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(BACKENDS).expect("backend registry"));
static SCENARIO_SET: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(SCENARIOS).expect("scenario set"));
static SLO_SET: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(OBJECTIVES).expect("SLO table"));
static LANGUAGE_PROTOCOL: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(LANGUAGE).expect("language protocol"));
static LANGUAGES: LazyLock<Value> = LazyLock::new(|| serde_json::json!(["en", "de"]));

#[path = "pinned_inputs.rs"]
pub(super) mod pinned_inputs;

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
    current(root,args,registry,env,record,Some(query),file,None)
}

pub(super) fn current_graph(root:&std::path::Path, args:&[String], registry:&Value,
    env:super::version::Environment<'_>, record:&mut Option<super::run_record::Run>,
    request:semio_framework_repo_library_build_graph::projection::current::Request<'_>) -> Option<i32> {
    current(root,args,registry,env,record,None,request.file,request.project)
}

fn current(root:&std::path::Path, args:&[String], registry:&Value,
    env:super::version::Environment<'_>, record:&mut Option<super::run_record::Run>,
    query:Option<semio_framework_repo_library_build_graph::public_catalogue::Query<'_>>, file:Option<&str>, project:Option<&str>) -> Option<i32> {
    use semio_framework_repo_library_build_graph::{projection,public_catalogue};
    use semio_framework_process_stdio::WorkerOutput;
    use super::{machine_state, script_runtime::{namespace::bounded_file, observe_cancellation}, version};
    const LIVE: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations/📖️documents/📡️worker/🔣️.json";
    record.as_ref()?;
    let interrupt = observe_cancellation()?;
    let contract = || bounded_file(&root.join(LIVE), public_catalogue::CONTRACT.len() as u64)
        .is_some_and(|bytes| bytes==public_catalogue::CONTRACT.as_bytes());
    if !contract() { return None; }
    let protocol = version::language_protocol(root, registry).ok()?;
    let language = version::language(&protocol, registry["languages"].as_array()?, args, env, version::system_languages).ok()?;
    let budget = machine_state::path(root, [".cache/b"], env);
    let backend = public_catalogue::storage_backend(root, env, &interrupt)?;
    let deadline = std::time::Instant::now() + public_catalogue::Query::duration();
    let (phase,resource,served) = if project.is_some() {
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
    let projected = semio_framework_repo_profile::phase(phase,None,|| match (query,project) {
        (Some(query),_) => public_catalogue::read(root, &budget, backend, query.subject, query.json, deadline, &interrupt, &observe),
        (None,Some(name)) => projection::current::read_project(root,&budget,backend,name,deadline,&interrupt,&observe),
        (None,None) => projection::current::read(root, &budget, backend, deadline, &interrupt, &observe),
    });
    let result = if interrupt() { Err(130) } else {
        let answer=projected.ok()?;
        if !contract() || public_catalogue::storage_backend(root, env, &interrupt) != Some(backend) { return None; }
        let notices = answer.notices(language, super::session_store::now())?;
        let mut bytes = answer.document.into_bytes();
        #[cfg(not(unix))] if file.is_some() { return None; }
        #[cfg(unix)] if let Some(name) = file {
            if !bytes.ends_with(b"\n") { bytes.push(b'\n'); }
            let publication = |detail:&str| {
                observe(detail);
                if let Some(message)=projection::current::report_wait_notice(detail,language) {
                    let _=WorkerOutput::stderr(&interrupt).and_then(|mut output|writeln!(output,"{message}"));
                }
            };
            let result = projection::current::publish_existing_report(root,&budget,backend,name,&bytes,deadline,&interrupt,&publication);
            match result {
                Ok(path) => bytes=path.into_os_string().into_string().ok()?.into_bytes(),
                Err(error) if !error.changed && !interrupt() => return None,
                Err(_) => {
                    let code = if interrupt() { 130 } else { 1 };
                    if let Some(run) = record.take() { run.finish(code); }
                    return Some(code);
                }
            }
        }
        if !bytes.ends_with(b"\n") { bytes.push(b'\n'); }
        for notice in notices {
            if interrupt() { break; }
            let notice = notice + "\n";
            let _ = io::stderr().lock().write_all(notice.as_bytes());
            if let Some(record) = record { record.copy(notice.as_bytes()); }
        }
        if interrupt() { Err(130) } else {
            let written = WorkerOutput::stdout(&interrupt).and_then(|mut output| {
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
    if code == 0 { semio_framework_repo_profile::mark(served,None); }
    if let Some(run) = record.take() { run.finish(code); }
    Some(code)
}

pub(super) fn build_arguments<'a>(argv: &'a [String], env: impl Fn(&str) -> Option<String>) -> Option<Vec<&'a str>> {
    let mut args = argv.iter().map(String::as_str);
    let mut remaining = Vec::new();
    let mut selected = BTreeMap::new();
    while let Some(argument) = args.next() {
        if argument == "--" {
            remaining.push(argument);
            remaining.extend(args);
            break;
        }
        let (flag, value) = option(argument);
        if matches!(flag, "--tool" | "--workers" | "--graph-policy") {
            selected.insert(flag, value.or_else(|| args.next())?);
        } else {
            remaining.push(argument);
        }
    }
    let global = |flag, variable| selected.get(flag).map(|value| (*value).to_string()).or_else(|| env(variable));
    if global("--tool", "SEMIO_BUILD_TOOL").as_deref().is_some_and(|tool| !rows(&BACKEND_REGISTRY["backends"]).iter().any(|row| row["id"] == tool))
        || global("--workers", "SEMIO_BUILD_WORKERS").as_deref().is_some_and(|workers| !matches!(workers, "" | "on" | "off"))
        || global("--graph-policy", "SEMIO_BUILD_GRAPH_POLICY").as_deref().is_some_and(|policy| !matches!(policy, "fresh" | "current")) {
        return None;
    }
    Some(remaining)
}

fn render(argv: &[String], env: impl Fn(&str) -> Option<String>, system: impl FnOnce() -> Vec<String>) -> Option<String> {
    let remaining = build_arguments(argv, &env)?;
    if remaining.contains(&"--") { return None; }
    let mut args = remaining.into_iter();
    let mut positional = Vec::new();
    let mut languages = 0;
    let mut valid_language = true;
    while let Some(argument) = args.next() {
        let (flag, value) = option(argument);
        if flag == "--lang" {
            let language = value.or_else(|| args.next())?;
            languages += 1;
            valid_language &= !language.is_empty() && !language.starts_with("--");
        }
        else { positional.push(argument); }
    }
    if languages <= 1 && valid_language && matches!(positional.as_slice(), ["doctor", "--build-routes"] | ["doctor", "--build-routes", "--json"] | ["doctor", "--json", "--build-routes"]) {
        return Some(include_str!(concat!(env!("OUT_DIR"), "/build-routes.json")).to_owned());
    }
    let [operation, subcommand, rest @ ..] = positional.as_slice() else { return None; };
    if !matches!((*operation, *subcommand), ("conformance", "list" | "plan") | ("bench" | "incremental" | "concurrency", "list")) { return None; }
    let language = super::version::language(&LANGUAGE_PROTOCOL, rows(&LANGUAGES), argv, &env, system).ok()?;
    let output = match *operation {
        "conformance" => conformance(subcommand, rest, language)?,
        "bench" => bench(rest, language)?,
        "incremental" | "concurrency" => scenario_list(operation, rest, language)?.to_owned(),
        _ => return None,
    };
    Some(output + "\n")
}

include!(concat!(env!("OUT_DIR"), "/scenario-options.rs"));

fn scenario_list(operation: &str, args: &[&str], language: &str) -> Option<&'static str> {
    let flags = match operation {
        "incremental" => options(args, &["--file", "--root", "--scenario", "--implementations", "--phases"], &["--json", "--fresh"])?,
        "concurrency" => options(args, &["--file", "--root", "--workloads", "--criteria", "--implementations", "--sessions"], &["--json"])?,
        _ => return None,
    };
    let values = |flag| flags.get(flag).into_iter().flat_map(|value| value.split(',')).filter(|value| !value.is_empty());
    if values("--phases").any(|phase| !PHASES.contains(&phase)) ||
        values("--implementations").any(|tool| !rows(&BACKEND_REGISTRY["backends"]).iter().any(|row| row["id"] == tool)) {
        return None;
    }
    if let Some(count) = flags.get("--sessions") {
        if count.starts_with('0') || !count.bytes().all(|byte| byte.is_ascii_digit()) || count.parse::<u64>().ok()? > MAX_SESSIONS {
            return None;
        }
    }
    Some(match (operation, language) {
        ("concurrency", _) if flags.contains_key("--json") => include_str!(concat!(env!("OUT_DIR"), "/concurrency-list.json")),
        ("incremental", "en") if flags.contains_key("--json") => include_str!(concat!(env!("OUT_DIR"), "/incremental-list-en.json")),
        ("incremental", "de") if flags.contains_key("--json") => include_str!(concat!(env!("OUT_DIR"), "/incremental-list-de.json")),
        ("incremental", "en") => include_str!(concat!(env!("OUT_DIR"), "/incremental-list-en.txt")),
        ("incremental", "de") => include_str!(concat!(env!("OUT_DIR"), "/incremental-list-de.txt")),
        ("concurrency", "en") => include_str!(concat!(env!("OUT_DIR"), "/concurrency-list-en.txt")),
        ("concurrency", "de") => include_str!(concat!(env!("OUT_DIR"), "/concurrency-list-de.txt")),
        _ => return None,
    })
}

fn option(argument: &str) -> (&str, Option<&str>) {
    argument.split_once('=').map_or((argument, None), |(name, value)| (name, Some(value)))
}

fn options<'a>(args: &[&'a str], valued: &[&str], plain: &[&str]) -> Option<BTreeMap<&'a str, &'a str>> {
    let mut args = args.iter().copied();
    let mut options = BTreeMap::new();
    while let Some(argument) = args.next() {
        let (name, value) = option(argument);
        let value = if valued.contains(&name) {
            value.or_else(|| args.next()).filter(|value| !value.is_empty() && !value.starts_with("--"))?
        } else if plain.contains(&name) && value.is_none() {
            ""
        } else {
            return None;
        };
        if options.insert(name, value).is_some() { return None; }
    }
    Some(options)
}

fn rows(value: &Value) -> &[Value] { value.as_array().map(Vec::as_slice).unwrap_or_default() }

fn string(value: &Value) -> &str { value.as_str().expect("catalogue text") }

fn select<'a>(given: Option<&&'a str>, published: Vec<&'a str>) -> Option<Vec<&'a str>> {
    let Some(given) = given else { return Some(published); };
    let selected: Vec<_> = given.split(',').filter(|id| !id.is_empty()).collect();
    if selected.iter().any(|id| *id != "all" && !published.contains(id)) { return None; }
    Some(if selected.contains(&"all") { published } else { selected })
}

#[derive(serde::Serialize)]
struct PlannedPair<'a> {
    backend: &'a str,
    scenario: &'a str,
}

#[derive(serde::Serialize)]
struct Evidence<'a> {
    suite: &'a str,
    id: &'a str,
}

#[derive(serde::Serialize)]
struct ScenarioListing<'a> {
    id: &'a str,
    capability: &'a str,
    title: &'a str,
    claims: BTreeMap<&'a str, &'a str>,
    evidence: Vec<Evidence<'a>>,
}

fn conformance(subcommand: &str, args: &[&str], lang: &str) -> Option<String> {
    let options = options(args, &["--implementations", "--scenario", "--file"], &["--json", "--keep"])?;
    let backends = rows(&BACKEND_REGISTRY["backends"]);
    let scenarios = rows(&SCENARIO_SET["scenarios"]);
    let backend_ids: Vec<_> = backends.iter().map(|row| string(&row["id"])).collect();
    let scenario_ids = scenarios.iter().map(|row| string(&row["id"])).collect();
    let selected_backends = select(options.get("--implementations"), backend_ids.clone())?;
    let selected_scenarios = select(options.get("--scenario"), scenario_ids)?;
    if subcommand == "plan" {
        let pairs: Vec<_> = selected_backends.iter().flat_map(|backend| selected_scenarios.iter()
            .map(move |scenario| PlannedPair { backend, scenario })).collect();
        if options.contains_key("--json") { return serde_json::to_string_pretty(&pairs).ok(); }
        return Some(pairs.iter().map(|pair| format!("{}: {}", pair.backend, pair.scenario)).collect::<Vec<_>>().join("\n"));
    }
    if options.contains_key("--json") {
        let listing: Vec<_> = scenarios.iter().map(|row| {
            let capability = string(&row["capability"]);
            ScenarioListing {
                id: string(&row["id"]), capability, title: string(&row["title"][lang]),
                claims: backends.iter().map(|backend| (string(&backend["id"]),
                    backend["capabilities"][capability]["support"].as_str().unwrap_or("missing"))).collect(),
                evidence: rows(&row["evidence"]).iter().map(|item| Evidence {
                    suite: string(&item["suite"]), id: string(&item["id"]),
                }).collect(),
            }
        }).collect();
        return serde_json::to_string_pretty(&listing).ok();
    }
    let mut lines = vec![["scenario", "capability"].into_iter().chain(backend_ids).collect::<Vec<_>>().join(" | ")];
    for row in scenarios {
        let capability = string(&row["capability"]);
        let claims = backends.iter().map(|backend| backend["capabilities"][capability]["support"].as_str().unwrap_or("missing"));
        lines.push([string(&row["id"]), capability].into_iter().chain(claims).collect::<Vec<_>>().join(" | "));
        let evidence = rows(&row["evidence"]).iter().map(|item| format!("{}:{}", string(&item["suite"]), string(&item["id"]))).collect::<Vec<_>>();
        let evidence = if evidence.is_empty() { String::new() } else { format!("  [{}]", evidence.join(", ")) };
        lines.push(format!("   {}{evidence}", string(&row["title"][lang])));
    }
    Some(lines.join("\n") + "\n")
}

fn bench(args: &[&str], lang: &str) -> Option<String> {
    let options = options(args, &["--slo", "--baseline", "--markdown", "--implementations", "--root", "--file"], &["--json"])?;
    if options.get("--implementations").is_some_and(|value| value.split(',').filter(|id| !id.is_empty()).any(|id| !matches!(id, "nx" | "bazel"))) {
        return None;
    }
    if options.contains_key("--json") { return Some(pretty_objectives(OBJECTIVES)); }
    let set = &*SLO_SET;
    let label = |key: &str| set["labels"][key][lang].as_str().unwrap_or(key).to_string();
    let headings = ["slo", "name", "probe", "metric", "statistic", "goal", "gate", "tool", "enforcement", "source"];
    let mut lines = vec![headings.map(label)];
    let probes: BTreeMap<_, _> = rows(&set["probes"]).iter().map(|row| (string(&row["id"]), row)).collect();
    for slo in rows(&set["slos"]) {
        let probe = string(&slo["probe"]);
        let metric = string(&slo["metric"]);
        let lane = probes.get(probe).and_then(|row| row["lane"].as_str());
        lines.push([
            string(&slo["id"]).to_string(), string(&slo["title"][lang]).to_string(),
            lane.map_or_else(|| probe.to_string(), |lane| format!("{probe} ({})", label(lane))),
            label(metric), string(&slo["statistic"]).to_string(), metric_value(metric, &slo["goal"]),
            metric_value(metric, &slo["gate"]), rows(&slo["tools"]).iter().map(|tool| label(string(tool))).collect::<Vec<_>>().join(","),
            label(string(&slo["enforcement"])), string(&slo["source"]).to_string(),
        ]);
    }
    let widths = headings.map(|_| 0);
    let widths = lines.iter().fold(widths, |mut widths, line| {
        for (width, cell) in widths.iter_mut().zip(line) { *width = (*width).max(cell.chars().count()); }
        widths
    });
    let formatted = lines.iter().map(|line| line.iter().zip(widths).enumerate().map(|(index, (cell, width))| {
        if matches!(index, 5 | 6) { format!("{cell:>width$}") } else { format!("{cell:<width$}") }
    }).collect::<Vec<_>>().join("  ")).collect::<Vec<_>>();
    Some(format!("{}\n\n{}", label("list"), formatted.join("\n")))
}

fn metric_value(metric: &str, value: &Value) -> String {
    semio_framework_repo_bench_comparison::format_metric(metric, value.as_f64())
}

fn pretty_objectives(source: &str) -> String {
    let mut result = String::new();
    let mut depth = 0usize;
    let mut previous = '\0';
    let mut input = source.chars();
    while let Some(character) = input.next() {
        if character.is_whitespace() { continue; }
        if matches!(character, '}' | ']') { depth -= 1; }
        let opened = matches!(previous, '{' | '[');
        let closed = matches!(character, '}' | ']');
        if previous == ',' || (opened && !closed) || (closed && !opened) {
            result.push('\n');
            result.push_str(&"  ".repeat(depth));
        }
        result.push(character);
        match character {
            ':' => result.push(' '),
            '{' | '[' => depth += 1,
            '"' => {
                let mut escaped = false;
                for character in input.by_ref() {
                    result.push(character);
                    if character == '"' && !escaped { break; }
                    escaped = character == '\\' && !escaped;
                }
            }
            _ => {}
        }
        previous = character;
    }
    result
}

#[cfg(test)]
#[test]
fn native_query_output_matches_typescript_and_keeps_other_requests_on_their_existing_route() {
    let vectors: Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let read = |row: &Value| {
        let args = serde_json::from_value::<Vec<String>>(row["args"].clone()).unwrap();
        render(&args, |name| row["env"][name].as_str().map(str::to_string), || rows(&row["system"]).iter().map(|locale| string(locale).to_string()).collect())
    };
    for row in rows(&vectors["render"]) {
        let output = read(row).expect("native query");
        assert_eq!(semio_framework_repo_mcp::sha256_hex(output.as_bytes()), row["sha256"].as_str().unwrap(), "{}", row["id"]);
    }
    for row in rows(&vectors["handoff"]) {
        assert!(read(row).is_none(), "{}", row["args"]);
    }
}
