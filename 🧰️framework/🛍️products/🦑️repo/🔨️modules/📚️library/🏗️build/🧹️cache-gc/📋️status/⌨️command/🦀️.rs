//! 🚪️ Routes ordinary cache status through native ledger and filesystem observations.

use super::{entrypoint, language, script_runtime, version};
use semio_framework_repo_cache_status::{self as cache, Outcome};
use semio_framework_repo_cas_status as cas_status;
use std::{io::Write,sync::LazyLock};

static PROCESS_TEXTS: LazyLock<serde_json::Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../../../../../../🔨️modules/🏃️process/📖️texts/🔣️.json")).expect("authored process texts"));

fn refusal(locale:&str,message:&str)->i32 {
    let digest=semio_framework_hash::sha256_hex(format!("Error\n{message}").as_bytes());
    let text=|key|PROCESS_TEXTS["messages"][key][locale].as_str().expect("authored process message");
    eprintln!("{}",language::expand(text("error.internal"),&[("message",message),("reference",&digest[..8])]));
    eprintln!("{}",language::expand(text("execution.child-failed"),&[("label","repository:command"),("status","1")]));
    1
}

/// 🔍️ Uses the shallow ledger owner when the public options and observation are available.
pub fn try_run(args: &[String]) -> Option<i32> {
    let allowed_prefix = |words:&[String]| {
        !words.iter().any(|arg| matches!(arg.split_once('=').map_or(arg.as_str(), |(name,_)|name), "--tool"|"--graph-policy"|"--workers"|"--service"))
    };
    let at = entrypoint::build_operation_index(args)?;
    if !allowed_prefix(&args[..at]) { return None; }
    let tail = if args[at] == "build" { &args[at+1..] } else { &args[at..] };
    let command = entrypoint::build_operation_index(tail)?;
    if tail.get(command)?.as_str() != "cache" || !allowed_prefix(&tail[..command]) { return None; }
    let tail = &tail[command+1..];
    if !allowed_prefix(tail) { return None; }
    let cas = if tail.iter().any(|word| word == "cas") {
        let mut flags = Vec::new();
        let mut words = tail.iter();
        while let Some(word) = words.next() {
            if word == "--" { flags.extend(std::iter::once(word.clone()).chain(words.cloned())); break; }
            if word == "--lang" { words.next(); continue; }
            if !word.starts_with("--lang=") { flags.push(word.clone()); }
        }
        cas_status::parse(&flags)
    } else { None };
    let request = cache::parse(tail);
    if request.is_none() && cas.is_none() { return None; }
    let env = |name: &str| std::env::var(name).ok();
    let start = version::start_directory(&env).ok()?;
    let root = version::required_root(&start).ok()?;
    let registry = version::registry(root).ok()?;
    let protocol = version::language_protocol(root,&registry).ok()?;
    let lang = version::language(&protocol,registry["languages"].as_array()?,args,&env,version::system_languages).ok()?;
    let cancelled = script_runtime::observe_cancellation()?;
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
