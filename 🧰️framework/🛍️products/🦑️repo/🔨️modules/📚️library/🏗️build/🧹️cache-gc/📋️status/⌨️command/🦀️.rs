//! 🚪️ Routes ordinary cache status through native ledger and filesystem observations.

use semio_framework_repo_cli_launcher_context as version;
use semio_framework_runtime_language as language;
use semio_framework_repo_cache_status::{self as cache, Outcome};
use semio_framework_repo_cas_status as cas_status;
use semio_framework_repo_cargo_lanes::now_ms;
use semio_framework_repo_cargo_unit_hashes as unit_hashes;
use semio_framework_repo_cargo_unit_hashes_policy as unit_policy;
use std::{io::{BufRead,Write},sync::LazyLock};

static PROCESS_TEXTS: LazyLock<serde_json::Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../../../../../../🔨️modules/🏃️process/📖️texts/🔣️.json")).expect("authored process texts"));

fn refusal(locale:&str,message:&str)->i32 {
    let digest=semio_framework_hash::sha256_hex(format!("Error\n{message}").as_bytes());
    let text=|key|PROCESS_TEXTS["messages"][key][locale].as_str().expect("authored process message");
    eprintln!("{}",language::expand(text("error.internal"),&[("message",message),("reference",&digest[..8])]));
    eprintln!("{}",language::expand(text("execution.child-failed"),&[("label","repository:command"),("status","1")]));
    1
}

/// 🏺 Collects the area `cargo-unit-hashes` natively: alone when it is the selected area, first when `repo cache gc` collects every area (the other areas follow with their owners).
fn collect_unit_hashes(root: &std::path::Path, language: &str, parsed: Result<unit_hashes::Request, ()>, cancelled: &(dyn Fn() -> bool + Sync)) -> Option<i32> {
    let Ok(request) = parsed else { eprintln!("{}", unit_policy::say("mixed", language, &[("area", unit_policy::area().to_owned())])); return Some(2); };
    let store = request.store.as_deref().map_or_else(|| unit_policy::store(root), std::path::PathBuf::from);
    if request.sample { unit_hashes::fill::sample(&store, true); return Some(0); }
    if request.watch {
        let report = |line: &str| eprintln!("{line}");
        let outcome = unit_hashes::watch::serve(&store, request.capacity_bytes, language, cancelled, &report);
        return Some(if matches!(outcome, unit_hashes::watch::Watch::Done { reason: "cancelled", .. }) { 130 } else { 0 });
    }
    if request.lease {
        let stdin = std::io::stdin();
        let mut read = || { let mut line = String::new(); (stdin.lock().read_line(&mut line).ok()? > 0).then_some(line) };
        let emit = |event: serde_json::Value| { let mut out = std::io::stdout().lock(); let _ = writeln!(out, "{event}"); let _ = out.flush(); };
        return Some(unit_hashes::lease::serve(&store, language, cancelled, &mut read, &emit));
    }
    if request.request {
        let stdin = std::io::stdin();
        let ask = || {
            { let mut out = std::io::stdout().lock(); let _ = writeln!(out, "{}", unit_hashes::reclaim::ask_line()); let _ = out.flush(); }
            let mut line = String::new();
            (stdin.lock().read_line(&mut line).ok()? > 0).then_some(())?;
            unit_hashes::reclaim::parse_answer(&line)
        };
        let report = |line: &str| eprintln!("{line}");
        return Some(match unit_hashes::reclaim::serve(&store, language, cancelled, &ask, &report) {
            Ok(done) => { let _ = writeln!(std::io::stdout().lock(), "{}", unit_hashes::reclaim::result_line(&done)); 0 }
            Err(unit_hashes::reclaim::Cancelled) => 130,
        });
    }
    let progress = |done: usize, total: usize, _: &str| eprintln!("[script] cache:{}:{}/{}", unit_policy::area(), done + 1, total);
    if !request.dry_run {
        let host = semio_framework_repo_cas_reclaim::Store::host();
        let workspace = unit_hashes::retire::workspace_of(&store, None);
        let ask = semio_framework_repo_cargo_gc_once::Ask { u_root: &store, capacity_bytes: request.capacity_bytes, demand_bytes: request.reclaim_bytes.unwrap_or(0), now_ms: now_ms(), workspace: workspace.as_deref(), mode: "enforce", store: &host, cancelled, progress: &progress };
        return match semio_framework_repo_cargo_gc_once::collect_once(&ask) {
            semio_framework_repo_cargo_gc_once::Once::Running => { let _ = writeln!(std::io::stdout().lock(), "{}", unit_policy::say("collectRunning", language, &[("area", unit_policy::area().to_owned())])); if request.bytes { let _ = writeln!(std::io::stdout().lock(), "{}", semio_framework_repo_cargo_gc_once::RUNNING_LINE); } request.only.then_some(0) }
            semio_framework_repo_cargo_gc_once::Once::Done(done) => {
                let applied = semio_framework_repo_cargo_gc_once::applied_line(&done);
                let collection = done.collection;
                let _ = writeln!(std::io::stdout().lock(), "{}", unit_policy::say("collectRetired", language, &[("area", unit_policy::area().to_owned()), ("retired", done.retired.to_string()), ("entries", done.pruned.entries.to_string())]));
                let _ = writeln!(std::io::stdout().lock(), "{}", unit_hashes::render_collection(&collection, language));
                if request.bytes { let _ = writeln!(std::io::stdout().lock(), "{}\n{applied}", unit_hashes::bytes_line(&collection)); }
                let stopped = collection.temporaries.cancelled || collection.hashes.cancelled || collection.budget.as_ref().is_some_and(|report| report.cancelled) || collection.runs.as_ref().is_some_and(|report| report.cancelled) || collection.targets.cancelled;
                if stopped { Some(130) } else { request.only.then_some(0) }
            }
        };
    }
    let options = unit_hashes::Options { dry_run: request.dry_run, now_ms: now_ms(), cancelled, progress: &progress };
    let collection = unit_hashes::collect(&store, request.reclaim_bytes.unwrap_or(0), request.capacity_bytes, &options);
    let _ = writeln!(std::io::stdout().lock(), "{}", unit_hashes::render_collection(&collection, language));
    if request.bytes { let _ = writeln!(std::io::stdout().lock(), "{}", unit_hashes::bytes_line(&collection)); }
    let stopped = collection.temporaries.cancelled || collection.hashes.cancelled || collection.budget.as_ref().is_some_and(|report| report.cancelled) || collection.runs.as_ref().is_some_and(|report| report.cancelled) || collection.targets.cancelled;
    if stopped { Some(130) } else { request.only.then_some(0) }
}

/// 🚫️ Refuses the former lease spelling before any native or script selection.
pub fn legacy_cache_lease_v1(args: &[String]) -> bool {
    let Some(mut at) = version::build_operation_index(args) else { return false; };
    if args[at] == "build" { let Some(next) = version::build_operation_index(&args[at+1..]) else { return false; }; at += next+1; }
    if args[at] != "cache" { return false; }
    let tail = &args[at+1..];
    version::build_operation_index(tail).is_some_and(|command| tail[command] == "gc" && tail[command+1..].iter().any(|word| word == "--lease" || word.starts_with("--lease=")))
}

/// 🔍️ Uses the shallow ledger owner when the public options and observation are available.
pub fn try_run(args: &[String]) -> Option<i32> {
    if legacy_cache_lease_v1(args) {
        eprintln!("The cache gc --lease route is not supported. / Der Pfad cache gc --lease wird nicht unterstützt.");
        return Some(2);
    }
    route(args).or_else(|| unit_hashes::lease::asked(args).then(unit_hashes::lease::refuse_unavailable))
}

fn route(args: &[String]) -> Option<i32> {
    let allowed_prefix = |words:&[String]| !words.iter().any(|arg| matches!(arg.split_once('=').map_or(arg.as_str(), |(name,_)|name), "--tool"|"--graph-policy"|"--workers"|"--service"));
    let at = version::build_operation_index(args)?; if !allowed_prefix(&args[..at]) { return None; }
    let tail = if args[at] == "build" { &args[at+1..] } else { &args[at..] };
    let command = version::build_operation_index(tail)?;
    if tail.get(command)?.as_str() != "cache" || !allowed_prefix(&tail[..command]) { return None; }
    let tail = &tail[command+1..]; if !allowed_prefix(tail) { return None; }
    let cas = if tail.iter().any(|word| word == "cas") {
        let (mut flags, mut words) = (Vec::new(), tail.iter());
        while let Some(word) = words.next() {
            if word == "--" { flags.extend(std::iter::once(word.clone()).chain(words.cloned())); break; }
            if word == "--language" { words.next(); } else if !word.starts_with("--language=") { flags.push(word.clone()); }
        }
        cas_status::parse(&flags)
    } else { None };
    let (request, hashes) = (cache::parse(tail), unit_hashes::parse(tail));
    if request.is_none() && cas.is_none() && hashes.is_none() { return None; }
    let env = |name: &str| std::env::var(name).ok();
    let start = version::start_directory(&env).ok()?; let root = version::required_root(&start).ok()?;
    let registry = version::registry(root).ok()?; let protocol = version::language_protocol(root,&registry).ok()?;
    let lang = version::language(&protocol,registry["languages"].as_array()?,args,&env,version::system_languages).ok()?;
    let cancelled = version::observe_cancellation()?; if let Some(parsed) = hashes { return collect_unit_hashes(root, lang, parsed, &cancelled); }
    let outcome = if let Some(request) = cas {
        match request {
            Ok(request) if cas_status::supports_workspace(root) => cas_status::run(request,lang,&cancelled),
            Ok(_) => return None,
            Err(error) => return Some(refusal(lang,error)),
        }
    } else {
        let request = match request? { Ok(request)=>request,Err(error)=>return Some(refusal(lang,&error)) };
        let home = std::env::home_dir()?;
        let progress=|stage:&str,entries:u64| { eprintln!("[script] cache:status:{stage} ({entries})"); };
        cache::run_with_progress(root,&home,&request,lang,&cancelled,&progress)
    };
    match outcome {
        Outcome::Output(output) => Some(i32::from(writeln!(std::io::stdout().lock(),"{output}").is_err())),
        Outcome::Cancelled(message) => { let _ = writeln!(std::io::stdout().lock(),"{message}"); Some(130) }
        Outcome::Refused(message) => Some(refusal(lang,&message)),
        Outcome::Unavailable => None,
    }
}

#[cfg(test)]
mod lease_route_tests {
    use super::*;

    #[test]
    fn old_lease_is_refused_before_any_collection() {
        for words in [vec!["cache", "gc", "--area=cargo-unit-hashes", "--lease"], vec!["cache", "gc", "--lease"], vec!["--tool=nx", "cache", "gc", "--lease"]] {
            let args: Vec<String> = words.into_iter().map(str::to_owned).collect();
            assert_eq!(try_run(&args), Some(2));
        }
    }
}
