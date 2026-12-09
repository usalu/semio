//! 🔬️ Runs the public typecheck dry-run on its native source planner.

use semio_framework_repo_cli_launcher_context as version;
use serde_json::{json, Value};
use std::cell::Cell;
use std::io::{self, Write};
use std::path::Path;
use std::sync::LazyLock;
use std::time::{Duration, Instant};

use semio_framework_repo_typecheck_planner as planner;

#[path = "../⚙️compiler/🦀️.rs"]
pub mod compiler;

#[path = "../🏃️local/🦀️.rs"]
pub mod local;

#[path = "../📊️library/🦀️.rs"]
pub mod library;

#[path = "../🔏️configuration/🦀️.rs"]
mod configuration;

#[path = "../🧾️declarations/🦀️.rs"]
mod declarations;

const DOMAIN: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck";
static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../🔣️.json")).expect("typecheck policy"));
static TEXTS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../📖️texts/🔣️.json")).expect("typecheck catalogue"));

fn policy() -> &'static Value { &POLICY }

fn text(language: &str, key: &str, fields: &Value) -> String { render(&TEXTS, language, key, fields) }

fn render(catalogue: &Value, language: &str, key: &str, fields: &Value) -> String {
    let template = catalogue["messages"][key][language].as_str().expect("typecheck translation");
    let mut result = template.to_owned();
    for (name, value) in fields.as_object().into_iter().flatten() {
        let value = value.as_str().map_or_else(|| value.to_string(), str::to_owned);
        result = result.replace(&format!("{{{name}}}"), &value);
    }
    result
}

fn operation(args: &[String]) -> Option<(&str, &[String])> {
    let index = version::build_operation_index(args)?;
    if args[..index].iter().any(|arg| matches!(arg.split('=').next(), Some("--tool" | "--graph-policy" | "--workers" | "--service"))) {
        return None;
    }
    Some((args[index].as_str(), &args[index + 1..]))
}

fn operation_args(args: &[String]) -> Option<(&[String], bool)> {
    let (verb, rest) = operation(args)?;
    let (verb, rest) = if verb == "build" { operation(rest)? } else { (verb, rest) };
    if verb != "typecheck" { return None; }
    let head = rest.iter().take_while(|word| word.as_str() != "--");
    let dry = head.clone().any(|word| word == "--dry-run");
    (dry || head.clone().any(|word| word == "--declarations")).then_some((rest, dry))
}

fn refuse(language: &str, error: planner::Refusal) -> Option<i32> {
    eprintln!("{}", text(language, error.key, &error.fields));
    Some(2)
}

/// 🧪️ Uses the existing checkout and import-index ownership for a dry-run.
pub fn try_run(args: &[String]) -> Option<i32> {
    let (words, dry) = operation_args(args)?;
    let env = |name: &str| std::env::var(name).ok();
    let start = version::start_directory(&env).ok()?;
    let root = version::paired_root(&start).ok()??.canonicalize().ok()?;
    let registry = version::registry(&root).ok()?;
    let protocol = version::language_protocol(&root, &registry).ok()?;
    let language = version::language(&protocol, registry["languages"].as_array()?, args, &env, version::system_languages).ok()?;
    let policy = semio_framework_process_lease_status::snapshot::document(&root.join(DOMAIN).join("🔣️.json"))?;
    if policy != *POLICY { return None; }
    let options = match planner::options(words, policy["limits"]["maximumFiles"].as_u64()?) {
        Ok(options) => options,
        Err(error) => return refuse(language, error),
    };
    if !dry && (!options.paths.is_empty() || env("SEMIO_SOURCE_SNAPSHOT_USED").is_some() ||
        env("SEMIO_SOURCE_SNAPSHOT").is_some() || env("SEMIO_SOURCE_SNAPSHOT_MODE").is_some_and(|mode| mode != "off")) {
        return None;
    }
    let current = std::env::current_dir().ok()?;
    let cache = planner::cache(&root, &current, &policy, &env)?;
    let live = std::env::var_os("SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT");
    let signal = version::observe_cancellation()?;
    let started = Instant::now();
    let deadline = Duration::from_millis(policy["budgetMs"].as_u64()?);
    let next_notice = Cell::new(Duration::from_millis(1500));
    let cancelled = || {
        let elapsed = started.elapsed();
        if signal() || elapsed >= deadline { return true; }
        if elapsed >= next_notice.get() {
            eprintln!("{}", text(language, "progress.plan", &Value::Null));
            next_notice.set(elapsed + Duration::from_millis(1500));
        }
        false
    };
    if !dry {
        eprintln!("{}", text(language, "progress.index", &json!({"count":0})));
        let rows = match declarations::check(&root, &policy, &cancelled) {
            Ok(rows) => rows,
            Err(error) => return refuse(language, error),
        };
        return Some(show_declarations(rows, &options, language, started.elapsed(), &env));
    }
    let plan = match planner::plan(&root, &current, &options, live.as_deref().map(Path::new), &cache, &policy, &cancelled) {
        Ok(plan) => plan,
        Err(error) => return refuse(language, error),
    };
    let output = if options.json { plan.json() } else {
        plan.files.iter().map(|file| {
            let kind = if plan.touched.contains(file) { "touched" } else { "importer" };
            text(language, "plan.row", &json!({"kind":kind,"file":file}))
        }).collect::<Vec<_>>().join("\n")
    };
    let status = writeln!(io::stdout().lock(), "{output}").map_or(1, |_| 0);
    Some(status)
}


fn show_declarations(rows: Vec<Value>, options: &planner::Options<'_>, language: &str,
    elapsed: Duration, env: &dyn Fn(&str) -> Option<String>,
) -> i32 {
    static FLEET: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../🛰️fleet-run/🔣️.json")).unwrap());
    static MESSAGES: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../🛰️fleet-run/📖️texts/🔣️.json")).unwrap());
    let variable = FLEET["mode"]["variable"].as_str().unwrap();
    let disabled = FLEET["mode"]["disabled"].as_str().unwrap();
    let (reason, detail) = if options.local { ("forced", "--local".to_owned()) }
        else if env(variable).as_deref() == Some(disabled) { ("disabled", format!("{variable}={disabled}")) }
        else {
            let flags = [("--no-importers",options.no_importers),("--all-errors",options.all_errors),("--declarations",true)];
            let local = &FLEET["commands"]["typecheck"]["localOptions"];
            let option = flags.into_iter().find(|(flag, set)| *set && local.as_array().is_some_and(|values| values.iter().any(|value| value == *flag)));
            ("options", option.map_or("--declarations", |(flag, _)| flag).to_owned())
        };
    let seconds = (elapsed.as_secs_f64()*100.).round()/100.;
    let passed = rows.is_empty();
    let status = if passed { "passed" } else { "failed" };
    if options.json {
        let response = json!({"version":1,"status":status,"seconds":seconds,"files":0,"importers":0,"truncated":false,
            "errors":0,"elsewhere":0,"drift":rows,"diagnostics":[],"ran":{"where":"local","reason":reason,"detail":detail}});
        if writeln!(io::stdout().lock(), "{}", serde_json::to_string_pretty(&response).unwrap()).is_err() { return 1; }
    } else {
        for row in &rows {
            let key = format!("row.drift.{}",row["kind"].as_str().unwrap());
            println!("{}",text(language,&key,row));
        }
        let fields = json!({"seconds":seconds.to_string(),"files":0,"importers":0,"elsewhere":0,"errors":0,"drift":rows.len()});
        println!("{}",text(language,&format!("totals.{status}"),&fields));
        let why=render(&MESSAGES,language,&format!("why.{reason}"),&json!({"detail":detail}));
        eprintln!("{}",render(&MESSAGES,language,"ran.local",&json!({"command":"typecheck","why":why})));
    }
    i32::from(!passed)
}
