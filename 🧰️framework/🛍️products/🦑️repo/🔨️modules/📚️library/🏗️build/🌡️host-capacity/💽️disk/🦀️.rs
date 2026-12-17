//! ⏳️ Admits generic heavy children against the selected disk warden's current publication.

use semio_framework_agent_sessions as session_store;
use semio_framework_repo_fleet_status_readers::host_capacity;
use semio_framework_filesystem_workspace::Workspace;
use semio_framework_repo_preflight::disk_admission::{format_bytes,notice_content,wait_live,Notice,Observation,Outcome,Progress,Volume,WaitRules};
use serde_json::{Value,json};
use semio_framework_repo_sealed_status::fill;
use std::{ffi::OsStr, fs, io, path::{Path, PathBuf}, sync::LazyLock, time::{Duration,Instant}};

#[path = "physical.rs"]
mod physical;

const ROOT: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark";
const POLICY_BYTES: &str = include_str!("../🧹️disk-watermark/🔣️.json");
const SCHEMA_BYTES: &str = include_str!("../🧹️disk-watermark/🧬️schema/🔣️.json");
static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(POLICY_BYTES).expect("authored disk-watermark policy"));
pub static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(SCHEMA_BYTES).expect("authored disk-watermark schema"));

fn number(row: &Value, name: &str) -> u64 { row[name].as_f64().unwrap_or_default() as u64 }

const WARDEN_SOURCE: &str = "🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧬️schema/🔣️.json";

fn freshness(row: Value, now: u64) -> Result<Option<Value>, ()> {
    if !session_store::validates(&row, &SCHEMA["$defs"]["State"], &SCHEMA) { return Err(()); }
    Ok((now.abs_diff(number(&row, "atMs")) <= number(&POLICY["state"], "staleMilliseconds")).then_some(row))
}

fn read_limit() -> usize {
    number(&host_capacity::SCHEMA["definitions"]["Limits"]["const"], "commandOutputBytes") as usize
}

/// 🔁️ Reads the publication again with bounded backoff while its atomic replacement is in flight, so only a lasting fault retains the controller.
fn read_state(warden: &Path, now: u64) -> Result<Option<Value>, ()> {
    let mut attempt = 0u32;
    loop {
        match read_state_once(warden, now) {
            Err(()) if attempt < 8 => { attempt += 1; std::thread::sleep(Duration::from_millis(10 << attempt.min(5))); }
            outcome => return outcome,
        }
    }
}

fn read_state_once(warden: &Path, now: u64) -> Result<Option<Value>, ()> {
    let path = POLICY["state"]["file"].as_str().ok_or(())?;
    let directory = match Workspace::new(warden) {
        Ok(directory) => directory,
        Err(_) if fs::symlink_metadata(warden).is_err_and(|error| error.kind() == io::ErrorKind::NotFound) => return Ok(None),
        Err(_) => return Err(()),
    };
    let Some(bytes) = directory.read_opened_record(path, read_limit(), &|| false).map_err(|_| ())? else {
        return match fs::symlink_metadata(warden.join(path)) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            _ => Err(()),
        };
    };
    freshness(serde_json::from_slice(&bytes).map_err(|_| ())?, now)
}

/// 📖️ Reads a bounded disk-watermark publication once for a latency-sensitive consumer.
pub fn state_once(warden: &Path, now: u64) -> Option<Value> {
    read_state_once(warden, now).ok().flatten()
}

/// 💽️ Reads the same bounded publication consumed by capacity status and admission.
pub fn state(warden: &Path, now: u64) -> Option<Value> {
    read_state(warden, now).ok().flatten()
}

fn needs_controller(program: &OsStr, has_store: bool) -> bool {
    if !has_store { return false; }
    let Some(program) = program.to_str() else { return true; };
    let basename = program.rsplit(['/', '\\']).next().unwrap_or_default();
    let stem = basename.rsplit_once('.').filter(|(_, suffix)| suffix.eq_ignore_ascii_case("exe") || suffix.eq_ignore_ascii_case("cmd"));
    stem.map_or(basename, |(stem, _)| stem) != "repo"
}

static CONTRACT: LazyLock<(Value, Option<Value>)> = LazyLock::new(|| (host_capacity::without_annotations(&POLICY), host_capacity::schema_contract(&SCHEMA)));

/// 🔏 Whether the checkout carries the disk policy and schema contract this binary was built with; prose edits do not count.
pub fn contract_holds(policy: &Value, schema: &Value) -> bool {
    host_capacity::without_annotations(policy) == CONTRACT.0 && CONTRACT.1.is_some() && host_capacity::schema_contract(schema) == CONTRACT.1
}

fn policy_holds(source: &Path) -> bool {
    let Ok(source) = Workspace::new(source) else { return false; };
    let parsed = |name: &str| source.read_opened_record(&format!("{ROOT}/{name}"), read_limit(), &|| false).ok().flatten()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
    let Some((policy, schema)) = parsed("🔣️.json").zip(parsed("🧬️schema/🔣️.json")) else { return false; };
    if !contract_holds(&policy, &schema) { return false; }
    source.read_opened_record(WARDEN_SOURCE, read_limit(), &|| false).ok().flatten()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        .and_then(|row| row.pointer("/definitions/Policy/const/directory").cloned())
        .is_some_and(|directory| directory == host_capacity::WARDEN["definitions"]["Policy"]["const"]["directory"])
}

pub enum Selection { Proceed, Retained, Wait(Admission) }

/// 📑 Selects an exact-source wait or delegates when the compiled policy differs.
pub fn select(source: &Path, capacity_directory: &Path, program: &OsStr, has_store: bool, now: u64) -> Selection {
    if !needs_controller(program, has_store) { return Selection::Proceed; }
    let warden = host_capacity::warden_directory(capacity_directory);
    match read_state(&warden, now) {
        Ok(Some(_)) if policy_holds(source) => Selection::Wait(Admission(warden)),
        Ok(None) => Selection::Proceed,
        Ok(Some(_)) | Err(()) => Selection::Retained,
    }
}

pub struct Admission(PathBuf);

fn progress(row: &Value) -> Progress {
    match row["gc"]["state"].as_str() {
        Some("running") => row["gc"]["progress"].as_str().map_or(Progress::Starting, |line| Progress::Running(line.into())),
        Some("cooling") => Progress::Cooling,
        _ if row["mode"] == "observe" || row["enabled"] == false => Progress::Observing,
        _ => Progress::Pending,
    }
}

pub enum Child { Proceed, Retained, Cancelled }

fn cas_root()->Option<PathBuf> {
    let setting=|name|std::env::var_os(name).filter(|value|!value.is_empty()).map(PathBuf::from);
    if let Some(selected)=setting("SEMIO_CAS_ROOT"){return Some(selected);}
    let home=setting("HOME").or_else(||setting("USERPROFILE"))?;
    Some(if cfg!(windows) {setting("LOCALAPPDATA").unwrap_or_else(||home.join("AppData/Local"))} else {home.join(".cache")}.join("semio/cas"))
}

/// 💽️ Measures current host headroom at the Warden's three roots using the authored hard marks.
pub fn cargo_host_room(workspace: &Path, machine: Option<&Path>, now: u64, cancelled: &dyn Fn() -> bool) -> Option<(u64, u64)> {
    if cancelled() { return None; }
    let scope = physical::Scope::from_source(workspace, workspace, cas_root()?, &|name| std::env::var(name).ok())?;
    let room = scope.host_room(machine, now, cancelled)?;
    Some((room.free, room.minimum))
}

fn prepare_child(source:&Path,capacity:&Path,workspace:&Path,program:&OsStr)->Result<Option<(Admission,physical::Scope)>,()> {
    let cas=cas_root();
    match select(source,capacity,program,cas.is_some(),session_store::now()){
        Selection::Proceed=>Ok(None),
        Selection::Retained=>Err(()),
        Selection::Wait(admission)=>cas.and_then(|cas|physical::Scope::from_source(source,workspace,cas,&|name|std::env::var(name).ok()))
            .map(|scope|Some((admission,scope))).ok_or(()),
    }
}

/// 🔭️ Checks whether a future disk wait can stay with this scheduler before acquiring custody.
pub fn supports_child(source:&Path,capacity:&Path,workspace:&Path,program:&OsStr)->bool {
    match prepare_child(source,capacity,workspace,program){
        Ok(None)=>true,
        Ok(Some((_,scope)))=>scope.supports(),
        Err(())=>false,
    }
}

/// 🧰️ Admits a generic child on the live disk authority before reserving compute capacity.
pub fn wait_for_child(source:&Path,capacity:&Path,workspace:&Path,program:&OsStr,language:&str,cancelled:&dyn Fn()->bool)->Child {
    if cancelled(){return Child::Cancelled;}
    let (admission,scope)=match prepare_child(source,capacity,workspace,program){
        Ok(None)=>return Child::Proceed,
        Err(())=>return Child::Retained,
        Ok(Some(prepared))=>prepared,
    };
    let _phase=semio_framework_repo_profile::enter("capacity.native.disk-wait",None);
    let mut report=|notice:Notice|{
        use std::io::Write;
        let _=writeln!(io::stderr(),"{}",notice_line(&notice,language));
    };
    let observe=&mut ||{
        let began=Instant::now();
        let mut next=Duration::from_secs(1);
        scope.observe(cancelled,&mut |entries|{
            let elapsed=began.elapsed();
            if elapsed<next{return;}
            next=elapsed+Duration::from_millis(number(&POLICY["admission"],"progressMilliseconds"));
            let source=semio_framework_repo_cache_status::DIRECTORY_PARTITION_SCHEMA;
            if let Ok(contract)=serde_json::from_str::<Value>(source){
                use std::io::Write;
                let template=&contract["definitions"]["Protocol"]["const"]["usage"]["inventoryProgress"][language];
                let _=writeln!(io::stderr(),"{}",fill(template,&json!({"entries":entries})));
            }
        })
    };
    match admission.wait(observe,cancelled,&mut report){
        Outcome::Cancelled=>Child::Cancelled,
        Outcome::Retained=>Child::Retained,
        _=>Child::Proceed,
    }
}

fn wait_rules()->WaitRules{
    let rules=&POLICY["admission"];
    WaitRules{maximum_ms:number(rules,"maximumWaitMilliseconds"),progress_ms:number(rules,"progressMilliseconds"),
        poll_ms:number(rules,"pollMilliseconds")}
}

impl Admission {
    /// ⏱️ Waits without a memory grant in hand, rechecking physical facts and the original publication.
    pub fn wait(
        &self,
        observe: &mut dyn FnMut() -> Observation,
        cancelled: &dyn Fn() -> bool,
        report: &mut dyn FnMut(Notice),
    ) -> Outcome {
        wait_live(wait_rules(), observe, &|| read_state(&self.0, session_store::now()).map(|row| row.as_ref().map(progress)),
            cancelled, report)
    }
}

pub fn fmt_bytes(value:&Value)->String { format_bytes(value.as_f64().unwrap_or_default()) }

fn notice_line(notice:&Notice, language:&str)->String{
    let messages = &SCHEMA["$defs"]["Messages"]["const"]["messages"];
    let (name, fields) = notice_content(notice, &|key| messages[key][language].as_str().unwrap_or_default());
    let values = Value::Object(fields.into_iter().map(|(key, value)| (key.into(), value.into())).collect());
    fill(&messages[name][language], &values)
}

#[cfg(test)]
#[path = "🧪️tests/admission.rs"]
mod tests;
