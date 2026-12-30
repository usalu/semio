"""🪞️ Turn-7 wiring of the local-copy reads (claims, fleet peaks, one blocker replay): exact hunks, each applied once, nothing written when one no longer fits. Works before and after apply.py. Usage: python3 apply-local.py [--check]"""
import os, sys

ROOT = os.path.dirname(os.path.abspath(__file__))
while not os.path.exists(os.path.join(ROOT, "CLAUDE.md")):
    ROOT = os.path.dirname(ROOT)
MODULES = "🧰️framework/🛍️products/🦑️repo/🔨️modules/"
CLI = MODULES + "⌨️cli/"
BUILD = MODULES + "📚️library/🏗️build/"
CLAIMS = "🧰️framework/🔨️modules/📁️filesystem/🏷️file-claims/"
COMMAND = BUILD + "🏷️claims/⌨️command/🦀️.rs"
MESSAGES = BUILD + "🏷️claims/🧬️schema/🔣️.json"
LIMITS = BUILD + "🚧️limits/⌨️command/"
TEXTS = BUILD + "🚧️limits/📖️texts/🔣️.json"
BLOCKERS = MODULES + "🚧️blockers/"
HUNKS = []


def hunk(path, old, new, count=1):
    HUNKS.append((path, old, new, count))


VERSION = CLI + "🧭️repo-cli/🔖️version/🦀️.rs"
hunk(VERSION, "pub mod build_options;\n", """pub mod build_options;

#[path = "🛫️detached/🦀️.rs"]
pub mod detached;
""")

hunk(CLI + "🧭️repo-cli/🦀️.rs", "use semio_framework_repo_claim_command as claim;\n", """use semio_framework_repo_claim_command as claim;
pub use semio_framework_repo_claim_command::{refresh as refresh_claims, REFRESH_ARGUMENT as CLAIM_REFRESH_ARGUMENT};
""")

hunk(CLI + "🚪️entrypoint/🦀️.rs", """    if original.len() == 1 && original[0].as_encoded_bytes().starts_with(b"--materialize-") {
""", """    if original.len() == 2 && original[0] == repo_cli::CLAIM_REFRESH_ARGUMENT {
        repo_cli::refresh_claims(std::path::Path::new(&original[1]));
        std::process::exit(semio_framework_repo_outcome::Outcome::Done.exit());
    }
    if original.len() == 2 && original[0] == repo_cli::limits::REFRESH_ARGUMENT {
        repo_cli::limits::refresh(std::path::Path::new(&original[1]));
        std::process::exit(semio_framework_repo_outcome::Outcome::Done.exit());
    }
    if original.len() == 1 && original[0].as_encoded_bytes().starts_with(b"--materialize-") {
""")

LIBRARY = CLAIMS + "🦀️.rs"
hunk(LIBRARY, r"""    /// 🪞️ Resolves and reads for a caller that only looks. With a local copy at hand the store gets
    /// `mirrorRefreshMilliseconds`; what it has not answered by then is answered from the copy, with its age in the status.
    /// Never grant a claim from this read.
    pub fn look(root: &Path, env: &dyn Fn(&str) -> Option<String>, query: &Query<'_>) -> Result<(Self, Vec<Event>, Status), Unsupported> {
        let started = Instant::now();
        let copied = Self::model_file(root, env).is_file();
        let patience = Duration::from_millis(limit(if copied { "mirrorRefreshMilliseconds" } else { "readDeadlineMilliseconds" }));
        let directories = Self::resolve_unless(root, env, &|| (query.cancelled)() || copied && started.elapsed() >= patience);
        let left = if copied { patience.saturating_sub(started.elapsed()).max(patience / 5) } else { patience };
        let (events, status) = directories.observe_within(left, query)?;
        Ok((directories, events, status))
    }

    fn model_file(root: &Path, env: &dyn Fn(&str) -> Option<String>) -> PathBuf {""", r"""    /// 🪞️ The read of a caller that only looks. A local copy of the configured store answers at once, without
    /// asking the store, marked as a copy with its age; `refresh` then gets the copy's file. Without a copy the
    /// store is read within the deadline. Never grant a claim from this read.
    pub fn look(root: &Path, env: &dyn Fn(&str) -> Option<String>, query: &Query<'_>, refresh: impl FnOnce(&Path)) -> Result<(Self, Vec<Event>, Status), Unsupported> {
        let (local, fleet) = Self::configured(root, env);
        if let Some((store, origin)) = fleet {
            let model = Self::model_file(root, env);
            let origins = Self::origins(Path::new(&store));
            if let Some((events, status)) = model::replay(&model, &origins, &local, query.now)? {
                refresh(&model);
                let write = Self::journal(&origins, &origin);
                return Ok((Self { write, origins: Some(origins), offline: false, model: Some(model), skipped: None }, events, status));
            }
        }
        let directories = Self::resolve(root, env);
        let (events, status) = directories.observe(query)?;
        Ok((directories, events, status))
    }

    /// 🔁️ Reads the store for the local copy alone, with the longer deadline of a process nobody waits for.
    pub fn renew(&self, now: u64) -> bool {
        let query = Query { now, cancelled: &|| false, progress: &|_, _| {} };
        self.observe_within(Duration::from_millis(limit("refreshDeadlineMilliseconds")), &query).is_ok()
    }

    /// 🗃️ The local copy of the claim journals of `root`.
    pub fn model_file(root: &Path, env: &dyn Fn(&str) -> Option<String>) -> PathBuf {""")

hunk(LIBRARY, r"""    pub fn resolve(root: &Path, env: &dyn Fn(&str) -> Option<String>) -> Self {
        Self::resolve_unless(root, env, &|| false)
    }

    fn resolve_unless(root: &Path, env: &dyn Fn(&str) -> Option<String>, impatient: &dyn Fn() -> bool) -> Self {
        let parts""", r"""    pub fn resolve(root: &Path, env: &dyn Fn(&str) -> Option<String>) -> Self {
        let (local, fleet) = Self::configured(root, env);
        let Some((store, origin)) = fleet else { return Self { write: local, origins: None, offline: false, model: None, skipped: None } };
        let model = Some(Self::model_file(root, env));
        let path = Path::new(&store);
        let access = store_gate::probe_observed(path, None);
        if access != "ok" {
            let text = |language| store_gate::skip_text(access, language);
            return Self { write: local, origins: None, offline: true, model, skipped: Some(json!({"access":access,"en":text("en"),"de":text("de")})) };
        }
        let origins = Self::origins(path);
        Self { write: Self::journal(&origins, &origin), origins: Some(origins), offline: false, model, skipped: None }
    }

    fn origins(store: &Path) -> PathBuf {
        store.join(policy()["fleetOriginsDirectory"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<PathBuf>())
    }

    fn journal(origins: &Path, origin: &str) -> PathBuf {
        origins.join(origin).join(policy()["fleetClaimsDirectory"].as_str().expect("fleet claims directory"))
    }

    fn configured(root: &Path, env: &dyn Fn(&str) -> Option<String>) -> (PathBuf, Option<(String, String)>) {
        let parts""")

hunk(LIBRARY, r"""        let origin = declared("SEMIO_FLEET_ORIGIN", "originId").filter(|origin| valid_name(origin, 64));
        let Some((store, origin)) = store.zip(origin) else { return Self { write: local, origins: None, offline: false, model: None, skipped: None } };
        let model = Some(Self::model_file(root, env));
        let path = Path::new(&store);
        let access = store_gate::probe_observed(path, Some(impatient));
        if access != "ok" {
            let text = |language| store_gate::skip_text(access, language);
            return Self { write: local, origins: None, offline: true, model, skipped: Some(json!({"access":access,"en":text("en"),"de":text("de")})) };
        }
        let origins = path.join(parts("fleetOriginsDirectory").into_iter().collect::<PathBuf>());
        let write = origins.join(origin).join(policy()["fleetClaimsDirectory"].as_str().expect("fleet claims directory"));
        Self { write, origins: Some(origins), offline: false, model, skipped: None }
    }
""", r"""        let origin = declared("SEMIO_FLEET_ORIGIN", "originId").filter(|origin| valid_name(origin, 64));
        (local, store.zip(origin))
    }
""")
hunk(LIBRARY, "use std::time::{Duration, Instant};\n", "use std::time::Duration;\n")

hunk(CLAIMS + "🧬️schema/🔣️.json", '"mirrorRefreshMilliseconds": 250,', '"refreshDeadlineMilliseconds": 30000,')

MODEL = CLAIMS + "🗃️read-model/🦀️.rs"
hunk(MODEL, """    pub listed: usize,
    pub age: Option<u64>,
}""", """    pub listed: usize,
    pub copy: bool,
    pub age: Option<u64>,
}""")
hunk(MODEL, "pub fn fresh(&self) -> bool { self.pending == 0 &&", "pub fn fresh(&self) -> bool { !self.copy && self.pending == 0 &&")
hunk(MODEL, """/// 🧵️ Runs the jobs on a bounded pool""", """fn gathered(sources: &BTreeMap<String, Source>, cutoff: u64, wanted: &dyn Fn(&str) -> bool) -> Result<Vec<Event>, Unsupported> {
    let mut events = Vec::new();
    for (name, source) in sources {
        if !wanted(name) { continue; }
        for (file, value) in &source.files {
            if !current(file, cutoff) { continue; }
            if let Some(event) = value.as_ref().map(Event::parse).transpose()?.flatten() { events.push(event); }
        }
    }
    events.sort_by(|left, right| right.at.cmp(&left.at).then_with(|| right.id.cmp(&left.id)));
    events.truncate(limit("maximumEvents") as usize);
    Ok(events)
}

/// 🪞️ The copy alone: every event it holds of the folders below `origins` and of `local`, without asking a folder.
/// Nothing when it holds no folder of this store that was ever read completely.
pub fn replay(model: &Path, origins: &Path, local: &Path, now: u64) -> Result<Option<(Vec<Event>, Status)>, Unsupported> {
    let mut sources = load(model);
    sources.retain(|name, _| Path::new(name).starts_with(origins) || Path::new(name) == local);
    let complete = sources.iter().filter(|(name, source)| source.checked > 0 && Path::new(name).starts_with(origins));
    if complete.count() == 0 { return Ok(None); }
    let oldest = sources.values().map(|source| source.checked).filter(|checked| *checked > 0).min();
    let status = Status { copy: true, unlisted: sources.values().filter(|source| source.checked == 0).count(), age: oldest.map(|checked| now.saturating_sub(checked)), ..Status::default() };
    Ok(Some((gathered(&sources, now.saturating_sub(limit("retentionMilliseconds")), &|_| true)?, status)))
}

/// 🧵️ Runs the jobs on a bounded pool""")
hunk(MODEL, """    let mut status = Status { offline, ..Status::default() };""", """    let before: BTreeMap<String, u64> = sources.iter().map(|(path, source)| (path.clone(), source.checked)).collect();
    let mut status = Status { offline, ..Status::default() };""")
hunk(MODEL, """        if let Some(source) = sources.get_mut(&name).filter(|source| names.iter().all(|file| source.files.contains_key(file))) { source.stamp = stamp; }""", """        let Some(source) = sources.get_mut(&name) else { continue; };
        if names.iter().all(|file| source.files.contains_key(file)) { source.stamp = stamp; } else { source.checked = before.get(&name).copied().unwrap_or(0); }""")
hunk(MODEL, """    status.age = unverified.into_iter().min().map(|checked| query.now.saturating_sub(checked));
    let mut events = Vec::new();
    for (name, source) in &sources {
        if !replay && !wanted.contains(name) { continue; }
        for (file, value) in &source.files {
            if !current(file, cutoff) { continue; }
            if let Some(event) = value.as_ref().map(Event::parse).transpose()?.flatten() { events.push(event); }
        }
    }
    events.sort_by(|left, right| right.at.cmp(&left.at).then_with(|| right.id.cmp(&left.id)));
    events.truncate(limit("maximumEvents") as usize);
    Ok((events, status))""", """    status.age = unverified.into_iter().filter(|checked| *checked > 0).min().map(|checked| query.now.saturating_sub(checked));
    Ok((gathered(&sources, cutoff, &|name| replay || wanted.contains(name))?, status))""")

hunk(COMMAND, """const READ_PROGRESS_DELAY""", """/// 🔁️ The private argument of the detached process that renews the local copy of the claims; the checkout root follows it.
pub const REFRESH_ARGUMENT: &str = "--refresh-claims-v1";

const READ_PROGRESS_DELAY""")
hunk(COMMAND, """        "holder", "heldBy", "heldPath", "verdicts", "released", "held", "skipped", "stale", "ageMs", "pending", "unlisted", "offline", "interrupted", "access", "en", "de"];""", """        "holder", "heldBy", "heldPath", "verdicts", "released", "held", "skipped", "stale", "ageMs", "pending", "unlisted", "offline", "interrupted", "copy", "access", "en", "de"];""")
hunk(COMMAND, """                let (released, held): (Vec<_>, Vec<_>) = self.paths.iter().partition(|path| done.contains(path));""", """                if !done.is_empty() {
                    let _ = self.directories.observe(&claims::Query { now: sessions::now(), cancelled: &|| false, progress: &|_, _| {} });
                }
                let (released, held): (Vec<_>, Vec<_>) = self.paths.iter().partition(|path| done.contains(path));""")
hunk(COMMAND, """            if !status.fresh() {
                let minutes = (status.age.unwrap_or(0) / 60000).to_string();""", """            if status.copy {
                let seconds = status.age.unwrap_or(0).div_ceil(1000).to_string();
                let key = if status.unlisted == 0 { "read.copy" } else { "read.copy.partial" };
                header.push(say(key, &[("seconds", &seconds), ("unlisted", &status.unlisted.to_string())]));
            } else if !status.fresh() {
                let minutes = (status.age.unwrap_or(0) / 60000).to_string();""")
hunk(COMMAND, """                result["stale"] = json!({"ageMs":status.age,"pending":status.pending,"unlisted":status.unlisted,"offline":status.offline,"interrupted":status.interrupted});""", """                result["stale"] = json!({"ageMs":status.age,"pending":status.pending,"unlisted":status.unlisted,"offline":status.offline,"interrupted":status.interrupted});
                if status.copy { result["stale"]["copy"] = json!(true); }""")
hunk(COMMAND, """/// 🚦️ Dispatches a supported claim""", """/// 📖️ The read behind a command: `list` and `who` look, every other command asks the store within its deadline before it writes.
fn read(command: &str, root: &Path, env: sessions::Environment<'_>, query: &claims::Query<'_>, refresh: impl FnOnce(&Path)) -> Result<(claims::Directories, Vec<claims::Event>, claims::Status), claims::Unsupported> {
    if matches!(command, "list" | "who") { return claims::Directories::look(root, env, query, refresh); }
    let directories = claims::Directories::resolve(root, env);
    let (events, status) = directories.observe(query)?;
    Ok((directories, events, status))
}

fn refresh_lock(model: &Path) -> std::path::PathBuf { model.with_extension("lock") }

/// 🔁️ What the detached process runs: renews the local copy of the claims of `root`, one at a time.
pub fn refresh(root: &Path) {
    let env = |name: &str| std::env::var(name).ok();
    let Some(_held) = version::detached::hold(&refresh_lock(&claims::Directories::model_file(root, &env))) else { return };
    claims::Directories::resolve(root, &env).renew(sessions::now());
}

/// 🚦️ Dispatches a supported claim""")
hunk(COMMAND, """    let (directories, events, status) = if matches!(command, "list" | "who") {
        claims::Directories::look(root, &env, &query).ok()?
    } else {
        let directories = claims::Directories::resolve(root, &env);
        let (events, status) = directories.observe(&query).ok()?;
        (directories, events, status)
    };""", """    let (directories, events, status) = read(command, root, &env, &query, |model| {
        version::detached::once(&refresh_lock(model), || version::detached::start(&[REFRESH_ARGUMENT.as_ref(), root.as_os_str()]));
    }).ok()?;""")
hunk(COMMAND, """    if let Some(run) = run { run.finish(code); }
    Some(code)
}
""", """    if let Some(run) = run { run.finish(code); }
    Some(code)
}

#[cfg(test)]
#[path = "../🧪️tests/🪞️copy/🦀️.rs"]
mod copy_tests;
""")

hunk(MESSAGES, '''          "read.progress": {''', '''          "read.copy": { "en": "claims from the local copy, {seconds} s old; newer claims may be missing, the claim store is being read in the background", "de": "Ansprüche aus der lokalen Kopie, {seconds} s alt; neuere Ansprüche können fehlen, der Anspruchsspeicher wird im Hintergrund gelesen" },
          "read.copy.partial": { "en": "claims from an incomplete local copy, {seconds} s old, {unlisted} folders never read completely; the claim store is being read in the background", "de": "Ansprüche aus einer unvollständigen lokalen Kopie, {seconds} s alt, {unlisted} Ordner nie vollständig gelesen; der Anspruchsspeicher wird im Hintergrund gelesen" },
          "read.progress": {''')

ENTRY = LIMITS + "🦀️.rs"
hunk(ENTRY, """#[derive(Default)]
struct Request<'a>""", """/// 🔁️ The private argument of the detached process that renews the local copy of the fleet's peaks; the checkout root follows it.
pub const REFRESH_ARGUMENT:&str="--refresh-limits-peaks-v1";

/// 🔁️ What the detached process runs for the checkout `root`.
pub fn refresh(root:&Path){
    peaks::renew(root,&|name|std::env::var(name).ok(),session_store::now());
}

#[derive(Default)]
struct Request<'a>""")
hunk(ENTRY, """    let (fleet,warning,waited)=peaks::fleet(&canonical,&env,now,&cancelled);
    if cancelled(){return Some(130);}
    if let Some(access)=warning.filter(|&access|access!="unconfigured"){
        let skip=store_gate::skip(access);
        let line=report::field(&skip[language]);
        if request.json{eprintln!("{line}");}else{println!("{line}");}
    }
    if warning.is_some(){notice("machine.missing",&Value::Null);}
""", """    let (fleet,warning)=peaks::fleet(&canonical,&env,now,|lock|version::detached::once(lock,||version::detached::start(&[REFRESH_ARGUMENT.as_ref(),canonical.as_os_str()])));
    if cancelled(){return Some(130);}
    if let Some(reason)=warning{notice(if reason=="unconfigured"{"machine.missing"}else{"machine.pending"},&Value::Null);}
""")
hunk(ENTRY, """    if fleet.late>0{notice("machine.slow",&json!({"count":fleet.late,"milliseconds":waited.as_millis() as u64}));}""", """    if fleet.late>0{notice("machine.slow",&json!({"count":fleet.late}));}""")
hunk(ENTRY, """#[path="🧪️tests/🦀️.rs"]
mod tests;
""", """#[path="🧪️tests/🦀️.rs"]
mod tests;
#[cfg(test)]
#[path="🧪️tests/🪞️copy/🦀️.rs"]
mod copy_tests;
""")

hunk(LIMITS + "🧪️tests/🪞️copy/🦀️.rs", """        let base = std::env::temp_dir().join(""", """        let base = std::env::temp_dir().canonicalize().unwrap().join(""")
PEAKS = LIMITS + "📈️peaks/🦀️.rs"
hunk(PEAKS, "use super::{policy,inventory,report::{field,number},store_gate};", "use super::{policy,inventory,report::{field,number},store_gate,version};")
hunk(PEAKS, """/// ⏱️ The time a check waits for the memory records of the fleet; a test names its own.
pub(super) fn read_budget()->Duration {Duration::from_millis(number(&FLEET["readMilliseconds"]))}""", """/// ⏱️ The time the renewal waits for the memory records of the fleet; no check waits for them.
pub(super) fn read_budget()->Duration {Duration::from_millis(number(&FLEET["refreshMilliseconds"]))}""")
hunk(PEAKS, """fn load_mirror(file:&Path,store:&Path)->Mirror {
    let Some(value)=read_json(file,32<<20)else{return Mirror::new()};
    if value["version"]!=FLEET["version"]||value["store"].as_str()!=store.to_str(){return Mirror::new();}
    value["origins"].as_object().into_iter().flatten().filter_map(|(origin,row)|
        Some((origin.clone(),(row["checkedAtMs"].as_u64()?,serde_json::from_value(row["units"].clone()).ok()?)))).collect()
}

fn save_mirror(file:&Path,store:&Path,mirror:&Mirror){""", """fn load_mirror(file:&Path,store:&Path)->Option<(Mirror,usize)> {
    let value=read_json(file,32<<20)?;
    if value["version"]!=FLEET["version"]||value["store"].as_str()!=store.to_str(){return None;}
    let mirror=value["origins"].as_object()?.iter().filter_map(|(origin,row)|
        Some((origin.clone(),(row["checkedAtMs"].as_u64()?,serde_json::from_value(row["units"].clone()).ok()?)))).collect();
    Some((mirror,number(&value["silent"]) as usize))
}

fn save_mirror(file:&Path,store:&Path,mirror:&Mirror,silent:usize){""")
hunk(PEAKS, """serde_json::json!({"version":FLEET["version"],"store":store.to_str(),"origins":origins}).to_string();
    if fs::write""", """serde_json::json!({"version":FLEET["version"],"store":store.to_str(),"silent":silent,"origins":origins}).to_string();
    if file.parent().is_some_and(|parent|fs::create_dir_all(parent).is_err()){return;}
    if fs::write""")
hunk(PEAKS, """/// 🚢️ The fleet's peaks. With a young local copy the store gets `mirrorRefreshMilliseconds`, and what it has not answered by then comes from the copy.
pub(super) fn fleet(root:&Path,environment:&dyn Fn(&str)->Option<String>,now:u64,cancelled:&dyn Fn()->bool)->(Reading,Option<&'static str>,Duration){
    let Some(machine)=super::change_journal::machine(root,environment)else{return (Reading::default(),Some("unconfigured"),read_budget());};
    let path=machine.store;
    let file=mirror_file(root);
    let mut mirror=load_mirror(&file,&path);
    let young=!mirror.is_empty()&&mirror.values().all(|(checked,_)|now.saturating_sub(*checked)<=number(&FLEET["mirrorMaximumMilliseconds"]));
    let patience=if young{Duration::from_millis(number(&FLEET["mirrorRefreshMilliseconds"]))}else{read_budget()};
    let started=Instant::now();
    let impatient=||cancelled()||young&&started.elapsed()>=patience;
    let access=store_gate::probe_observed(&path,Some(&impatient));
    let fresh=(access=="ok").then(||memory_units(&path,now,patience.saturating_sub(started.elapsed()).max(patience/5),&mut mirror)).flatten();
    let answered=fresh.is_some();
    if answered{save_mirror(&file,&path,&mirror);}
    let reading=fresh.unwrap_or_else(||merge(None,HashMap::new(),&mut mirror,now));
    let warning=(!answered&&reading.copied==0).then_some(if access=="ok"{"stalled"}else{access});
    (reading,warning,patience)
}""", """/// 🚢️ The fleet's peaks as the local copy of this store has them, with its age. Never opens the store; `refresh` gets the lock that keeps one renewal in flight. `unread` says there is no copy yet.
pub(super) fn fleet(root:&Path,environment:&dyn Fn(&str)->Option<String>,now:u64,refresh:impl FnOnce(&Path))->(Reading,Option<&'static str>){
    let Some(machine)=super::change_journal::machine(root,environment)else{return (Reading::default(),Some("unconfigured"));};
    let file=mirror_file(root);
    let copy=load_mirror(&file,&machine.store);
    refresh(&file.with_extension("lock"));
    let Some((mut mirror,silent))=copy else{return (Reading::default(),Some("unread"));};
    let mut reading=merge(None,HashMap::new(),&mut mirror,now);
    reading.late=silent;
    (reading,None)
}

/// 🔁️ Reads the store and renews the copy, one process at a time; for a caller nobody waits for.
pub(super) fn renew(root:&Path,environment:&dyn Fn(&str)->Option<String>,now:u64){
    let Some(machine)=super::change_journal::machine(root,environment)else{return;};
    let file=mirror_file(root);
    let Some(_held)=version::detached::hold(&file.with_extension("lock"))else{return;};
    if store_gate::probe_observed(&machine.store,None)!="ok"{return;}
    let mut mirror=load_mirror(&file,&machine.store).map(|(mirror,_)|mirror).unwrap_or_default();
    if let Some(reading)=memory_units(&machine.store,now,read_budget(),&mut mirror){save_mirror(&file,&machine.store,&mirror,reading.late);}
}""")

POLICY = LIMITS + "📈️peaks/🔣️.json"
hunk(POLICY, '''  "readMilliseconds": 700,''', '''  "refreshMilliseconds": 30000,''')
hunk(POLICY, '''  "mirrorRefreshMilliseconds": 150,
  "mirrorMaximumMilliseconds": 600000,
''', "")
SHAPE = LIMITS + "📈️peaks/🧬️schema/🔣️.json"
hunk(SHAPE, '''        "readMilliseconds",
        "parallelism",
        "mirrorRefreshMilliseconds",
        "mirrorMaximumMilliseconds",
''', '''        "refreshMilliseconds",
        "parallelism",
''')
hunk(SHAPE, '''        "readMilliseconds": {''', '''        "refreshMilliseconds": {''')
hunk(SHAPE, '''        "mirrorRefreshMilliseconds": {
          "type": "integer",
          "minimum": 1
        },
        "mirrorMaximumMilliseconds": {
          "type": "integer",
          "minimum": 1
        },
''', "")
hunk(SHAPE, '''        "store",
        "origins"
      ],''', '''        "store",
        "silent",
        "origins"
      ],''')
hunk(SHAPE, '''        "store": {
          "type": "string"
        },''', '''        "store": {
          "type": "string"
        },
        "silent": {
          "type": "integer",
          "minimum": 0
        },''')

hunk(TEXTS, "s old, because the fleet store did not answer in time.", "s old; the fleet store is being read in the background.")
hunk(TEXTS, "s alt, weil der Flottenspeicher nicht rechtzeitig geantwortet hat.", "s alt; der Flottenspeicher wird im Hintergrund gelesen.")
hunk(TEXTS, "Limits: the fleet store was slow; the memory peaks of {count} machines did not answer within {milliseconds} ms and are not counted (line limits are still checked).",
     "Limits: the memory peaks of {count} machines had not answered the last background read and are not counted (line limits are still checked).")
hunk(TEXTS, "Grenzen: der Flottenspeicher war langsam; die Speicher-Spitzenwerte von {count} Maschinen kamen nicht innerhalb von {milliseconds} ms an und zählen nicht mit (die Zeilengrenzen werden trotzdem geprüft).",
     "Grenzen: die Speicher-Spitzenwerte von {count} Maschinen hatten beim letzten Lesen im Hintergrund nicht geantwortet und zählen nicht mit (die Zeilengrenzen werden trotzdem geprüft).")
hunk(TEXTS, '''    "machine.missing": {''', '''    "machine.pending": {
      "en": "Limits: there is no local copy of the fleet's memory peaks yet; they are not counted this time and are being read in the background (line limits are still checked).",
      "de": "Grenzen: es gibt noch keine lokale Kopie der Speicher-Spitzenwerte der Flotte; sie zählen diesmal nicht mit und werden im Hintergrund gelesen (die Zeilengrenzen werden trotzdem geprüft)."
    },
    "machine.missing": {''')

STORE = BLOCKERS + "🗄️store/🦀️.rs"
hunk(STORE, """use std::fs;
use std::path::{Path, PathBuf};
""", """use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::SystemTime;
""")
hunk(STORE, """/// 🕰️ The current UTC time""", """type Stamps = Vec<(String, u64, Option<SystemTime>)>;

/// 🧠️ The records of the last full replay of each folder, good while no stream of it changed its length or time.
static REPLAYED: Mutex<BTreeMap<PathBuf, (Stamps, Vec<Record>)>> = Mutex::new(BTreeMap::new());

/// 🕰️ The current UTC time""")
hunk(STORE, """        let origins = self.origins()?;
        let total = origins.len();
        let mut records = Vec::new();""", """        let origins = self.origins()?;
        let directory = self.directory();
        let stamps: Stamps = origins.iter().map(|origin| {
            let facts = fs::metadata(directory.join(format!("{origin}.jsonl"))).ok();
            (origin.clone(), facts.as_ref().map_or(0, fs::Metadata::len), facts.and_then(|facts| facts.modified().ok()))
        }).collect();
        if let Some((_, records)) = REPLAYED.lock().unwrap_or_else(PoisonError::into_inner).get(&directory).filter(|(known, _)| *known == stamps) {
            check(interrupt)?;
            return Ok(records.clone());
        }
        let total = origins.len();
        let mut records = Vec::new();""")
hunk(STORE, """                records.push(Record { origin: origin.clone(), sequence: event.sequence, kind: event.kind, data });
            }
        }
        Ok(records)""", """                records.push(Record { origin: origin.clone(), sequence: event.sequence, kind: event.kind, data });
            }
        }
        REPLAYED.lock().unwrap_or_else(PoisonError::into_inner).insert(directory, (stamps, records.clone()));
        Ok(records)""")

hunk(BLOCKERS + "🦀️.rs", """#[cfg(test)]
#[path = "./🧪️tests/✂️text/🦀️.rs"]""", """#[cfg(test)]
#[path = "./🧪️tests/🗃️read-once/🦀️.rs"]
mod read_once;

#[cfg(test)]
#[path = "./🧪️tests/✂️text/🦀️.rs"]""")


def main():
    check = "--check" in sys.argv[1:]
    texts, problems = {}, []

    def load(path):
        if path not in texts:
            with open(os.path.join(ROOT, path), encoding="utf-8", newline="") as handle:
                texts[path] = handle.read()
        return texts[path]

    for path, old, new, count in HUNKS:
        text = load(path)
        if (new and new in text) or (not new and old not in text):
            continue
        if text.count(old) != count:
            problems.append(f"{path}: expected {count} of {old[:80]!r}, found {text.count(old)}")
            continue
        texts[path] = text.replace(old, new)
    for problem in problems:
        print(problem)
    if problems:
        sys.exit(1)
    for path, text in texts.items():
        with open(os.path.join(ROOT, path), encoding="utf-8", newline="") as handle:
            same = handle.read() == text
        if not same:
            print(("would change " if check else "changed ") + path)
            if not check:
                with open(os.path.join(ROOT, path), "w", encoding="utf-8", newline="") as handle:
                    handle.write(text)


main()
