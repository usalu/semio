//! 🚪️ Native claim commands backed by the common file claim journal.

use semio_framework_agent_sessions as sessions;
use semio_framework_filesystem_file_claims as claims;
use semio_framework_repo_cli_launcher_context as version;
use semio_framework_repo_run_record::Run;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, IsTerminal, Write};
use std::time::Duration;
use std::path::{Component, Path};
use std::sync::LazyLock;

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).expect("claim command schema"));
static BACKENDS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../🔌️backends/📋️registry/🔣️.json")).expect("build backend registry"));

const READ_PROGRESS_DELAY: Duration = Duration::from_millis(700);

fn policy() -> &'static Value { &SCHEMA["definitions"]["Policy"]["const"] }

#[derive(Default)]
struct Options<'a> {
    args: Vec<&'a str>,
    values: BTreeMap<&'a str, &'a str>,
    flags: BTreeSet<&'a str>,
}

fn route<'a>(argv: &'a [String], env: sessions::Environment<'_>) -> Option<(&'a str, Options<'a>)> {
    let mut args = argv.iter().map(String::as_str);
    let mut selected = Vec::new();
    let mut tool = env("SEMIO_BUILD_TOOL");
    let mut workers = env("SEMIO_BUILD_WORKERS");
    let mut graph = env("SEMIO_BUILD_GRAPH_POLICY");
    while let Some(argument) = args.next() {
        let (key, value) = argument.split_once('=').map_or((argument, None), |(key, value)| (key, Some(value)));
        match key {
            "-h" | "--help" => return None,
            "--" => { selected.push(argument); selected.extend(args); break; }
            "--tool" => tool = Some(value.or_else(|| args.next())?.to_owned()),
            "--workers" => workers = Some(value.or_else(|| args.next())?.to_owned()),
            "--graph-policy" => graph = Some(value.or_else(|| args.next())?.to_owned()),
            "--language" => { value.or_else(|| args.next())?; }
            _ => selected.push(argument),
        }
    }
    let selected = if selected.first() == Some(&"build") { &selected[1..] } else { &selected };
    let ["claim", command, args @ ..] = selected else { return None; };
    let contains = |key: &str, value: &str| sessions::rows(&policy()[key]).iter().any(|entry| entry == value);
    if !contains("subcommands", command)
        || workers.as_deref().is_some_and(|value| !matches!(value, "" | "on" | "off"))
        || graph.as_deref().is_some_and(|value| !matches!(value, "fresh" | "current"))
        || tool.is_some_and(|tool| !sessions::rows(&BACKENDS["backends"]).iter().any(|backend| backend["id"] == tool)) {
        return None;
    }
    let mut options = Options::default();
    let mut args = args.iter().copied();
    while let Some(argument) = args.next() {
        if argument == "--" { options.args.extend(args); break; }
        let Some(flag) = argument.strip_prefix("--") else {
            options.args.push(argument);
            continue;
        };
        let (flag, value) = flag.split_once('=').map_or((flag, None), |(flag, value)| (flag, Some(value)));
        if contains("valued", flag) {
            options.values.insert(flag, value.or_else(|| args.next()).filter(|value| !value.is_empty())?);
        } else if contains("plain", flag) && value.is_none() {
            options.flags.insert(flag);
        } else {
            return None;
        }
    }
    if (*command == "list") != options.args.is_empty()
        || options.values.get("agent").is_some_and(|agent| !claims::valid_name(agent, 40)) { return None; }
    Some((command, options))
}

fn input_path(root: &Path, cwd: &Path, input: &str) -> Option<String> {
    let path = Path::new(input);
    if cfg!(windows) && !path.is_absolute() && matches!(path.components().next(), Some(Component::Prefix(_))) { return None; }
    let absolute = machine_state::normalize(&cwd.join(path));
    let inside = absolute.strip_prefix(root).ok()?.to_str()?;
    if inside.starts_with("..") { return None; }
    let folder = input.ends_with(['/', '\\']) || fs::metadata(&absolute).is_ok_and(|entry| entry.is_dir());
    let relative = if folder { format!("{inside}/") } else { inside.to_owned() };
    claims::normalize(&relative).ok().flatten()
}

fn current_identity(cwd: &Path, env: sessions::Environment<'_>) -> Option<String> {
    let registry = sessions::registry(env);
    let key = sessions::text(&sessions::policy()["environment"]["session"]);
    let now = sessions::now();
    let named = env(sessions::text(&sessions::policy()["identity"]["agentEnvironment"]));
    if let Some(record) = env(key).and_then(|address| sessions::attach(&registry, &address, now, named.as_deref())) {
        return Some(sessions::text(&record["agent"]["id"]).into());
    }
    let mut combined = None;
    let mut git = None;
    let mut marker = None;
    for directory in cwd.ancestors() {
        let has_git = directory.join(".git").exists();
        let has_marker = directory.join(".🧬semio").exists();
        if has_git && has_marker { combined = Some(directory); }
        if has_git && git.is_none() { git = Some(directory); }
        if has_marker && marker.is_none() { marker = Some(directory); }
    }
    let worktree = sessions::worktree(combined.or(git).or(marker)?);
    let ancestry = if sessions::has_client_environment(env) { Vec::new() } else { sessions::system_ancestry(semio_framework_repo_workspace::spawn_command) };
    let (derived, anchor) = sessions::derive(&json!({"environment":sessions::client_environment(env),"ancestry":ancestry})).ok()?;
    let name = sessions::text(&derived["agent"]["id"]).to_owned();
    let record = sessions::open(&registry, &worktree, derived, anchor, None, now);
    Some(record.map_or(name, |record| sessions::text(&record["agent"]["id"]).into()))
}

fn agent_name(raw: &str) -> String {
    let mapped: String = raw.chars().map(|character| if character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-') { character } else { '_' }).collect();
    let cleaned: String = mapped.trim_start_matches(|character: char| !character.is_ascii_alphanumeric())
        .chars().take(sessions::number(&policy()["agentMaximumLength"]) as usize).collect();
    if cleaned.is_empty() { sessions::text(&policy()["fallbackAgent"]).into() } else { cleaned }
}

fn cut_utf16(text: &str, maximum: usize) -> Option<String> {
    String::from_utf16(&text.encode_utf16().take(maximum).collect::<Vec<_>>()).ok()
}

fn ticket(env: sessions::Environment<'_>) -> Option<Option<String>> {
    let raw = env(sessions::text(&policy()["ticketEnvironment"])).unwrap_or_default().replace('\\', "/");
    let raw = raw.trim_end_matches('/');
    let root = sessions::text(&policy()["ticketRoot"]);
    let value = raw.rsplit_once(root).map(|(_, tail)| tail.to_owned()).unwrap_or_else(|| {
        let mut tail: Vec<_> = raw.rsplit('/').take(2).collect();
        tail.reverse();
        tail.join("/")
    });
    Some((!value.is_empty()).then_some(cut_utf16(&value, 200)?))
}

fn message(schema: &Value, language: &str, key: &str, values: &[(&str, &str)]) -> String {
    let mut template = sessions::text(&schema["definitions"]["Messages"]["const"]["messages"][key][language]);
    let mut result = String::new();
    while let Some((head, tail)) = template.split_once('{') {
        result.push_str(head);
        let Some((key, rest)) = tail.split_once('}') else {
            result.push('{'); result.push_str(tail); return result;
        };
        if let Some((_, value)) = values.iter().find(|(name, _)| *name == key) { result.push_str(value); }
        template = rest;
    }
    result.push_str(template);
    result
}

fn facts<'a>(events: &'a [claims::Event], claim: &claims::Claim<'_>) -> (Option<&'a str>, Option<&'a str>) {
    let latest = events.iter().filter(|event| event.kind == "claimed" && event.agent == claim.agent && event.path == claim.path)
        .min_by_key(|event| std::cmp::Reverse(event.at));
    (latest.and_then(|event| event.ticket.as_deref()), latest.and_then(|event| event.note.as_deref()))
}

fn verdict_text(language: &str, verdict: &Value, agent: &str, events: &[claims::Event], state: &claims::State<'_>) -> String {
    let key = format!("reason.{}", sessions::text(&verdict["reason"]));
    let path = sessions::text(&verdict["path"]);
    let holder = sessions::text(&verdict["holder"]);
    let held_path = sessions::text(&verdict["heldPath"]);
    let held = state.claims.iter().find(|claim| claim.agent == holder && claim.path == held_path);
    let (ticket, note) = held.map_or((None, None), |claim| facts(events, claim));
    let ticket = ticket.map(|value| message(&claims::SCHEMA, language, "suffix.ticket", &[("ticket", value)])).unwrap_or_default();
    let note = note.map(|value| message(&claims::SCHEMA, language, "suffix.note", &[("note", value)])).unwrap_or_default();
    let minutes = (sessions::now().saturating_sub(held.map_or(0, |claim| claim.since)) / 60000).to_string();
    message(&claims::SCHEMA, language, &key, &[("path", path), ("agent", agent), ("holder", holder), ("heldPath", held_path), ("ticket", &ticket), ("note", &note), ("minutes", &minutes)])
}

fn ordered_json(value: &Value, depth: usize) -> String {
    const FIELDS: &[&str] = &["version", "claims", "conflicts", "path", "agent", "atMs", "sinceMs", "ticket", "note", "granted", "reason",
        "holder", "heldBy", "heldPath", "verdicts", "released", "held", "skipped", "stale", "ageMs", "pending", "unlisted", "offline", "interrupted", "access", "en", "de"];
    let pad = "  ".repeat(depth + 1);
    let close = "  ".repeat(depth);
    let (left, right, values): (_, _, Vec<_>) = match value {
        Value::Array(values) => ("[", "]", values.iter().map(|value| ordered_json(value, depth + 1)).collect()),
        Value::Object(object) => ("{", "}", FIELDS.iter().filter_map(|key| {
            object.get(*key).map(|value| format!("{}: {}", json!(key), ordered_json(value, depth + 1)))
        }).collect()),
        _ => return value.to_string(),
    };
    if values.is_empty() { return format!("{left}{right}"); }
    format!("{left}\n{pad}{}\n{close}{right}", values.join(&format!(",\n{pad}")))
}

struct Invocation<'a> {
    command: &'a str,
    agent: &'a str,
    paths: &'a [String],
    language: &'a str,
    options: &'a Options<'a>,
    directories: &'a claims::Directories,
    status: &'a claims::Status,
    ticket: Option<&'a str>,
    note: Option<&'a str>,
}

impl Invocation<'_> {
    fn run(&self, mut events: Vec<claims::Event>) -> Result<(i32, String), String> {
        let state = claims::fold(&events, sessions::now());
        let say = |key, fields: &[(&str, &str)]| message(&SCHEMA, self.language, key, fields);
        let json_output = self.options.flags.contains("json");
        let mut lines = Vec::new();
        if let Some(skipped) = self.directories.skipped.as_ref().filter(|_| !json_output) {
            lines.push(say("store.skipped", &[("reason", sessions::text(&skipped[self.language]))]));
        }
        if !self.status.fresh() && !json_output {
            let minutes = (self.status.age.unwrap_or(0) / 60000).to_string();
            let (pending, unlisted) = (self.status.pending.to_string(), self.status.unlisted.to_string());
            lines.push(say("read.stale", &[("minutes", &minutes), ("pending", &pending), ("unlisted", &unlisted)]));
        }
        let mut code = 0;
        let mut result = match self.command {
            "list" => {
                let mut rows = Vec::new();
                for claim in &state.claims {
                    let (ticket, note) = facts(&events, claim);
                    let mut row = json!({"path":claim.path,"agent":claim.agent,"atMs":claim.at,"sinceMs":claim.since});
                    if let Some(ticket) = ticket { row["ticket"] = json!(ticket); }
                    if let Some(note) = note { row["note"] = json!(note); }
                    rows.push(row);
                    if !json_output {
                        let minutes = (sessions::now().saturating_sub(claim.since) / 60000).to_string();
                        let ticket = ticket.map(|value| format!(" ({value})")).unwrap_or_default();
                        let note = note.map(|value| format!(": {value}")).unwrap_or_default();
                        lines.push(say("list.row", &[("path", claim.path), ("agent", claim.agent), ("minutes", &minutes), ("ticket", &ticket), ("note", &note)]));
                    }
                }
                if rows.is_empty() { lines.push(say("list.empty", &[])); }
                json!({"version":1,"claims":rows,"conflicts":state.conflicts})
            }
            "release" => {
                let mut done = BTreeSet::new();
                let kind = if self.options.flags.contains("fixed") { "fixed" } else { "released" };
                for path in self.paths {
                    if state.claims.iter().any(|claim| claim.agent == self.agent && claim.path == path)
                        && claims::append(&self.directories.write, kind, self.agent, path, sessions::now(), None, None).is_ok() {
                        done.insert(path);
                    }
                }
                let (released, held): (Vec<_>, Vec<_>) = self.paths.iter().partition(|path| done.contains(path));
                for path in self.paths {
                    lines.push(say(if done.contains(path) { "released" } else { "release.none" }, &[("agent", self.agent), ("path", path)]));
                }
                json!({"version":1,"agent":self.agent,"released":released,"held":held})
            }
            _ => {
                let mut verdicts = Vec::new();
                for (index, path) in self.paths.iter().enumerate() {
                    if self.command == "add" && index > 0 {
                        events = self.directories.read().map_err(|_| say("land.unreadable", &[]))?;
                    }
                    let before = claims::verdict(&claims::fold(&events, sessions::now()), self.agent, path);
                    if self.command == "add" && before["granted"] == true {
                        claims::append(&self.directories.write, "claimed", self.agent, path, sessions::now(), self.ticket, self.note)
                            .map_err(|_| format!("claims folder {} cannot be written", self.directories.write.display()))?;
                        events = self.directories.read().map_err(|_| say("land.unreadable", &[]))?;
                        let after = claims::verdict(&claims::fold(&events, sessions::now()), self.agent, path);
                        verdicts.push(if after["reason"] == "refreshed" { before } else { after });
                    } else {
                        verdicts.push(before);
                    }
                }
                let state = claims::fold(&events, sessions::now());
                for verdict in &verdicts {
                    let reason = sessions::text(&verdict["reason"]);
                    if self.command == "add" && reason == "held" { code = 1; }
                    if self.command == "who" && reason == "granted" {
                        lines.push(say("who.nobody", &[("path", sessions::text(&verdict["path"]))]));
                    } else if !json_output {
                        lines.push(verdict_text(self.language, verdict, self.agent, &events, &state));
                    }
                }
                json!({"version":1,"agent":self.agent,"verdicts":verdicts})
            }
        };
        if json_output {
            if let Some(skipped) = &self.directories.skipped { result["skipped"] = skipped.clone(); }
            if !self.status.fresh() {
                result["stale"] = json!({"ageMs":self.status.age,"pending":self.status.pending,"unlisted":self.status.unlisted,"offline":self.status.offline,"interrupted":self.status.interrupted});
            }
            Ok((code, ordered_json(&result, 0) + "\n"))
        } else {
            Ok((code, lines.join("\n") + "\n"))
        }
    }
}

/// 🚦️ Dispatches a supported claim without starting a build runtime.
/// An add verdict reflects the journals visible at its check. Concurrent events settle when
/// the journals are folded together. The journal serves as an advisory collaboration signal.
pub fn try_run(argv: &[String]) -> Option<i32> {
    let env = |name: &str| std::env::var(name).ok();
    let (command, options) = route(argv, &env)?;
    let start = version::start_directory(&env).ok()?;
    let root = version::paired_root(&start).ok()??;
    let cwd = std::env::current_dir().ok()?;
    let registry = version::registry(root).ok()?;
    let protocol = version::language_protocol(root, &registry).ok()?;
    let language = version::language(&protocol, sessions::rows(&registry["languages"]), argv, &env, version::system_languages).ok()?;
    let paths = options.args.iter().map(|input| input_path(root, &cwd, input)).collect::<Option<Vec<_>>>()?;
    let ticket = ticket(&env)?;
    let maximum = sessions::number(&claims::policy()["maximumNoteLength"]) as usize;
    let note = match options.values.get("note") { Some(note) => Some(cut_utf16(note, maximum)?), None => None };
    let directories = claims::Directories::resolve(root, &env);
    let interrupt = version::observe_cancellation();
    let started = std::time::Instant::now();
    let report = |done: usize, total: usize| {
        if started.elapsed() >= READ_PROGRESS_DELAY && io::stderr().is_terminal() {
            let _ = writeln!(io::stderr().lock(), "{}", message(&SCHEMA, language, "read.progress", &[("done", &done.to_string()), ("total", &total.to_string())]));
        }
    };
    let cancelled = || interrupt.as_ref().is_some_and(|check| check());
    let (events, status) = directories.observe(&claims::Query { now: sessions::now(), cancelled: &cancelled, progress: &report }).ok()?;
    let agent = match options.values.get("agent") { Some(&agent) => agent.into(), None => agent_name(&current_identity(&cwd, &env)?) };
    let mut run = (!matches!(command, "list" | "who")).then(|| Run::start(root, argv, &env)).flatten();
    let invocation = Invocation { command, agent: &agent, paths: &paths, language, options: &options, directories: &directories, status: &status, ticket: ticket.as_deref(), note: note.as_deref() };
    let code = match invocation.run(events) {
        Ok((code, output)) => {
            if let Some(run) = &mut run { run.copy(output.as_bytes()); }
            match io::stdout().lock().write_all(output.as_bytes()) {
                Ok(()) => code,
                Err(error) if error.kind() == io::ErrorKind::BrokenPipe => code,
                Err(error) => { eprintln!("{error}"); 1 }
            }
        }
        Err(error) => {
            if let Some(run) = &mut run { run.copy(format!("{error}\n").as_bytes()); }
            eprintln!("{error}");
            1
        }
    };
    if let Some(run) = run { run.finish(code); }
    Some(code)
}
