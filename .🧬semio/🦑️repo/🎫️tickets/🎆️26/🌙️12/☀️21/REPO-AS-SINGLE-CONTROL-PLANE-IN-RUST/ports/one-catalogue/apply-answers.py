# 📨️ Gives the reading handlers a writer argument so the MCP server answers them itself. Run after apply-inprocess.py from the repository root: python3 -I <this file> --apply (without it, it only checks)
import pathlib, sys

HERE = pathlib.Path(__file__).resolve().parent
M = pathlib.Path("🧰️framework/🛍️products/🦑️repo/🔨️modules")
B = M / "📚️library/🏗️build"
C = M / "⌨️cli/🧭️repo-cli"
writes, problems = {}, []

def edit(path, old, new, count=1):
    text = writes.get(path) or path.read_text()
    found = text.count(old)
    if found != count:
        problems.append(f"{path}: expected {count} of {old[:90]!r}, found {found}")
        return
    writes[path] = text.replace(old, new)

def entry(path, name, guard, head="pub fn", extra=""):
    edit(path, f"{head} try_run(args: &[String]) -> Option<i32> {{\n", f"""{head} try_run(args: &[String]) -> Option<i32> {{
    version::Call::process(|call| run(args, call))
}}

/// 🔎️ Whether this command line only reads here, so that a server may answer it itself.
pub fn reads(args: &[String], env: version::Environment<'_>) -> bool {{
    {guard}
}}

/// 📨️ Answers the command line for one caller; none leaves it to the executable.
pub fn run(args: &[String], call: &mut version::Call<'_>) -> Option<i32> {{
""")

version = C / "🔖️version/🦀️.rs"
edit(version, "pub type Environment<'a> = &'a dyn Fn(&str) -> Option<String>;\n", """pub type Environment<'a> = &'a dyn Fn(&str) -> Option<String>;

/// 📨️ One invocation of a reading command: what its caller gives it and where it writes.
pub struct Call<'a> {
    pub directory: Option<PathBuf>,
    pub env: Environment<'a>,
    pub cancelled: Option<&'a dyn Fn() -> bool>,
    pub out: &'a mut (dyn Write + Send),
    pub err: &'a mut (dyn Write + Send),
}

impl<'a> Call<'a> {
    /// ⌨️ Runs a command for this process: its directory, environment, standard streams and signals.
    pub fn process<T>(run: impl FnOnce(&mut Call<'_>) -> T) -> T {
        let env = |name: &str| std::env::var(name).ok();
        let (mut out, mut err) = (io::stdout(), io::stderr());
        run(&mut Call { directory: std::env::current_dir().ok(), env: &env, cancelled: None, out: &mut out, err: &mut err })
    }

    /// 📂️ The directory the command starts from.
    pub fn start(&self) -> io::Result<PathBuf> {
        start_from(self.env, || self.directory.clone().ok_or_else(|| io::ErrorKind::NotFound.into()))
    }

    /// 🛑️ The cancellation of this caller, or the signal observation of this process.
    pub fn cancellation(&self) -> Option<Box<dyn Fn() -> bool + 'a>> {
        match self.cancelled {
            Some(cancelled) => Some(Box::new(cancelled)),
            None => observe_cancellation().map(|observed| Box::new(observed) as Box<dyn Fn() -> bool>),
        }
    }
}
""")
edit(version, "pub fn start_directory(env: Environment<'_>) -> io::Result<PathBuf> {\n    if let Some", """pub fn start_directory(env: Environment<'_>) -> io::Result<PathBuf> {
    start_from(env, std::env::current_dir)
}

fn start_from(env: Environment<'_>, current: impl FnOnce() -> io::Result<PathBuf>) -> io::Result<PathBuf> {
    if let Some""")
edit(version, ".map_or_else(std::env::current_dir, |value| std::path::absolute(value.trim()))?;", ".map_or_else(current, |value| std::path::absolute(value.trim()))?;")

session = C / "🪪️session/🦀️.rs"
entry(session, "session", 'route(args, env).is_some_and(|(command, _)| matches!(command, "list" | "status"))')
edit(session, """    let env = |name: &str| std::env::var(name).ok();
    let (command, args_tail) = route(args, &env)?;
    let start = version::start_directory(&env).ok()?;""", """    let env = call.env;
    let (command, args_tail) = route(args, &env)?;
    let start = call.start().ok()?;""")
edit(session, 'Err(error) => { eprintln!("{error}"); return Some(2); }', 'Err(error) => { let _ = writeln!(call.err, "{error}"); return Some(2); }')
edit(session, "match emit(io::stdout().lock(), run.as_mut(), &report) {", "match emit(&mut *call.out, run.as_mut(), &report) {")
edit(session, 'Err(error) => { eprintln!("{error}"); 1 }', 'Err(error) => { let _ = writeln!(call.err, "{error}"); 1 }')
edit(session, "let _ = emit(io::stderr().lock(), run.as_mut(), &message);", "let _ = emit(&mut *call.err, run.as_mut(), &message);")

scheduler = B / "🗓️scheduler/⌨️command/🦀️.rs"
entry(scheduler, "scheduler", "matches!(arguments(args), Some(Command::Status(_)))")
edit(scheduler, """    let command = arguments(args)?;
    let env = |name: &str| std::env::var(name).ok();
    let start = version::start_directory(&env).ok()?;""", """    let command = arguments(args)?;
    let env = call.env;
    let start = call.start().ok()?;""")
edit(scheduler, "output(record(), 1, vec![snapshot::say(language, \"incompatibleWriter\", &values)], true)\n    };", "output(&mut *call.err, record(), 1, vec![snapshot::say(language, \"incompatibleWriter\", &values)])\n    };")
text = (writes.get(scheduler) or scheduler.read_text())
text = text.replace("let incompatible = |writer: String| {", "let mut incompatible = |writer: String| {")
text = text.replace("return Some(output(record(), 0, lines, false));", "return Some(output(&mut *call.out, record(), 0, lines));")
text = text.replace("return Some(output(record(), 1, vec![snapshot::say(language, \"error.writer\", &[(\"reason\", error.to_string())])], true));",
    "return Some(output(&mut io::stderr(), record(), 1, vec![snapshot::say(language, \"error.writer\", &[(\"reason\", error.to_string())])]));")
text = text.replace("Ok((code, lines)) => output(record, code, lines, false),", "Ok((code, lines)) => output(&mut io::stdout(), record, code, lines),")
text = text.replace("output(record, 130, Vec::new(), false),", "output(&mut io::stdout(), record, 130, Vec::new()),")
text = text.replace("output(record, 1, vec![snapshot::say(language, \"lockHolderSilent\", &values)], true)", "output(&mut io::stderr(), record, 1, vec![snapshot::say(language, \"lockHolderSilent\", &values)])")
text = text.replace("Err(error) => output(record, 1, vec![snapshot::say(language, \"error.writer\", &[(\"reason\", error.to_string())])], true),",
    "Err(error) => output(&mut io::stderr(), record, 1, vec![snapshot::say(language, \"error.writer\", &[(\"reason\", error.to_string())])]),")
writes[scheduler] = text
edit(scheduler, """fn output(mut record: Option<Run>, mut code: i32, lines: Vec<String>, errors: bool) -> i32 {
    let mut out: Box<dyn Write> = if errors { Box::new(io::stderr().lock()) } else { Box::new(io::stdout().lock()) };
""", """fn output(out: &mut dyn Write, mut record: Option<Run>, mut code: i32, lines: Vec<String>) -> i32 {
""")

serve = B / "🛰️serve/⌨️command/🦀️.rs"
entry(serve, "serve", "matches!(route(args), Some(Ok((Request::Status(_) | Request::List, _))))")
edit(serve, """    let env = |name: &str| std::env::var(name).ok();
    let usage = POLICY["exit"]["usage"]""", """    let env = call.env;
    let usage = POLICY["exit"]["usage"]""")
edit(serve, "return Some(diagnostic(&error).map_or(1, |_| usage)),", "return Some(writeln!(call.err, \"{error}\").map_or(1, |_| usage)),")
edit(serve, "Err(fault) => return Some(fault.emit(language).map_or(1, |_| usage)),", "Err(fault) => return Some(fault.emit(language).map_or(1, |_| usage)),")
edit(serve, "let start = version::start_directory(&env).ok();", "let start = call.start().ok();")
edit(serve, "return Some(diagnostic(&message(language, \"workspace.required\", &[])).map_or(1, |_| usage));", "return Some(writeln!(call.err, \"{}\", message(language, \"workspace.required\", &[])).map_or(1, |_| usage));")
edit(serve, "Request::Status(name) => status(&base.join(name), name, session_store::now(), json, language),", "Request::Status(name) => status(&mut *call.out, &mut *call.err, &base.join(name), name, session_store::now(), json, language),")
edit(serve, """            let cancelled = version::observe_cancellation();
            let cancelled = || cancelled.as_ref().is_some_and(|check| check());""", """            let cancelled = call.cancellation();
            let cancelled = || cancelled.as_ref().is_some_and(|check| check());""")
edit(serve, """            let output = if json { print_json(&list) }
            else if list.serves.is_empty() { result(&message(language, "list.empty", &[])) }
            else { list.serves.iter().try_for_each(|record| show(record, false, language)) };""", """            let output = if json { writeln!(call.out, "{}", serde_json::to_string_pretty(&list).expect("serve records are JSON")) }
            else if list.serves.is_empty() { writeln!(call.out, "{}", message(language, "list.empty", &[])) }
            else { list.serves.iter().try_for_each(|record| writeln!(call.out, "{}", summary(record, language))) };""")
edit(serve, """fn status(directory: &Path, name: &str, now: u64, json: bool, language: &str) -> io::Result<i32> {
    let Some(record) = journal::read(directory, now, session_store::alive) else {
        return unknown(name, language);
    };
    show(&record, json, language)?;""", """fn status(out: &mut dyn Write, err: &mut dyn Write, directory: &Path, name: &str, now: u64, json: bool, language: &str) -> io::Result<i32> {
    let Some(record) = journal::read(directory, now, session_store::alive) else {
        writeln!(err, "{}", message(language, "unknown", &[("name", name)]))?;
        return Ok(POLICY["exit"]["usage"].as_i64().expect("serve usage exit") as i32);
    };
    let text = if json { serde_json::to_string_pretty(&record).expect("serve records are JSON") } else { summary(&record, language) };
    writeln!(out, "{text}")?;""")
edit(serve, "Request::Status(name) => status(&directory, name, 0, json, language),", "Request::Status(name) => status(&mut io::sink(), &mut io::sink(), &directory, name, 0, json, language),")

record = C / "🧾️run-record/🦀️.rs"
entry(record, "run-record", "request(args).is_some_and(|request| request.is_ok())")
edit(record, """    let env = |name: &str| std::env::var(name).ok();
    let (root, language) = language(args, &env)?;
    let say = |text: String, code: i32| { let _ = writeln!(std::io::stderr(), "{text}"); Some(code) };""", """    let env = call.env;
    let (root, language) = language(args, &env, &call.start().ok()?)?;
    let mut say = |text: String, code: i32| { let _ = writeln!(call.err, "{text}"); Some(code) };""")
edit(record, "Some(writeln!(std::io::stdout(), \"{text}\").map_or(1, |()| 0))", "Some(writeln!(call.out, \"{text}\").map_or(1, |()| 0))")
edit(record, """fn language(args: &[String], env: version::Environment<'_>) -> Option<(std::path::PathBuf, &'static str)> {
    let root = version::paired_root(&version::start_directory(&env).ok()?).ok()??.to_path_buf();""", """fn language(args: &[String], env: version::Environment<'_>, start: &std::path::Path) -> Option<(std::path::PathBuf, &'static str)> {
    let root = version::paired_root(start).ok()??.to_path_buf();""")

leases = B / "🔒️leases/⌨️command/🦀️.rs"
edit(leases, "pub fn try_run(args:&[String])->Option<i32>{\n    let options=arguments(args)?;\n    let env=|name:&str|std::env::var(name).ok();\n", """pub fn try_run(args:&[String])->Option<i32>{
    version::Call::process(|call|run(args,call))
}

/// 🔎️ Whether this command line only reads here, so that a server may answer it itself.
pub fn reads(args:&[String],_:version::Environment<'_>)->bool{
    arguments(args).is_some()
}

/// 📨️ Answers the command line for one caller; none leaves it to the executable.
pub fn run(args:&[String],call:&mut version::Call<'_>)->Option<i32>{
    let options=arguments(args)?;
    let env=call.env;
""")
edit(leases, "let start=version::start_directory(&env).ok()?;", "let start=call.start().ok()?;")
edit(leases, "let admission=match capacity(root,language){", "let admission=match capacity(root,language,&mut *call.err){")
edit(leases, "if code<128 {eprintln!(\"{}\",if", "if code<128 {let _=writeln!(call.err,\"{}\",if")
edit(leases, """            eprintln!("{}",if language=="de"{"Lease-Status: Lease-Daten""", """            let _=writeln!(call.err,"{}",if language=="de"{"Lease-Status: Lease-Daten""")
edit(leases, """            eprintln!("{}",if language=="de"{"Lease-Status: Zeitlimit""", """            let _=writeln!(call.err,"{}",if language=="de"{"Lease-Status: Zeitlimit""")
edit(leases, "    let stdout=io::stdout();\n    let mut stdout=stdout.lock();\n", "    let stdout=&mut *call.out;\n")
edit(leases, "    std::thread::Builder::new().name(\"lease-status-observation\".into()).spawn(move||{\n", "    std::thread::Builder::new().name(\"lease-status-observation\".into()).spawn(move||{\n        let env=|name:&str|std::env::var(name).ok();\n")
edit(leases, "fn capacity(root:&Path,language:&str)->Result<Value,i32>{", "fn capacity(root:&Path,language:&str,err:&mut (dyn Write+Send))->Result<Value,i32>{")
edit(leases, "    let mut signalled=false;\n    let progress=move||{", "    let mut signalled=false;\n    let notes=&mut *err;\n    let progress=move||{")
edit(leases, """            eprintln!("{}",if language=="de"{"Lease-Status: Maschinenzulassung wird gelesen.""", """            let _=writeln!(notes,"{}",if language=="de"{"Lease-Status: Maschinenzulassung wird gelesen.""")
edit(leases, "let _=io::stderr().write_all(&result.stderr);", "let _=err.write_all(&result.stderr);")

runner = M / "🔌️mcp/🔨️build-runner/🦀️.rs"
edit(runner, "exit code and standard output, none when only the executable can.", "exit code, standard output and standard error, none when only the executable can.")
edit(runner, "-> Option<(i32, String)> + Send + Sync>;", "-> Option<(i32, String, String)> + Send + Sync>;")
edit(runner, "if let Some((code, text)) = answered { Ok(process.answered(code, &text)) }", "if let Some((code, out, errors)) = answered { Ok(process.answered(code, &out, &errors)) }")
process = M / "🔌️mcp/🏃️process/🦀️.rs"
edit(process, "pub fn answered(&self, code: i32, text: &str) -> Outcome {", "pub fn answered(&self, code: i32, text: &str, errors: &str) -> Outcome {")
edit(process, "outcome.stdout.append(text.as_bytes(), self.policy.limits.capture_bytes, self.policy.limits.stdout_bytes);\n", """outcome.stdout.append(text.as_bytes(), self.policy.limits.capture_bytes, self.policy.limits.stdout_bytes);
        outcome.stderr.append(errors.as_bytes(), 0, self.policy.limits.stderr_bytes);
""")

mcp = M / "⌨️cli/🧭️repo-cli/🚪️entrypoint/🔌️mcp/🦀️.rs"
edit(mcp, """        super::super::claim::answer(argv, root, &|name| env(name), cancelled).or_else(|| super::super::build_queries::answer(argv, env).map(|text| (0, text)))
    });
""", """        answered(argv, root, env, cancelled)
    });
""")
text = writes.get(mcp) or mcp.read_text()
writes[mcp] = text.rstrip("\n") + """

use super::super::{version, leases, run_record_command, scheduler, serve_status, session};

type Reads = fn(&[String], version::Environment<'_>) -> bool;
type Run = fn(&[String], &mut version::Call<'_>) -> Option<i32>;
const HANDLERS: [(Reads, Run); 5] = [
    (leases::reads, leases::run),
    (run_record_command::reads, run_record_command::run),
    (scheduler::reads, scheduler::run),
    (serve_status::reads, serve_status::run),
    (session::reads, session::run),
];

fn answered(argv: &[String], root: &std::path::Path, env: version::Environment<'_>, cancelled: &dyn Fn() -> bool) -> Option<(i32, String, String)> {
    if let Some((code, text)) = super::super::claim::answer(argv, root, env, cancelled) { return Some((code, text, String::new())); }
    if let Some(text) = super::super::build_queries::answer(argv, env) { return Some((0, text, String::new())); }
    let (_, run) = HANDLERS.into_iter().find(|(reads, _)| reads(argv, env))?;
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run(argv, &mut version::Call { directory: Some(root.into()), env, cancelled: Some(cancelled), out: &mut out, err: &mut err })?;
    Some((code, String::from_utf8_lossy(&out).into_owned(), String::from_utf8_lossy(&err).into_owned()))
}

#[cfg(test)]
#[test]
fn only_reading_command_lines_are_answered_by_a_handler() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/answers.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let argv: Vec<String> = serde_json::from_value(case["argv"].clone()).unwrap();
        let reads = HANDLERS.iter().any(|(reads, _)| reads(&argv, &|_| None));
        assert_eq!(Some(reads), case["inProcess"].as_bool(), "{argv:?}");
    }
}
"""
fixture = M / "⌨️cli/🧭️repo-cli/🚪️entrypoint/🔌️mcp/🧫️fixtures/answers.json"
writes[fixture] = (HERE / "staged/answers/cases.json").read_text()

if problems:
    raise SystemExit("\n".join(problems))
if "--apply" in sys.argv:
    for path, value in writes.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(value)
print(len(writes), "files", "written" if "--apply" in sys.argv else "checked")
