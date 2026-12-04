//! 🪪️ Native ownership of the shared agent-session registry.

use serde_json::{json, Value};
use std::fs::{self, DirBuilder, File, FileTimes, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("agent-session schema"));
pub(crate) type Environment<'a> = &'a dyn Fn(&str) -> Option<String>;

pub(crate) fn policy() -> &'static Value { &SCHEMA["definitions"]["Policy"]["const"] }
pub(crate) fn text(value: &Value) -> &str { value.as_str().unwrap_or_default() }
pub(crate) fn rows(value: &Value) -> &[Value] { value.as_array().map(Vec::as_slice).unwrap_or_default() }
pub(crate) fn number(value: &Value) -> u64 { value.as_u64().unwrap_or_default() }
pub(crate) fn milliseconds(time: SystemTime) -> u64 { time.duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as u64 }
pub(crate) fn now() -> u64 { milliseconds(SystemTime::now()) }

pub(crate) fn message(language: &str, key: &str, pairs: &[(&str, &str)]) -> String {
    let template = text(&SCHEMA["definitions"]["Messages"]["const"][language][key]);
    pairs.iter().fold(template.to_owned(), |message, (name, value)| message.replace(&format!("{{{name}}}"), value))
}

fn digest(parts: &[&str]) -> String {
    let prefix = text(&policy()["identity"]["domain"]);
    semio_framework_hash::sha256_hex(format!("{prefix}\0{}", parts.join("\0")).as_bytes())
}

pub(crate) fn physical(path: &Path) -> PathBuf {
    let path = path.canonicalize().or_else(|_| std::path::absolute(path)).unwrap_or_else(|_| path.to_owned());
    #[cfg(windows)]
    {
        let value = path.to_string_lossy();
        if let Some(unc) = value.strip_prefix(r"\\?\UNC\") { return PathBuf::from(format!(r"\\{unc}")); }
        if let Some(drive) = value.strip_prefix(r"\\?\") { return PathBuf::from(drive); }
    }
    path
}

pub(crate) fn worktree(root: &Path) -> String {
    let mut name = physical(root).to_string_lossy().replace('\\', "/");
    if cfg!(any(windows, target_os = "macos")) { name = name.to_lowercase(); }
    digest(&["worktree", &name])[..number(&policy()["store"]["worktreeCharacters"]) as usize].into()
}

pub(crate) fn registry(env: Environment<'_>) -> PathBuf {
    if let Some(root) = env(text(&policy()["environment"]["registry"])).filter(|value| !value.is_empty()) { return root.into(); }
    cache(env).join(text(&policy()["store"]["folder"]))
}

pub(crate) fn cache(env: Environment<'_>) -> PathBuf {
    let home = std::env::home_dir().unwrap_or_default();
    let base = if cfg!(windows) { env("LOCALAPPDATA").map_or_else(|| home.join("AppData/Local"), PathBuf::from) }
        else if cfg!(target_os = "macos") { home.join("Library/Caches") }
        else { env("XDG_CACHE_HOME").map(PathBuf::from).filter(|path| path.is_absolute()).unwrap_or_else(|| home.join(".cache")) };
    base.join("semio")
}

fn pattern(value: &str, pattern: &str) -> bool {
    let bytes = value.as_bytes();
    match pattern {
        "^[0-9a-f]{12}$" => bytes.len() == 12 && bytes.iter().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')),
        "^[a-z][a-z0-9]{0,11}$" => bytes.len() <= 12 && bytes.first().is_some_and(u8::is_ascii_lowercase)
            && bytes.iter().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit()),
        "^[A-Za-z0-9._-]{1,64}$" => (1..=64).contains(&bytes.len())
            && bytes.iter().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-')),
        "^[A-Za-z0-9_-]{8,32}$" | "^[A-Za-z0-9_-]{22}$" => {
            let length = if pattern.ends_with("{22}$") { bytes.len() == 22 } else { (8..=32).contains(&bytes.len()) };
            length && bytes.iter().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
        }
        "^[A-Za-z0-9._:-]{1,128}$" => (1..=128).contains(&bytes.len())
            && bytes.iter().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b':' | b'-')),
        "^[^\\s]{1,200}$" => (1..=200).contains(&value.chars().count()) && !value.chars().any(|character| character.is_whitespace() || character=='\u{feff}'),
        "^[^\\u0000-\\u001F\\u007F-\\u009F]{1,120}$" => (1..=120).contains(&value.chars().count()) && !value.chars().any(char::is_control),
        "^[a-z][a-z0-9-]*$" => bytes.first().is_some_and(u8::is_ascii_lowercase)
            && bytes.iter().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || *byte == b'-'),
        "^[^\\p{Cc}]{1,120}$" => (1..=120).contains(&value.chars().count()) && !value.chars().any(char::is_control),
        "^[0-9a-f]{12}\\.[a-z][a-z0-9]{0,11}$" => address_parts(value).is_some(),
        _ => false,
    }
}

fn valid(value: &Value, rule: &Value) -> bool { validates(value, rule, &SCHEMA) }

pub(crate) fn validates(value: &Value, rule: &Value, document: &Value) -> bool {
    if let Some(reference) = rule["$ref"].as_str() {
        return reference.strip_prefix('#').and_then(|pointer| document.pointer(pointer)).is_some_and(|rule| validates(value, rule, document));
    }
    if rule.get("const").is_some_and(|expected| value != expected) || rule["enum"].as_array().is_some_and(|choices| !choices.contains(value)) {
        return false;
    }
    if let Some(choices) = rule["anyOf"].as_array() {
        return choices.iter().any(|rule| validates(value, rule, document));
    }
    let type_value = &rule["type"];
    if let Some(types) = type_value.as_array() {
        return types.iter().any(|kind| {
            let mut rule = rule.clone();
            rule["type"] = kind.clone();
            validates(value, &rule, document)
        });
    }
    match text(type_value) {
        "object" => value.as_object().is_some_and(|fields| {
            let properties = &rule["properties"];
            rows(&rule["required"]).iter().all(|key| fields.contains_key(text(key)))
                && rule["maxProperties"].as_u64().is_none_or(|maximum|fields.len() as u64<=maximum)
                && fields.iter().all(|(key,value)| {
                    if let Some(names)=rule.get("propertyNames") {
                        if names["pattern"].as_str().is_some_and(|expression|!pattern(key,expression)){return false;}
                    }
                    properties.get(key).or_else(||rule["additionalProperties"].is_object().then_some(&rule["additionalProperties"]))
                        .map_or(rule["additionalProperties"] != false, |rule| validates(value,rule,document))
                })
        }),
        "array" => value.as_array().is_some_and(|items| {
            rule["maxItems"].as_u64().is_none_or(|maximum| items.len() as u64 <= maximum)
                && items.iter().all(|item| validates(item, &rule["items"], document))
                && (rule["uniqueItems"] != true || items.iter().enumerate().all(|(index, item)| !items[..index].contains(item)))
        }),
        "string" => value.as_str().is_some_and(|value| {
            let length = value.encode_utf16().count() as u64;
            rule["minLength"].as_u64().is_none_or(|minimum| length >= minimum)
                && rule["maxLength"].as_u64().is_none_or(|maximum| length <= maximum)
                && rule["pattern"].as_str().is_none_or(|expression| pattern(value, expression))
        }),
        "integer" => value.as_f64().is_some_and(|value| value.fract() == 0.0
            && rule["minimum"].as_f64().is_none_or(|minimum| value >= minimum)
            && rule["maximum"].as_f64().is_none_or(|maximum| value <= maximum)),
        "number" => value.as_f64().is_some_and(|value| rule["minimum"].as_f64().is_none_or(|minimum| value >= minimum)
            && rule["maximum"].as_f64().is_none_or(|maximum| value <= maximum)),
        "boolean" => value.is_boolean(),
        "null" => value.is_null(),
        _ => true,
    }
}

pub(crate) fn address_parts(address: &str) -> Option<(&str, &str)> {
    let (tree, id) = address.split_once('.')?;
    (pattern(tree, "^[0-9a-f]{12}$") && pattern(id, "^[a-z][a-z0-9]{0,11}$")).then_some((tree, id))
}

pub(crate) fn read(registry: &Path, worktree: &str, id: &str) -> Option<Value> {
    if !pattern(worktree, "^[0-9a-f]{12}$") || !pattern(id, "^[a-z][a-z0-9]{0,11}$") { return None; }
    let value: Value = serde_json::from_slice(&fs::read(registry.join(worktree).join(format!("{id}.json"))).ok()?).ok()?;
    (value["id"] == id && value["worktree"] == worktree && valid(&value, &SCHEMA["definitions"]["AgentSession"])).then_some(value)
}

pub(crate) fn trees(registry: &Path) -> Vec<String> {
    fs::read_dir(registry).into_iter().flatten().filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| pattern(name, "^[0-9a-f]{12}$")).collect()
}

/// 📊️ Visits bounded physical session publications and reports their observed activity.
pub(crate) fn visit_capacity(registry:&Path,now:u64,maximum:usize,cancelled:&dyn Fn()->bool,
    read:&dyn Fn(&Path)->Option<Value>,needed:&dyn Fn(&str,&str)->bool,visit:&mut dyn FnMut(&Value,&str,bool))->Option<()> {
    let mut budget=maximum;
    let idle_milliseconds=number(&policy()["liveness"]["idleSeconds"])*1000;
    for tree in fs::read_dir(registry).into_iter().flatten().filter_map(Result::ok) {
        if cancelled(){return None;}
        budget=budget.checked_sub(1)?;
        let name=tree.file_name();
        let Some(worktree)=name.to_str().filter(|name|pattern(name,"^[0-9a-f]{12}$"))else{continue};
        if !tree.file_type().is_ok_and(|kind|kind.is_dir()){continue;}
        for entry in fs::read_dir(tree.path()).into_iter().flatten().filter_map(Result::ok) {
            if cancelled(){return None;}
            budget=budget.checked_sub(1)?;
            let name=entry.file_name();
            let Some(id)=name.to_str().and_then(|name|name.strip_suffix(".json")).filter(|id|session_id(id))else{continue};
            let last_seen=modified(&tree.path().join(format!("{id}.seen")));
            if last_seen.is_some_and(|last|now.saturating_sub(last)>idle_milliseconds)&&!needed(worktree,id){continue;}
            let Some(session)=read(&entry.path()).filter(|row|row["id"]==id&&row["worktree"]==worktree&&valid(row,&SCHEMA["definitions"]["AgentSession"]))else{continue};
            let live=now.saturating_sub(last_seen.unwrap_or_else(||number(&session["openedAtMs"])))<=idle_milliseconds;
            visit(&session,worktree,live);
        }
    }
    Some(())
}

fn modified(path: &Path) -> Option<u64> {
    let modified = fs::metadata(path).ok()?.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    Some(registry_milliseconds(modified))
}

fn registry_milliseconds(time: Duration) -> u64 {
    (time.as_secs() as f64 * 1000.0 + f64::from(time.subsec_nanos()) / 1_000_000.0).floor() as u64
}

fn state(seconds: f64, anchor: bool) -> &'static str {
    let rules = &policy()["liveness"];
    if seconds <= number(&rules["idleSeconds"]) as f64 { "live" }
    else if (anchor && seconds <= number(&rules["anchoredSeconds"]) as f64) || seconds <= number(&rules["collectSeconds"]) as f64 { "idle" }
    else { "gone" }
}

fn shares(items: &[(&str, u64)]) -> std::collections::BTreeMap<String, u64> {
    share_amounts(items, number(&policy()["resources"]["shareBasisPoints"]))
}

/// 🥧️ Apportions an authored whole among weighted session or agent identifiers.
pub(crate) fn share_amounts(items: &[(&str, u64)], whole:u64) -> std::collections::BTreeMap<String, u64> {
    let total: u64 = items.iter().map(|(_, weight)| weight).sum();
    if total == 0 { return Default::default(); }
    let mut ranked: Vec<_> = items.iter().map(|(id, weight)| (*id, weight * whole / total, weight * whole % total)).collect();
    let mut left = whole - ranked.iter().map(|(_, floor, _)| floor).sum::<u64>();
    ranked.sort_by(|left, right| right.2.cmp(&left.2).then(left.0.cmp(right.0)));
    ranked.into_iter().map(|(id, mut floor, remainder)| {
        if left > 0 && remainder > 0 { floor += 1; left -= 1; }
        (id.to_owned(), floor)
    }).collect()
}

pub(crate) fn list(registry: &Path, worktree: &str, now: u64, alive: impl Fn(u64) -> bool) -> Vec<Value> {
    let mut ids: Vec<_> = fs::read_dir(registry.join(worktree)).into_iter().flatten().filter_map(Result::ok)
        .filter_map(|entry| entry.file_name().to_str()?.strip_suffix(".json").map(str::to_owned)).collect();
    ids.sort();
    let sessions: Vec<_> = ids.iter().filter_map(|id| {
        let session = read(registry, worktree, id)?;
        let (last, state) = activity(registry, &session, now, &alive);
        Some((session, last, state))
    }).collect();
    let live: Vec<_> = sessions.iter().filter(|(_, _, state)| *state == "live")
        .map(|(session, _, _)| (text(&session["id"]), number(&session["budget"]["weight"]))).collect();
    let shares = shares(&live);
    sessions.into_iter().map(|(session, last, state)| {
        let share = shares.get(text(&session["id"])).copied().unwrap_or(0);
        json!({"session":session, "lastSeenMs":last, "state":state, "shareBasisPoints":share})
    }).collect()
}

fn activity(registry: &Path, session: &Value, time: u64, alive: impl Fn(u64) -> bool) -> (u64, &'static str) {
    let directory = registry.join(text(&session["worktree"]));
    let id = text(&session["id"]);
    let last = modified(&directory.join(format!("{id}.seen"))).unwrap_or_else(|| number(&session["openedAtMs"]));
    let age = time.saturating_sub(last) as f64 / 1000.0;
    (last, state(age, rows(&session["anchors"]).iter().any(|anchor| alive(number(&anchor["pid"])))))
}

#[cfg(unix)]
pub(crate) fn alive(pid: u64) -> bool {
    unsafe extern "C" { fn kill(pid: i32, signal: i32) -> i32; }
    i32::try_from(pid).ok().filter(|pid| *pid > 0).is_some_and(|pid| unsafe { kill(pid, 0) == 0 } || io::Error::last_os_error().kind() == io::ErrorKind::PermissionDenied)
}

#[cfg(windows)]
pub(crate) fn alive(pid: u64) -> bool {
    use std::ffi::c_void;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut c_void;
        fn CloseHandle(handle: *mut c_void) -> i32;
        fn GetExitCodeProcess(handle: *mut c_void, code: *mut u32) -> i32;
    }
    u32::try_from(pid).ok().filter(|pid| *pid > 0).is_some_and(|pid| unsafe {
        let handle = OpenProcess(0x1000, 0, pid);
        if handle.is_null() { return io::Error::last_os_error().kind() == io::ErrorKind::PermissionDenied; }
        let mut code = 0;
        let running = GetExitCodeProcess(handle, &mut code) == 0 || code == 259;
        CloseHandle(handle);
        running
    })
}

#[cfg(not(any(unix, windows)))]
pub(crate) fn alive(_: u64) -> bool { false }

fn sanitize(raw: &str) -> String {
    raw.chars().take(64).map(|character| {
        if character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-') { character } else { '_' }
    }).collect()
}

fn clients() -> &'static [Value] { rows(&policy()["identity"]["clients"]) }

fn client(raw: &str, fallback: &'static str) -> &'static str {
    let raw = raw.to_lowercase();
    clients().iter().map(|row| text(&row["id"])).find(|id| raw.contains(id)).unwrap_or(fallback)
}

fn client_process(raw: &str) -> Option<&'static str> {
    let command = raw.trim();
    let (executable, rest) = if let Some((executable, rest)) = command.strip_prefix('"').and_then(|command| command.split_once('"')) {
        (executable, rest.trim_start())
    } else {
        command.split_once(char::is_whitespace).unwrap_or((command, ""))
    };
    let executable = executable.rsplit(['/', '\\']).next().unwrap_or_default().to_lowercase();
    let executable = executable.strip_suffix(".exe").unwrap_or(&executable);
    let subject = if rows(&policy()["identity"]["interpreters"]).iter().any(|name| name == executable) {
        rest.split_whitespace().find(|word| !word.starts_with('-'))?.to_lowercase()
    } else {
        executable.to_owned()
    };
    clients().iter().map(|row| text(&row["id"])).filter_map(|id| subject.find(id).map(|position| (position, id)))
        .min_by_key(|(index, _)| *index).map(|(_, id)| id)
}

fn identity(seed: &Value) -> Result<(Value, Option<Value>), String> {
    let rules = &policy()["identity"];
    if let Some(raw) = seed["agent"].as_str() {
        let id = sanitize(raw);
        if id.is_empty() { return Err(raw.into()); }
        let (client, origin) = if seed["origin"] == "service" { ("service", "service") }
            else { (seed["client"].as_str().map_or("human", |raw| client(raw, "mcp")), "explicit") };
        return Ok((json!({"id":id,"client":client,"origin":origin}), None));
    }
    for row in clients() {
        let Some(variable) = row["environment"].as_str() else { continue };
        if let Some(value) = seed["environment"][variable].as_str().filter(|value| !value.is_empty()) {
            return Ok((json!({"id":sanitize(value),"client":row["id"],"origin":"environment"}), None));
        }
    }
    if let Some(connection) = seed["connection"].as_object() {
        let raw = connection.get("client").map(text).unwrap_or_default();
        let base = sanitize(&raw.to_lowercase());
        let base: String = base.chars().take(number(&rules["connectionNameCharacters"]) as usize).collect();
        let stem = if base.is_empty() { "agent" } else { &base };
        let client_pid = connection.get("clientProcess").map(number).unwrap_or(0).to_string();
        let owner_pid = connection.get("process").map(number).unwrap_or(0).to_string();
        let digest = digest(&["connection", raw, &client_pid, &owner_pid]);
        let id = format!("{stem}-{}", &digest[..number(&rules["digestCharacters"]) as usize]);
        return Ok((json!({"id":id,"client":client(raw,"mcp"),"origin":"connection"}),None));
    }
    if let Some((ancestor, client)) = rows(&seed["ancestry"]).iter().find_map(|row| client_process(text(&row["command"])).map(|client| (row, client))) {
        let pid = number(&ancestor["pid"]);
        let started = text(&ancestor["started"]);
        let digest = digest(&["process", &pid.to_string(), started]);
        let id = format!("{client}-{}", &digest[..number(&rules["digestCharacters"]) as usize]);
        return Ok((json!({"id":id,"client":client,"origin":"process"}), Some(json!({"pid":pid,"started":started}))));
    }
    Ok((json!({"id":rules["defaultAgent"],"client":"human","origin":"default"}), None))
}

fn digest_number(parts: &[&str]) -> u64 { u64::from_str_radix(&digest(parts)[..12], 16).expect("hex digest") }

fn base36(mut value: u64) -> String {
    let digits = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut result = Vec::new();
    loop {
        result.push(digits[(value % 36) as usize]);
        value /= 36;
        if value == 0 { break; }
    }
    result.reverse();
    String::from_utf8(result).expect("ASCII digits")
}

pub(crate) fn derive(seed: &Value) -> Result<(Value, Option<Value>), String> {
    let (agent, anchor) = identity(seed)?;
    let name = text(&agent["id"]);
    let identity = &policy()["identity"];
    let rules = &policy()["resources"];
    let id = if name == text(&identity["defaultAgent"]) { text(&identity["defaultSession"]).to_owned() }
        else { format!("a{}", base36(digest_number(&["session", name])).chars().take(10).collect::<String>()) };
    let namespace = digest(&["nx", &id]);
    let test_root = id.chars().take(number(&rules["testsRootCharacters"]) as usize).collect::<String>();
    let agent_prefix = name.chars().take(number(&rules["leaseOwnerAgentCharacters"]) as usize).collect::<String>();
    let weight = seed["weight"].as_u64().unwrap_or_else(|| number(&rules["weight"]["default"]));
    let anchor = anchor.or_else(|| seed["ownerPid"].as_u64().map(|pid| json!({"pid":pid,"started":""})));
    Ok((json!({
        "version":policy()["version"], "id":id, "agent":agent,
        "resources":{"cargo":{"lane":id}, "bazel":{"preference":digest_number(&["bazel",&id]) % number(&rules["bazelPreferenceModulus"])},
            "nx":{"namespace": &namespace[..number(&rules["nxNamespaceCharacters"]) as usize]}, "tests":{"root":test_root}},
        "lease":{"owner":format!("{agent_prefix}/{id}")}, "budget":{"weight":weight},
        "capability":{"scopes":rules["defaultScopes"],"projects":[]}
    }), anchor))
}

pub(crate) fn private_directory(path: &Path) -> io::Result<()> {
    let mut builder = DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(path)
}

pub(crate) fn atomic(path: &Path, bytes: &[u8], mode: u32) -> io::Result<()> {
    let mut temporary = path.as_os_str().to_os_string();
    temporary.push(format!(".{}.tmp", std::process::id()));
    let temporary = PathBuf::from(temporary);
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, mode);
    #[cfg(not(unix))]
    let _ = mode;
    let mut file = options.open(&temporary)?;
    let written = file.write_all(bytes);
    drop(file);
    let result = written.and_then(|_| fs::rename(&temporary, path));
    if result.is_err() { let _ = fs::remove_file(temporary); }
    result
}

struct Lock(PathBuf);

impl Drop for Lock {
    fn drop(&mut self) { let _ = fs::remove_dir(&self.0); }
}

fn lock(path: PathBuf) -> io::Result<Lock> {
    let deadline = Instant::now() + Duration::from_secs(5);
    let stale = number(&policy()["liveness"]["lockStaleMilliseconds"]);
    let mut builder = DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    loop {
        match builder.create(&path) {
            Ok(()) => return Ok(Lock(path)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                if modified(&path).is_some_and(|modified| now().saturating_sub(modified) > stale) {
                    let _ = fs::remove_dir(&path);
                }
                if Instant::now() >= deadline { return Err(io::Error::new(io::ErrorKind::TimedOut, "Agent session is locked")); }
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(error) => return Err(error),
        }
    }
}

fn touch(path: &Path, time: u64, force: bool) {
    if fs::symlink_metadata(path).is_ok_and(|metadata| !metadata.is_file()) { return; }
    if !force && modified(path).is_some_and(|before| time.saturating_sub(before) < number(&policy()["liveness"]["touchSeconds"]) * 1000) { return; }
    if !path.exists() {
        let _ = OpenOptions::new().write(true).create_new(true).open(path);
    }
    if let Ok(file) = File::options().write(true).open(path) {
        let instant = UNIX_EPOCH + Duration::from_millis(time);
        let _ = file.set_times(FileTimes::new().set_modified(instant).set_accessed(instant));
    }
}

fn ledger(directory: &Path, time: u64, event: &str, session: &Value, reason: Option<&str>, pid: Option<u32>) {
    if let Ok(mut ledger) = OpenOptions::new().append(true).create(true).open(directory.join("ledger.jsonl")) {
        let mut row = json!({"version":1,"atMs":time,"event":event,"session":session["id"],"agent":session["agent"]["id"]});
        if let Some(reason) = reason { row["reason"] = json!(reason); }
        if let Some(pid) = pid { row["pid"] = json!(pid); }
        let _ = ledger.write_all(format!("{row}\n").as_bytes());
    }
}

pub(crate) fn attach(registry: &Path, address: &str, time: u64) -> Option<Value> {
    let (tree, id) = address_parts(address)?;
    let record = read(registry, tree, id)?;
    touch(&registry.join(tree).join(format!("{id}.seen")), time, false);
    Some(record)
}

pub(crate) fn open(registry: &Path, worktree: &str, mut derived: Value, anchor: Option<Value>, weight: Option<u64>, time: u64) -> io::Result<Value> {
    let id = text(&derived["id"]).to_owned();
    if !pattern(&id, "^[a-z][a-z0-9]{0,11}$") || !pattern(worktree, "^[0-9a-f]{12}$") {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "Agent session identity required"));
    }
    let directory = registry.join(worktree);
    private_directory(&directory)?;
    let _lock = lock(directory.join(format!("{id}.lock")))?;
    let existing = read(registry, worktree, &id);
    let created = existing.is_none();
    if created {
        derived["worktree"] = json!(worktree);
        derived["openedAtMs"] = json!(time);
        derived["anchors"] = json!([]);
    }
    let mut session = existing.clone().unwrap_or(derived);
    if let Some(anchor) = anchor {
        let anchors = session["anchors"].as_array_mut().expect("agent session anchor list");
        anchors.retain(|entry| entry["pid"] != anchor["pid"]);
        anchors.push(anchor);
        let maximum = number(&policy()["liveness"]["anchorsMaximum"]) as usize;
        if anchors.len() > maximum {
            let last = anchors.pop().unwrap();
            anchors.retain(|entry| alive(number(&entry["pid"])));
            anchors.push(last);
            if anchors.len() > maximum { anchors.drain(..anchors.len() - maximum); }
        }
    }
    if let Some(weight) = weight { session["budget"]["weight"] = json!(weight); }
    let changed = existing.as_ref() != Some(&session);
    if changed {
        if !valid(&session, &SCHEMA["definitions"]["AgentSession"]) {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "Closed agent session record required"));
        }
        atomic(&directory.join(format!("{id}.json")), session.to_string().as_bytes(), 0o600)?;
    }
    touch(&directory.join(format!("{id}.seen")), time, changed);
    if created { ledger(&directory, time, "open", &session, None, Some(std::process::id())); }
    Ok(session)
}

pub(crate) enum Close {
    Absent,
    Busy(&'static str, u64),
    Complete { session: Value, released: usize, kept: usize, closed: bool },
}

pub(crate) fn session_id(id: &str) -> bool { pattern(id, "^[a-z][a-z0-9]{0,11}$") }

pub(crate) fn token_exists(registry: &Path, session: &Value) -> bool {
    let path = registry.join(text(&session["worktree"])).join(format!("{}.token", text(&session["id"])));
    fs::symlink_metadata(&path).is_ok_and(|metadata| metadata.is_file()) && File::open(path).is_ok()
}

pub(crate) fn close(registry: &Path, tree: &str, id: &str, time: u64, force: bool, collect: bool,
    alive: impl Fn(u64) -> bool, reclaim: impl FnOnce(&Value) -> (usize, usize)) -> io::Result<Close> {
    if !session_id(id) || !pattern(tree, "^[0-9a-f]{12}$") { return Ok(Close::Absent); }
    let directory = registry.join(tree);
    if !directory.is_dir() { return Ok(Close::Absent); }
    let _lock = lock(directory.join(format!("{id}.lock")))?;
    let Some(session) = read(registry, tree, id) else { return Ok(Close::Absent); };
    let (_, state) = activity(registry, &session, time, &alive);
    if collect && state != "gone" { return Ok(Close::Absent); }
    let anchors = rows(&session["anchors"]);
    if !force && state != "gone" && session["agent"]["origin"] != "default"
        && anchors.iter().any(|anchor| alive(number(&anchor["pid"]))) {
        return Ok(Close::Busy(state, number(&anchors.last().unwrap()["pid"])));
    }
    let (released, kept) = reclaim(&session);
    let closed = kept == 0 || force;
    if closed {
        for suffix in ["json", "seen", "token"] {
            match fs::remove_file(directory.join(format!("{id}.{suffix}"))) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
                _ => {}
            }
        }
        let reason = Some(if collect { "dead" } else { "closed" });
        ledger(&directory, time, "close", &session, reason, Some(std::process::id()));
        if collect { ledger(&directory, time, "collect", &session, reason, None); }
    }
    Ok(Close::Complete { session, released, kept, closed })
}

pub(crate) fn has_client_environment(env: Environment<'_>) -> bool {
    clients().iter().filter_map(|row| row["environment"].as_str()).any(|name| env(name).is_some_and(|value| !value.is_empty()))
}

pub(crate) fn client_environment(env: Environment<'_>) -> Value {
    let values: serde_json::Map<_, _> = clients().iter().filter_map(|row| {
        let name = row["environment"].as_str()?;
        Some((name.into(), json!(env(name).filter(|value| !value.is_empty())?)))
    }).collect();
    json!(values)
}

fn managed_native_parent(path: &Path) -> bool {
    let images: Value = serde_json::from_str(include_str!("../📦️artifacts/🏗️native-build/💾️storage/🧬️schema/🔣️.json")).expect("image schema");
    let backends: Value = serde_json::from_str(include_str!("../📦️artifacts/🏗️native-build/💾️storage/🔌️backends/🧬️schema/🔣️.json")).expect("backend schema");
    let mount = text(&images["definitions"]["ImageProtocol"]["const"]["mountDirectory"]);
    path.ancestors().any(|directory| directory.file_name().and_then(|name| name.to_str()) == Some(mount)
        && directory.parent().is_some_and(|root| rows(&backends["definitions"]["Protocol"]["const"]["backends"]).iter()
            .any(|backend| root.join(text(&backend["backingFilename"])).exists())))
}

pub(crate) fn paths(session: &Value) -> (PathBuf, PathBuf) {
    let layout = &sandbox::protocol()["layout"];
    let base = physical(&std::env::temp_dir());
    let mut parent = base.join(text(&layout["parent"]));
    let budget = number(&layout["maximumRootLength"]).saturating_sub(number(&layout["sessionRootCharacters"]) + number(&layout["idCharacters"]) + 2);
    if parent.to_string_lossy().encode_utf16().count() as u64 > budget || managed_native_parent(&base) {
        let short = if cfg!(windows) { base.ancestors().last().unwrap_or(&base).join("tmp") } else { PathBuf::from("/tmp") };
        let _ = fs::create_dir_all(&short);
        #[cfg(unix)]
        let user = {
            unsafe extern "C" { fn getuid() -> u32; }
            unsafe { getuid() }.to_string()
        };
        #[cfg(not(unix))]
        let user = String::new();
        let short = physical(&short).join(format!("{}{user}", text(&layout["parent"])));
        if short.to_string_lossy().encode_utf16().count() as u64 <= budget && !managed_native_parent(&short) { parent = short; }
    }
    let sandboxes = parent.join(text(&session["resources"]["tests"]["root"]));
    let temporary = sandboxes.join(text(&policy()["store"]["testsFolder"]));
    (sandboxes, temporary)
}

#[path = "🧭️ancestry/🦀️.rs"]
mod ancestry;
pub(crate) use ancestry::parent as parent_process_id;
pub(crate) use ancestry::system as system_ancestry;

#[path = "../🧪️testing/🏖️sandbox/♻️reclaim/🦀️.rs"]
pub(crate) mod sandbox;

#[path = "📊️usage/🦀️.rs"]
pub(crate) mod usage;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_state_and_budget_match_neutral_fixtures() {
        let fixture: Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        for case in rows(&fixture["identity"]) {
            let (derived, _) = derive(&case["seed"]).unwrap();
            let found = json!({
                "agent":derived["agent"]["id"],"client":derived["agent"]["client"],"origin":derived["agent"]["origin"],
                "session":derived["id"],"lane":derived["resources"]["cargo"]["lane"],"testsRoot":derived["resources"]["tests"]["root"],
                "bazel":derived["resources"]["bazel"]["preference"],"nx":derived["resources"]["nx"]["namespace"],"leaseOwner":derived["lease"]["owner"]
            });
            let expected = case["expected"].as_object().unwrap();
            for name in found.as_object().unwrap().keys() { assert_eq!(found[name], expected[name], "{}", case["name"]); }
        }
        for case in rows(&fixture["clientProcess"]) {
            assert_eq!(client_process(text(&case["command"])), case["client"].as_str(), "{}", case["command"]);
        }
        for case in rows(&fixture["state"]) {
            assert_eq!(state(case["facts"]["ageSeconds"].as_f64().unwrap(), case["facts"]["anchorAlive"] == true), text(&case["state"]));
        }
        for case in rows(&fixture["shares"]) {
            let inputs: Vec<_> = rows(&case["rows"]).iter().map(|row| (text(&row["id"]), number(&row["weight"]))).collect();
            assert_eq!(json!(shares(&inputs)), case["shares"]);
        }
    }

    #[test]
    fn store_attaches_without_overwriting_capability_or_open_event() {
        let output = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let registry = output.join(format!("ns-{}-{}", std::process::id(), now()));
        struct Cleanup(PathBuf);
        impl Drop for Cleanup { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
        let _cleanup = Cleanup(registry.clone());
        let tree = "001122334455";
        let (derived, anchor) = derive(&json!({"agent":"reviewer","ownerPid":23})).unwrap();
        let mut record = open(&registry, tree, derived.clone(), anchor, None, 1000).unwrap();
        let id = record["id"].as_str().unwrap().to_owned();
        record["capability"] = json!({"scopes":["query"],"projects":["dashboard"],"expiresAtMs":4000});
        let file = registry.join(tree).join(format!("{id}.json"));
        atomic(&file, record.to_string().as_bytes(), 0o600).unwrap();
        let reattached = open(&registry, tree, derived, Some(json!({"pid":24,"started":""})), Some(4), 2000).unwrap();
        assert_eq!(reattached["openedAtMs"], 1000);
        assert_eq!(reattached["anchors"], json!([{"pid":23,"started":""},{"pid":24,"started":""}]));
        assert_eq!(reattached["capability"], record["capability"]);
        assert_eq!(reattached["budget"]["weight"], 4);
        assert_eq!(attach(&registry, &format!("{tree}.{id}"), 3000), Some(reattached));
        assert_eq!(fs::read_to_string(registry.join(tree).join("ledger.jsonl")).unwrap().lines().count(), 1);
        assert_eq!(list(&registry, tree, 3000, |_| false)[0]["shareBasisPoints"], 10000);
        assert_eq!(list(&registry, "001122334456", 3000, |_| false), Vec::<Value>::new());
    }

    #[test]
    fn concurrent_reattaches_preserve_each_owner_anchor() {
        let output = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let registry = output.join(format!("nc-{}-{}", std::process::id(), now()));
        struct Cleanup(PathBuf);
        impl Drop for Cleanup { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
        let _cleanup = Cleanup(registry.clone());
        let tree = "001122334455";
        std::thread::scope(|scope| {
            for pid in 4000..4004 {
                let registry = &registry;
                scope.spawn(move || {
                    let (derived, anchor) = derive(&json!({"agent":"parallel","ownerPid":pid})).unwrap();
                    open(registry, tree, derived, anchor, None, 1000).unwrap();
                });
            }
        });
        let rows = list(&registry, tree, 1000, |_| false);
        assert_eq!(rows.len(), 1);
        let mut pids: Vec<_> = super::rows(&rows[0]["session"]["anchors"]).iter().map(|anchor| number(&anchor["pid"])).collect();
        pids.sort_unstable();
        assert_eq!(pids, [4000, 4001, 4002, 4003]);
        assert_eq!(fs::read_to_string(registry.join(tree).join("ledger.jsonl")).unwrap().lines().count(), 1);
    }

    #[test]
    fn close_refuses_live_owners_and_collects_only_gone_records() {
        let output = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let registry = output.join(format!("nd-{}-{}", std::process::id(), now()));
        struct Cleanup(PathBuf);
        impl Drop for Cleanup { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
        let _cleanup = Cleanup(registry.clone());
        let tree = "001122334455";
        let (derived, anchor) = derive(&json!({"agent":"keeper","ownerPid":23})).unwrap();
        let session = open(&registry, tree, derived, anchor, None, 1000).unwrap();
        let id = text(&session["id"]);
        let live = |pid| pid == 23;
        let token = registry.join(tree).join(format!("{id}.token"));
        fs::write(&token, "fixture").unwrap();
        assert!(matches!(close(&registry, tree, id, 1000, false, false, live, |_| unreachable!()).unwrap(), Close::Busy("live", 23)));
        assert!(matches!(close(&registry, tree, id, 1000, false, true, live, |_| unreachable!()).unwrap(), Close::Absent));
        assert!(token_exists(&registry, &session));
        assert!(matches!(close(&registry, tree, id, 4_000_000, false, true, |_| false, |_| (1, 1)).unwrap(), Close::Complete { released: 1, kept: 1, closed: false, .. }));
        assert!(matches!(close(&registry, tree, id, 4_000_001, false, true, |_| false, |_| (1, 0)).unwrap(), Close::Complete { released: 1, kept: 0, closed: true, .. }));
        assert!(!token_exists(&registry, &session));
        assert!(read(&registry, tree, id).is_none());
        let events: Vec<Value> = fs::read_to_string(registry.join(tree).join("ledger.jsonl")).unwrap().lines()
            .map(|line| serde_json::from_str(line).unwrap()).collect();
        assert_eq!(events.iter().map(|event| text(&event["event"])).collect::<Vec<_>>(), ["open", "close", "collect"]);
        assert_eq!(events[2]["reason"], "dead");
    }

    #[test]
    fn last_seen_uses_the_shared_javascript_millisecond_projection() {
        assert_eq!(registry_milliseconds(Duration::new(1_796_246_390, 789_999_961)), 1_796_246_390_790);
        assert_eq!(registry_milliseconds(Duration::new(1_796_246_390, 789_999_000)), 1_796_246_390_789);
    }
}
