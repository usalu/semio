//! 🚀️ Confirms the already-running graph host before reporting a warm start.

use super::{Environment, Interrupt, StatusReply, host_policy, identity, io, json, record, remaining, session_store, status_wire, text, transport, version, Duration, Instant, Path, Value};

fn arguments(args: &[String]) -> bool {
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    matches!(args.as_slice(), ["service", "host", "start"]
        | ["--language=en" | "--language=de", "service", "host", "start"]
        | ["--language", "en" | "de", "service", "host", "start"])
}

#[cfg(any(test, target_os = "macos"))]
fn macos_unprotected(root: &Path, home: &Path) -> bool {
    if [root, home].iter().any(|path| !path.is_absolute() || path.to_str().is_none()
        || path.components().collect::<std::path::PathBuf>().as_os_str() != path.as_os_str()) {
        return false;
    }
    let Ok(relative) = root.strip_prefix(home) else { return false; };
    let Some(first) = relative.components().next() else { return true; };
    let Some(first) = first.as_os_str().to_str() else { return false; };
    static CONSENT: std::sync::LazyLock<Value> = std::sync::LazyLock::new(|| serde_json::from_str(include_str!(
        "../../🔐️consent/🚧️blocked/🧬️schema/🔣️.json")).expect("native consent policy"));
    CONSENT["definitions"]["NativeProbePolicy"]["const"]["protectedFolders"].as_array().is_some_and(|folders| {
        !folders.iter().any(|folder| folder.as_str().is_some_and(|folder| folder.eq_ignore_ascii_case(first)))
    })
}

fn unprotected(root: &Path, _env: Environment<'_>) -> bool {
    #[cfg(target_os = "macos")]
    {
        let Some(home) = _env("HOME") else { return false; };
        let home = Path::new(&home);
        macos_unprotected(root, home) &&
            std::fs::canonicalize(home).is_ok_and(|value| value.as_os_str() == home.as_os_str()) &&
            std::fs::canonicalize(root).is_ok_and(|value| value.as_os_str() == root.as_os_str())
    }
    #[cfg(not(target_os = "macos"))]
    { root.is_absolute() }
}

fn started(row: &Value, implementation: &str, root: &str, state: &str, tag: &str, endpoint: &str) -> Option<[(&'static str, Value); 3]> {
    let id = row["id"].as_f64()?;
    let instance = row["instance"].as_str()?;
    let pid = row["pid"].as_f64()?;
    let rss = row["rssMb"].as_f64()?;
    let workspaces = row["workspaces"].as_array()?.len();
    let identity = &row["identity"];
    if row["t"] != "service-status" || id != 1.0 || instance.is_empty()
        || !(1.0..=9_007_199_254_740_991.0).contains(&pid) || pid.fract() != 0.0 || !rss.is_finite()
        || row["implementation"] != implementation || identity["implementation"] != implementation
        || identity["root"] != root || identity["state"] != state || identity["tag"] != tag || identity["endpoint"] != endpoint {
        return None;
    }
    Some([("pid", json!(pid as u64)), ("workspaces", json!(workspaces)), ("megabytes", if rss == 0.0 { json!(0) } else { row["rssMb"].clone() })])
}

fn observe<T>(endpoint: &Path, implementation: &str, timeout: Duration, interrupt: &Interrupt, confirm: impl FnOnce(&Value) -> Option<T>) -> io::Result<Option<T>> {
    let deadline = Instant::now() + timeout;
    let mut held = transport::open_held(endpoint, deadline, interrupt)?;
    let wire = status_wire(implementation);
    let status = transport::host_status(endpoint, wire.as_bytes(), deadline, interrupt, StatusReply::First)?;
    let confirmed = status.as_ref().and_then(confirm);
    remaining(deadline, interrupt)?;
    if confirmed.is_none() || !transport::still_held(&mut held)? { return Ok(None); }
    remaining(deadline, interrupt)?;
    Ok(confirmed)
}

/// 🏁️ Confirms a warm host for the exact unprotected checkout and leaves every other start with its existing owner.
pub fn try_run(args: &[String]) -> Option<i32> {
    if !arguments(args) { return None; }
    let env = |name: &str| std::env::var(name).ok();
    let start = version::start_directory(&env).ok()?;
    if !unprotected(&start, &env) { return None; }
    let paired = version::paired_root(&start).ok()??;
    if !unprotected(paired, &env) { return None; }
    let root = session_store::physical(paired);
    let checkout = identity::checkout(&start)?;
    if checkout != root || !unprotected(&checkout, &env) { return None; }
    let implementation = identity::implementation(&root, &env)?;
    let runtime = identity::runtime(&implementation, &checkout, &env)?;
    let registry = version::registry(&root).ok()?;
    let protocol = version::language_protocol(&root, &registry).ok()?;
    let language = version::language(&protocol, registry["languages"].as_array()?, args, &env, version::system_languages).ok()?;
    let other = match language { "en" => "de", "de" => "en", _ => return None };
    let timeout = Duration::from_millis(host_policy()["statusReplyMilliseconds"].as_u64()?);
    let interrupt = Interrupt::listen().ok()?;
    let reply = observe(&runtime.endpoint, &implementation, timeout, &interrupt, |row| {
        started(row, &implementation, checkout.to_str()?, runtime.state.to_str()?, &runtime.tag, runtime.endpoint.to_str()?)
    });
    let interrupted = reply.as_ref().is_err_and(|error| error.kind() == io::ErrorKind::Interrupted);
    let lines = reply.ok().flatten().map(|fields| {
        [language, other].into_iter().map(|locale| text(locale, "host-started", &fields)).collect()
    });
    if interrupt.finish() || interrupted { return record(&root, args, &env, 130, false, Vec::new()); }
    record(&root, args, &env, 0, false, lines?)
}

#[cfg(test)]
#[path = "../../🧪️tests/🚀️start/🦀️.rs"]
mod tests;
