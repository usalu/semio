//! 🪪️ Native commands for the process-owned agent-session registry.

use semio_framework_agent_sessions as store;
use semio_framework_repo_cli_launcher_context as version;
use semio_framework_repo_run_record::{machine_path, Run};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Write};
use std::path::Path;

const BACKENDS: &str = include_str!("../../../📚️library/🏗️build/🔌️backends/📋️registry/🔣️.json");
const BUILD_POLICY: &str = include_str!("../../../📚️library/🏗️build/🔣️policy.json");
const VALUES: [&str; 5] = ["agent", "client", "client-pid", "owner-pid", "weight"];
const SWITCHES: [&str; 5] = ["export", "json", "dead", "force", "all"];

fn route<'a>(args: &'a [String], env: store::Environment<'_>) -> Option<(&'a str, Vec<&'a str>)> {
    if args.iter().take_while(|value| *value != "--").any(|value| matches!(value.as_str(), "--help" | "-h")) { return None; }
    let mut args = args.iter().map(String::as_str);
    let mut tool = env("SEMIO_BUILD_TOOL");
    let mut workers = env("SEMIO_BUILD_WORKERS");
    let mut graph = env("SEMIO_BUILD_GRAPH_POLICY");
    let mut selected = Vec::new();
    while let Some(argument) = args.next() {
        let (flag, value) = argument.split_once('=').map_or((argument, None), |(flag, value)| (flag, Some(value)));
        match flag {
            "--tool" => tool = Some(value.or_else(|| args.next())?.into()),
            "--workers" => workers = Some(value.or_else(|| args.next())?.into()),
            "--graph-policy" => graph = Some(value.or_else(|| args.next())?.into()),
            "--language" => { value.or_else(|| args.next())?; }
            "--" => { selected.push(argument); selected.extend(args); break; }
            _ => selected.push(argument),
        }
    }
    if workers.as_deref().is_some_and(|value| !matches!(value, "" | "on" | "off"))
        || graph.as_deref().is_some_and(|value| !matches!(value, "fresh" | "current")) { return None; }
    if let Some(tool) = tool {
        let registry: Value = serde_json::from_str(BACKENDS).expect("build backend registry");
        if !store::rows(&registry["backends"]).iter().any(|backend| backend["id"] == tool) { return None; }
    }
    let ["session", command @ ("list" | "open" | "close" | "status"), options @ ..] = selected.as_slice() else { return None };
    Some((command, options.to_vec()))
}

#[derive(Default)]
struct Options<'a> {
    values: BTreeMap<&'a str, &'a str>,
    switches: BTreeSet<&'a str>,
    positionals: Vec<&'a str>,
}

fn options<'a>(args: &[&'a str], language: &str) -> Result<Options<'a>, String> {
    let mut parsed = Options::default();
    let mut args = args.iter().copied();
    while let Some(argument) = args.next() {
        let Some(flag) = argument.strip_prefix("--") else { parsed.positionals.push(argument); continue };
        let (flag, value) = flag.split_once('=').map_or((flag, None), |(flag, value)| (flag, Some(value)));
        if VALUES.contains(&flag) {
            let value = value.or_else(|| args.next()).filter(|value| !value.is_empty())
                .ok_or_else(|| store::message(language, "unknownOption", &[("value", argument)]))?;
            parsed.values.insert(flag, value);
        } else if SWITCHES.contains(&flag) && value.is_none() {
            parsed.switches.insert(flag);
        } else {
            return Err(store::message(language, "unknownOption", &[("value", argument)]));
        }
    }
    Ok(parsed)
}

fn requested_id<'a>(options: &Options<'a>, language: &str) -> Result<Option<&'a str>, String> {
    if let Some(value) = options.positionals.get(1) { return Err(store::message(language, "unknownOption", &[("value", value)])); }
    let id = options.positionals.first().copied();
    if let Some(id) = id.filter(|id| !store::session_id(id)) { return Err(store::message(language, "invalidSession", &[("value", id)])); }
    Ok(id)
}

fn render_close(root: &Path, registry: &Path, worktree: &str, time: u64, options: &Options<'_>, language: &str, env: store::Environment<'_>) -> Result<String, String> {
    let collect = options.switches.contains("dead");
    let json = options.switches.contains("json");
    let close = |id: &str, force| store::close(registry, worktree, id, time, force, collect, store::alive, |session| {
        store::sandbox::reclaim(root, &store::paths(session).0, store::now(), env)
    }).map_err(|error| error.to_string());
    if collect {
        let mut collected = Vec::new();
        for row in store::list(registry, worktree, time, store::alive).into_iter().filter(|row| row["state"] == "gone") {
            if let store::Close::Complete { session, released, kept, closed } = close(store::text(&row["session"]["id"]), false)? {
                collected.push(json!({"id":session["id"],"agent":session["agent"]["id"],"released":released,"kept":kept,"removed":closed}));
            }
        }
        if json { return Ok(serde_json::to_string_pretty(&json!({"version":1,"collected":collected})).unwrap()); }
        let count = collected.iter().filter(|row| row["removed"] == true).count().to_string();
        return Ok(store::message(language, "collected", &[("count", &count)]));
    }
    let id = requested_id(options, language)?.ok_or_else(|| store::message(language, "usage", &[]))?;
    match close(id, options.switches.contains("force"))? {
        store::Close::Absent => Err(store::message(language, "unknown", &[("id", id)])),
        store::Close::Busy(state, pid) => {
            let localized = store::message(language, &format!("state.{state}"), &[]);
            Err(store::message(language, "closeLive", &[("id", id), ("state", &localized), ("pid", &pid.to_string())]))
        }
        store::Close::Complete { released, kept, closed, .. } => {
            if json { return Ok(serde_json::to_string_pretty(&json!({"version":1,"id":id,"closed":closed,"released":released,"kept":kept})).unwrap()); }
            Ok(store::message(language, "closed", &[("id", id), ("released", &released.to_string()), ("kept", &kept.to_string())]))
        }
    }
}

fn whole(value: &str) -> Option<u64> {
    let value = value.trim();
    let radix = value.strip_prefix("0x").or_else(|| value.strip_prefix("0X")).map(|value| (value, 16))
        .or_else(|| value.strip_prefix("0o").or_else(|| value.strip_prefix("0O")).map(|value| (value, 8)))
        .or_else(|| value.strip_prefix("0b").or_else(|| value.strip_prefix("0B")).map(|value| (value, 2)));
    let value = if let Some((value, radix)) = radix { u64::from_str_radix(value, radix).ok()? as f64 } else { value.parse::<f64>().ok()? };
    (value.fract() == 0.0 && (1.0..=9_007_199_254_740_991.0).contains(&value)).then_some(value as u64)
}

fn render_list(registry: &Path, worktree: &str, time: u64, options: &Options<'_>, language: &str) -> String {
    let trees = if options.switches.contains("all") { store::trees(registry) } else { vec![worktree.into()] };
    let rows: Vec<_> = trees.iter().flat_map(|tree| store::list(registry, tree, time, store::alive)).collect();
    if options.switches.contains("json") { return serde_json::to_string_pretty(&json!({"version":1,"sessions":rows})).unwrap(); }
    if rows.is_empty() { return store::message(language, "none", &[]); }
    let mut text = vec![store::message(language, "listHeader", &[])];
    for row in rows {
        let session = &row["session"];
        let id = store::text(&session["id"]);
        let name = store::text(&session["agent"]["id"]);
        let client = store::text(&session["agent"]["client"]);
        let state = store::message(language, &format!("state.{}", store::text(&row["state"])), &[]);
        let width = if language == "de" { 8 } else { 6 };
        let percent = format!("{}%", percentage(&row["shareBasisPoints"]));
        let ago = last_seen(time, &row["lastSeenMs"], language);
        text.push(format!("{id:12} {name:21} {client:12} {state:width$} {percent:7}{ago}"));
    }
    text.join("\n")
}

fn percentage(share: &Value) -> String {
    let share = store::number(share);
    let adjusted = if share % 50 == 25 { share + 5 } else { share };
    format!("{:.1}", adjusted as f64 / 100.0)
}

fn last_seen(time: u64, seen: &Value, language: &str) -> String {
    let seconds = (time.saturating_sub(store::number(seen)).saturating_add(500) / 1000).to_string();
    store::message(language, "ago", &[("seconds", &seconds)])
}

fn named_session(registry: &Path, worktree: &str, time: u64, options: &Options<'_>, language: &str, env: store::Environment<'_>) -> Result<Value, String> {
    let find = |name| options.values.get(name).copied();
    let pid = |name| find(name).map(|value| whole(value).ok_or_else(|| store::message(language, "invalidPid", &[("value", value)]))).transpose();
    let client_pid = pid("client-pid")?;
    let owner = pid("owner-pid")?;
    let weights = &store::policy()["resources"]["weight"];
    let minimum = store::number(&weights["minimum"]);
    let maximum = store::number(&weights["maximum"]);
    let weight = find("weight").map(|value| {
        whole(value).filter(|number| (minimum..=maximum).contains(number)).ok_or_else(|| store::message(language, "invalidWeight", &[
            ("value", value), ("minimum", &minimum.to_string()), ("maximum", &maximum.to_string()),
        ]))
    }).transpose()?;
    let agent = find("agent");
    let client = find("client");
    if agent.is_none() && client.is_none() {
        let address = env(store::text(&store::policy()["environment"]["session"]));
        let named = env(store::text(&store::policy()["identity"]["agentEnvironment"]));
        if let Some(record) = address.as_deref().and_then(|address| store::attach(registry, address, time, named.as_deref())) { return Ok(record); }
    }
    let ancestry = if agent.is_some() || client.is_some() || store::has_client_environment(env) { Vec::new() } else { store::system_ancestry(semio_framework_repo_workspace::spawn_command) };
    let mut seed = json!({"agent":agent,"client":client,"ownerPid":owner,"weight":weight,"environment":store::client_environment(env),"ancestry":ancestry});
    if let Some(client) = client.filter(|_| agent.is_none()) {
        seed["connection"] = json!({"client":client,"clientProcess":client_pid.unwrap_or(0),"process":owner.unwrap_or(0)});
    }
    let (derived, anchor) = store::derive(&seed).map_err(|value| store::message(language, "invalidAgent", &[("value", &value)]))?;
    store::open(registry, worktree, derived, anchor, weight, time).map_err(|error| error.to_string())
}

fn render_open(session: Value, time: u64, options: &Options<'_>, language: &str) -> Result<String, String> {
    let created = store::number(&session["openedAtMs"]) >= time;
    let id = store::text(&session["id"]);
    let tree = store::text(&session["worktree"]);
    let address = format!("{tree}.{id}");
    let (sandboxes, temp) = store::paths(&session);
    store::private_directory(&temp).map_err(|error| error.to_string())?;
    let variable = store::text(&store::policy()["environment"]["session"]);
    if options.switches.contains("json") {
        return Ok(serde_json::to_string_pretty(&json!({"version":1,"created":created,"address":address,"session":session,
            "environment":{(variable):address},"paths":{"sandboxes":sandboxes,"temp":temp}})).unwrap());
    }
    let origin = store::message(language, &format!("origin.{}", store::text(&session["agent"]["origin"])), &[]);
    let mut report = store::message(language, if created { "opened" } else { "attached" }, &[
        ("id", id), ("agent", store::text(&session["agent"]["id"])), ("client", store::text(&session["agent"]["client"])), ("origin", &origin),
        ("lane", store::text(&session["resources"]["cargo"]["lane"])), ("tests", &sandboxes.to_string_lossy()),
    ]);
    if options.switches.contains("export") { report.push_str(&format!("\n{variable}={address}")); }
    Ok(report)
}

fn render_status(root: &Path, registry: &Path, worktree: &str, time: u64, options: &Options<'_>, language: &str, env: store::Environment<'_>) -> Result<String, String> {
    let id = requested_id(options, language)?;
    let resolved = if id.is_none() { Some(named_session(registry, worktree, time, &Options::default(), language, env)?) } else { None };
    let id = id.unwrap_or_else(|| store::text(&resolved.as_ref().unwrap()["id"]));
    let rows = store::list(registry, worktree, time, store::alive);
    let live = rows.iter().filter(|row| row["state"] == "live").count();
    let row = rows.into_iter().find(|row| row["session"]["id"] == id)
        .or_else(|| resolved.as_ref().map(|session| json!({"session":session,"state":"live","lastSeenMs":time,"shareBasisPoints":0})))
        .ok_or_else(|| store::message(language, "unknown", &[("id", id)]))?;
    let session = &row["session"];
    let address = format!("{}.{}", store::text(&session["worktree"]), id);
    let (sandboxes, temp) = store::paths(session);
    let token = store::token_exists(registry, session);
    let build: Value = serde_json::from_str(BUILD_POLICY).expect("build policy");
    let lease_path = machine_path(root, [".cache","b","l","m","data"], env);
    let usage = store::usage::read(&address, &lease_path, &sandboxes, time, &build["hostCapacity"]["wait"], env, semio_framework_repo_workspace::spawn_command);
    if options.switches.contains("json") {
        let mut row = row;
        row["version"] = json!(1);
        row["live"] = json!(live);
        row["address"] = json!(address);
        row["paths"] = json!({"sandboxes":sandboxes,"temp":temp});
        row["token"] = json!(token);
        if let Some(usage) = usage { row["usage"] = usage; }
        return Ok(serde_json::to_string_pretty(&row).unwrap());
    }
    let word = |key: &str| store::message(language, key, &[]);
    let field = |key: &str, value: &str| format!("{:26}{value}", word(&format!("field.{key}")) + ":");
    let capability = &session["capability"];
    let expiry = capability["expiresAtMs"].as_u64().map_or_else(|| word("never"), |time| {
        let seconds = semio_framework_repo_metrics::format_rfc3339_utc((time / 1000) as i64);
        format!("{}.{:03}Z", seconds.trim_end_matches('Z'), time % 1000)
    });
    let scopes = store::rows(&capability["scopes"]).iter().map(store::text).collect::<Vec<_>>().join(", ");
    let projects = store::rows(&capability["projects"]).iter().map(store::text).collect::<Vec<_>>().join(", ");
    let projects = if projects.is_empty() { word("everything") } else { projects };
    let owner = store::rows(&session["anchors"]).last().map_or_else(|| word("none.owner"), |row| row["pid"].to_string());
    let budget = store::message(language, "budget", &[
        ("percent", &percentage(&row["shareBasisPoints"])), ("live", &live.to_string()), ("weight", &session["budget"]["weight"].to_string()),
    ]);
    let details = store::message(language, "capability", &[("scopes", &scopes), ("projects", &projects), ("expires", &expiry)]);
    let mut lines = vec![
        field("session", id), field("agent", store::text(&session["agent"]["id"])), field("client", store::text(&session["agent"]["client"])),
        field("origin", &word(&format!("origin.{}", store::text(&session["agent"]["origin"])))),
        field("state", &word(&format!("state.{}", store::text(&row["state"])))),
        field("owner", &owner), field("seen", &last_seen(time, &row["lastSeenMs"], language)),
        field("lane", store::text(&session["resources"]["cargo"]["lane"])), field("bazel", &session["resources"]["bazel"]["preference"].to_string()),
        field("nx", store::text(&session["resources"]["nx"]["namespace"])), field("tests", &sandboxes.to_string_lossy()),
        field("temp", &temp.to_string_lossy()), field("lease", store::text(&session["lease"]["owner"])),
        field("budget", &budget), field("capability", &details), field("token", &word(if token { "tokenIssued" } else { "tokenNone" })),
    ];
    if let Some(usage) = usage {
        for key in ["leases", "grants", "sandboxes"] { lines.push(field(key, &usage[key].to_string())); }
    }
    Ok(lines.join("\n"))
}

fn emit(mut channel: impl Write, run: Option<&mut Run>, record: &str) -> io::Result<()> {
    let line = format!("{record}\n");
    channel.write_all(line.as_bytes())?;
    if let Some(run) = run { run.copy(line.as_bytes()); }
    Ok(())
}

/// 🚦️ Dispatches the native session owner commands and settles the same machine run record as the launcher.
pub fn try_run(args: &[String]) -> Option<i32> {
    let env = |name: &str| std::env::var(name).ok();
    let (command, args_tail) = route(args, &env)?;
    let start = version::start_directory(&env).ok()?;
    let root = match version::paired_root(&start) {
        Ok(root) => root?,
        Err(error) => { eprintln!("{error}"); return Some(2); }
    };
    let result = version::registry(root).and_then(|launcher| {
        let protocol = version::language_protocol(root, &launcher)?;
        let languages = store::rows(&launcher["languages"]);
        version::language(&protocol, languages, args, &env, version::system_languages).map(str::to_owned)
    });
    let mut run = Run::start(root, args, &env);
    let result = result.map_err(|error| (2, error)).and_then(|language| {
        let options = options(&args_tail, &language).map_err(|error| (1, error))?;
        let registry = store::registry(&env);
        let worktree = store::worktree(root);
        let time = store::now();
        match command {
            "list" => Ok(render_list(&registry, &worktree, time, &options, &language)),
            "close" => render_close(root, &registry, &worktree, time, &options, &language, &env),
            "status" => render_status(root, &registry, &worktree, time, &options, &language, &env),
            _ => named_session(&registry, &worktree, time, &options, &language, &env)
                .and_then(|session| render_open(session, time, &options, &language)),
        }.map_err(|error| (1, error))
    });
    let code = match result {
        Ok(report) => match emit(io::stdout().lock(), run.as_mut(), &report) {
            Ok(()) => 0,
            Err(error) if error.kind() == io::ErrorKind::BrokenPipe => 0,
            Err(error) => { eprintln!("{error}"); 1 }
        },
        Err((code, message)) => { let _ = emit(io::stderr().lock(), run.as_mut(), &message); code }
    };
    if let Some(run) = run { run.finish(code); }
    Some(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claims_only_native_session_routes() {
        let args = |words: &[&str]| words.iter().map(|word| (*word).to_string()).collect::<Vec<_>>();
        assert_eq!(route(&args(&["session","list","--all","--json"]), &|_| None), Some(("list", vec!["--all","--json"])));
        assert_eq!(route(&args(&["--language=de","--tool","nx","session","open","--agent=peer"]), &|_| None), Some(("open", vec!["--agent=peer"])));
        assert_eq!(route(&args(&["session","close","--dead"]), &|_| None), Some(("close", vec!["--dead"])));
        assert_eq!(route(&args(&["session","status","--json"]), &|_| None), Some(("status", vec!["--json"])));
        for words in [["session","list","--help"], ["--tool=unknown","session","list"], ["mcp","session","open"]] {
            assert!(route(&args(&words), &|_| None).is_none());
        }
        assert_eq!(options(&["--json=1"], "en").err().unwrap(), "Unknown session option: --json=1");
    }
}
