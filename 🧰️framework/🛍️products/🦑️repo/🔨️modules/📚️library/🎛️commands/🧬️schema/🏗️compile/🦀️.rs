//! 🏗️ `schema compile`: compiles every schema module against the owned draft-07 validator by running the `schema-module-compile` cargo test through the `repo cargo` ingress
//! gate with the report path in `SEMIO_SCHEMA_MODULE_COMPILE_OUT`, then publishes the JSON report under its declared name (`--out`, default `schema-module-compile.json`).
//! @see ../🟦️.ts (`SchemaScript.compile`)
//! @see ../../../🏗️build/📊️reporting/🦀️.rs (the report publication)

use crate::child::{build_budget_ms, shown, End, Job, Program, Spawner};
use crate::mode::{compiler_mode, VARIABLE};
use crate::Text;
use semio_framework_repo_command_context::Context;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

const MODULE: &str = "🧰️framework/🔨️modules/🧬️schema";
const CRATE: &str = "semio-framework-schema";
const TEST: &str = "schema-module-compile";
const OUTPUT_VARIABLE: &str = "SEMIO_SCHEMA_MODULE_COMPILE_OUT";
const DEFAULT_REPORT: &str = "schema-module-compile.json";

/// 🧭️ The `repo` arguments of the compilation: the cargo ingress gate, the shared store and the selected configuration.
pub fn cargo_arguments(root: &Path, mode: &str) -> Vec<String> {
    let manifest = root.join(MODULE).join("📦️packages/🦀️rust/Cargo.toml");
    ["cargo", "--store=shared"].map(str::to_owned).into_iter().chain([format!("--configuration={mode}"), "--".to_owned()])
        .chain(["test", "--locked", "--manifest-path"].map(str::to_owned)).chain([shown(&manifest)])
        .chain(["-p", CRATE, "--test", TEST].map(str::to_owned)).collect()
}

/// 🏷️ The report name the arguments select; `None` when `--out` has no value.
pub fn report_name(args: &[String]) -> Option<&str> {
    match args.iter().position(|argument| argument == "--out") {
        Some(index) => args.get(index + 1).map(String::as_str).filter(|name| !name.is_empty()),
        None => Some(DEFAULT_REPORT),
    }
}

fn failure(err: &mut dyn Write, context: &Context<'_>, text: &Text) -> i32 {
    let _ = writeln!(err, "[schema compile] {}", text.render(Some(context.language)));
    1
}

fn scratch(root: &Path, environment: &dyn Fn(&str) -> Option<String>) -> Result<PathBuf, Text> {
    let store = semio_framework_repo_build_reporting::diagnostics_root(root, environment);
    if !store.is_dir() {
        let shown = shown(&store);
        return Err(Text { en: format!("The diagnostics store is not provisioned at {shown}; run repo doctor --fix"), de: format!("Der Diagnosespeicher ist unter {shown} nicht eingerichtet; repo doctor --fix ausführen") });
    }
    let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_nanos());
    let directory = store.join("tmp").join(format!("schema-compile-{}-{nonce:x}", std::process::id()));
    std::fs::create_dir_all(&directory).map_err(|error| Text { en: format!("Cannot create {}: {error}", shown(&directory)), de: format!("{} konnte nicht angelegt werden: {error}", shown(&directory)) })?;
    Ok(directory)
}

/// ▶️ Runs `schema compile` and returns the process exit code.
pub fn run(context: &Context<'_>, args: &[String], spawner: &dyn Spawner, environment: &dyn Fn(&str) -> Option<String>, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let Some(name) = report_name(args) else { return failure(err, context, &Text { en: "--out requires a report name".to_owned(), de: "--out erfordert einen Berichtsnamen".to_owned() }) };
    if let Err(refusal) = semio_framework_repo_build_reporting::admit_name(name) { return failure(err, context, &Text { en: refusal.en, de: refusal.de }); }
    if (context.cancelled)() { return context.cancel(err, "schema compile"); }
    let prepared = compiler_mode(environment, None).and_then(|mode| build_budget_ms(environment).map(|budget| (mode, budget))).and_then(|(mode, budget)| scratch(context.root, environment).map(|directory| (mode, budget, directory)));
    let (mode, budget, directory) = match prepared { Ok(prepared) => prepared, Err(text) => return failure(err, context, &text) };
    let output = directory.join("report.json");
    let job = Job {
        program: Program::Repo,
        arguments: cargo_arguments(context.root, mode),
        directory: context.root.to_path_buf(),
        environment: vec![(VARIABLE.to_owned(), Some(mode.to_owned())), (OUTPUT_VARIABLE.to_owned(), Some(shown(&output))), ("SEMIO_LANGUAGE".to_owned(), Some(context.language.to_owned()))],
        budget_ms: budget,
    };
    let _ = writeln!(err, "[schema compile] {}", context.say("compiling every schema module (Ctrl+C)", "Alle Schema-Module werden kompiliert (Strg+C)"));
    let ended = if (context.cancelled)() { Ok(End::Cancelled) } else { spawner.run(&job, context.cancelled) };
    let code = match ended {
        Err(text) => failure(err, context, &text),
        Ok(End::Cancelled) => context.cancel(err, "schema compile"),
        Ok(End::Expired) => failure(err, context, &Text { en: format!("repo cargo exceeded its {budget}ms budget"), de: format!("repo cargo hat sein Budget von {budget}ms überschritten") }),
        Ok(End::Signalled(signal)) => failure(err, context, &Text { en: format!("repo cargo was killed by signal {signal}"), de: format!("repo cargo wurde durch Signal {signal} beendet") }),
        Ok(End::Exited(0)) => publish(context, name, &output, environment, out, err),
        Ok(End::Exited(status)) => failure(err, context, &Text { en: format!("repo cargo exited with status {status}"), de: format!("repo cargo endete mit Status {status}") }),
    };
    let _ = std::fs::remove_dir_all(&directory);
    code
}

fn publish(context: &Context<'_>, name: &str, output: &Path, environment: &dyn Fn(&str) -> Option<String>, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    if (context.cancelled)() { return context.cancel(err, "schema compile"); }
    let limit = semio_framework_repo_build_reporting::MAXIMUM_REPORT_BYTES;
    let mut text = String::new();
    let read = std::fs::File::open(output).and_then(|file| file.take(limit as u64 + 1).read_to_string(&mut text));
    match read {
        Ok(length) if length <= limit => (),
        Ok(_) => return failure(err, context, &Text { en: "Build report exceeds 16MiB limit".into(), de: "Der Build-Bericht überschreitet die Grenze von 16 MiB".into() }),
        Err(error) => return failure(err, context, &Text { en: format!("The module compilation left no report: {error}"), de: format!("Die Modulkompilierung hat keinen Bericht hinterlassen: {error}") }),
    }
    match semio_framework_repo_build_reporting::publish(context.root, name, &text, environment, context.cancelled) {
        Ok(path) => {
            if writeln!(out, "[schema compile] {}{}", context.say("native module report: ", "nativer Modulbericht: "), shown(&path)).is_ok() { 0 }
            else if (context.cancelled)() { context.cancel(err, "schema compile") }
            else { 1 }
        }
        Err(_) if (context.cancelled)() => context.cancel(err, "schema compile"),
        Err(refusal) => failure(err, context, &Text { en: refusal.en, de: refusal.de }),
    }
}
