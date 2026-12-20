//! 🧊 Identifies Cargo lockfile queries using the registered command and argument policy.
pub use semio_framework_capacity_run_child::{ParentBookingAuthority, SupplementalAuthority};
use serde_json::Value;
use std::sync::LazyLock;

static POLICY: LazyLock<Value> = LazyLock::new(|| {
    let schema: Value = serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("Cargo grant schema");
    schema["definitions"]["Policy"]["const"].clone()
});

fn listed(field: &str, word: &str) -> bool {
    POLICY[field].as_array().expect("Cargo grant word list").iter().any(|item| item == word)
}

fn subcommand(head: &[String]) -> Option<&str> {
    let mut words = head.iter().map(String::as_str);
    loop {
        match words.next() {
            None => return None,
            Some(word) if listed("globalValueFlags", word) => { words.next(); }
            Some(word) if word.starts_with(['-', '+']) => {}
            Some(command) => return Some(command),
        }
    }
}

/// 🔒 Recognizes Cargo's built-in lockfile resolution commands.
pub fn lock_resolution(args: &[String]) -> bool {
    let head = &args[..args.iter().position(|word| word == "--").unwrap_or(args.len())];
    subcommand(head).is_some_and(|command| listed("lockCommands", command))
}

/// 📴 Recognizes lockfile resolution with both frozen inputs and offline access.
pub fn frozen_lock_query(args: &[String]) -> bool {
    let head = &args[..args.iter().position(|word| word == "--").unwrap_or(args.len())];
    let Some(command) = subcommand(head) else {return false;};
    if command != "metadata" && !listed("lockCommands", command) { return false; }
    let mut locked = false;
    let mut offline = false;
    let mut options = head.iter().map(String::as_str);
    while let Some(word) = options.next() {
        match word {
            "--frozen" => return true,
            "--locked" => locked = true,
            "--offline" => offline = true,
            flag if listed("globalValueFlags", flag) || matches!(flag, "--format-version" | "--filter-platform") => { options.next(); }
            _ => {}
        }
    }
    locked && offline
}

fn job_number(word: &str) -> Option<u64> {
    let word = word.trim();
    let radix = [("0x",16),("0o",8),("0b",2)].into_iter().find(|(prefix,_)|
        word.get(..2).is_some_and(|head| head.eq_ignore_ascii_case(prefix)));
    let n = if let Some((_, radix)) = radix {
        u64::from_str_radix(&word[2..], radix).ok()?
    } else {
        let n = word.parse::<f64>().ok()?;
        if n.fract() != 0.0 || n <= 0.0 || n >= (1u64 << 53) as f64 { return None; }
        n as u64
    };
    (n > 0 && n < 1u64 << 53).then_some(n)
}

/// 🧮 Resolves Cargo's job preference before applying the measured memory limit.
pub fn preferred_jobs(args: &[String], environment: Option<&str>, cores: u64) -> u64 {
    let mut value = None;
    let mut words = args.iter().map(String::as_str).take_while(|word| *word != "--");
    while let Some(word) = words.next() {
        if listed("jobsFlags",word) {
            value = words.next();
        } else if let Some(number) = word.strip_prefix("--jobs=") {
            value = Some(number);
        } else if let Some(number) = word.strip_prefix("-j").filter(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())) {
            value = Some(number);
        }
    }
    value.or(environment).and_then(job_number).unwrap_or(cores.max(1))
}

/// 🪜 Resolves each estimate class, beginning with Cargo and ending with its first package or workspace.
pub fn lineage(args: &[String]) -> Option<Vec<String>> {
    let head=&args[..args.iter().position(|word|word=="--").unwrap_or(args.len())];
    let mut part=None;
    for (i,word) in head.iter().enumerate() {
        part=if matches!(word.as_str(),"-p"|"--package"){head.get(i+1).map(String::as_str)}
            else if let Some(package)=word.strip_prefix("--package="){Some(package)}
            else if listed("workspaceFlags",word){POLICY["workspaceClass"].as_str()}else{None};
        if part.is_some(){break;}
    }
    let mut names=vec![POLICY["operation"].as_str()?.to_owned()];
    let maximum=POLICY["partMaximumLength"].as_u64()? as usize;
    for name in [subcommand(head),part].into_iter().flatten().filter(|name|!name.is_empty()) {
        let mut clean=String::new();
        let mut spacing=false;
        for c in name.chars() {
            let space=c.is_whitespace() && c!='\u{85}' || c=='\u{feff}';
            if !space || !spacing {clean.push(if space{'_'}else{c});}
            spacing=space;
        }
        let class=String::from_utf16(&clean.encode_utf16().take(maximum).collect::<Vec<_>>()).ok()?;
        names.push(format!("{}:{class}",names.last()?));
    }
    Some(names)
}

/// 📏 Returns the declared minimum per compiler unit.
pub fn typical_megabytes()->u64 { POLICY["typicalUnitMegabytes"].as_u64().expect("Cargo typical unit") }

/// 📏 The authored peak class of a compiled unit in megabytes (`unitPeakClasses`): the measured size of a known library or binary, which a cold forecast must not exceed with a generic final-link budget; `None` for an unlisted unit and for a crate type of no class.
/// @see ../🧪️tests/🦀️cargo-grant/🧫️fixtures/🔣️.json (`recordedPeaks`)
pub fn recorded_peak_megabytes(package:&str,crate_name:&str,crate_types:&[String])->Option<u64> {
    let kind=if crate_types.iter().any(|kind|kind=="bin"){"binary"}else if crate_types.iter().any(|kind|kind=="lib"||kind=="rlib"){"library"}else{return None};
    let name=crate_name.replace('-',"_");
    POLICY["unitPeakClasses"].as_array().expect("Cargo unit peaks").iter()
        .find(|unit|unit["packageName"]==package&&unit["name"]==name.as_str()&&unit["kind"]==kind)
        .map(|unit|unit["megabytes"].as_u64().expect("Cargo unit peak size"))
}

fn peak_hint_path(directory:&std::path::Path,package:&str)->Option<std::path::PathBuf> {
    let rule=&POLICY["peakHints"];
    let valid=!package.is_empty()&&package.len()<=120&&package.bytes().all(|byte|byte.is_ascii_alphanumeric()||byte==b'_'||byte==b'-');
    valid.then(||directory.join(rule["directory"].as_str().expect("Cargo peak hint directory")).join(format!("{package}.json")))
}

/// 🔎 The largest peak a broker left for a package, `None` when none was remembered.
/// @see ../🧬️schema/🔣️.json (`Policy.peakHints`)
pub fn read_peak_hint(directory:&std::path::Path,package:&str)->Option<u64> {
    let value:Value=serde_json::from_slice(&std::fs::read(peak_hint_path(directory,package)?).ok()?).ok()?;
    (value["version"]==POLICY["peakHints"]["version"]).then_some(())?;
    value["megabytes"].as_u64().filter(|megabytes|*megabytes>0)
}

/// 🏔 The largest peak any broker left in `directory`, `None` when none was remembered.
/// @see ../🧬️schema/🔣️.json (`Policy.peakHints`)
pub fn largest_peak_hint(directory:&std::path::Path)->Option<u64> {
    let entries=std::fs::read_dir(directory.join(POLICY["peakHints"]["directory"].as_str().expect("Cargo peak hint directory"))).ok()?;
    entries.filter_map(Result::ok)
        .filter_map(|entry|entry.file_name().to_str()?.strip_suffix(".json").map(str::to_owned))
        .filter_map(|package|read_peak_hint(directory,&package))
        .max()
}

/// 📝 Remembers the predicted peak of a unit a broker grew its grant for or refused, per package (the largest wins); best effort, never fails a build.
pub fn write_peak_hint(directory:&std::path::Path,package:&str,megabytes:u64) {
    let Some(path)=peak_hint_path(directory,package) else{return};
    if megabytes==0||read_peak_hint(directory,package).is_some_and(|known|known>=megabytes){return;}
    let record=serde_json::json!({"version":POLICY["peakHints"]["version"],"megabytes":megabytes});
    let temporary=path.with_extension(format!("{}.tmp",std::process::id()));
    let _=path.parent().map(std::fs::create_dir_all).transpose()
        .and_then(|_|std::fs::write(&temporary,record.to_string()))
        .and_then(|()|std::fs::rename(&temporary,&path));
}

/// 🔗 The dependency edges of a `Cargo.lock` text: package name to the names it depends on (versions and sources dropped).
/// @see ../🧬️schema/🔣️.json (`Policy.peakHints.namedPackage`)
pub fn lock_edges(lock:&str)->std::collections::BTreeMap<String,Vec<String>> {
    let mut edges:std::collections::BTreeMap<String,Vec<String>>=Default::default();
    let (mut name,mut inside)=(None::<String>,false);
    for raw in lock.lines() {
        let line=raw.trim();
        if line=="[[package]]" {name=None;inside=false;continue;}
        if let Some(found)=line.strip_prefix("name = \"").and_then(|rest|rest.strip_suffix('"')) {edges.entry(found.to_owned()).or_default();name=Some(found.to_owned());continue;}
        if line.starts_with("dependencies = [") {inside=!line.ends_with(']');continue;}
        if inside {
            if line=="]" {inside=false;continue;}
            if let (Some(owner),Some(rest))=(&name,line.strip_prefix('"')) {
                let dependency=rest.split(|c|c==' '||c=='"').next().unwrap_or("");
                if !dependency.is_empty() {edges.entry(owner.clone()).or_default().push(dependency.to_owned());}
            }
        }
    }
    edges
}

/// 🔗 The nearest `Cargo.lock` text at or above `directory`, `None` when there is none.
pub fn read_lock(directory:&std::path::Path)->Option<String> {
    directory.ancestors().find_map(|at|std::fs::read_to_string(at.join("Cargo.lock")).ok())
}

/// 🔎 The peak hint a Cargo class is priced at: for a named package the largest record over it and its dependency closure, else the largest record of the directory (a class naming no single package compiles units of any package).
/// @see ../🧬️schema/🔣️.json (`Policy.peakHints`)
pub fn peak_hint_of_lineage(directory:&std::path::Path,lineage:&[String],lock:Option<&str>)->Option<u64> {
    let Some(package)=lineage_package(lineage) else {return largest_peak_hint(directory)};
    let edges=lock.map(lock_edges).unwrap_or_default();
    let mut seen=std::collections::BTreeSet::from([package.to_owned()]);
    let mut queue=vec![package.to_owned()];
    let mut best=None::<u64>;
    while let Some(at)=queue.pop() {
        best=best.max(read_peak_hint(directory,&at));
        for next in edges.get(&at).into_iter().flatten() {if seen.insert(next.clone()) {queue.push(next.clone());}}
    }
    best
}

/// 🪦 A compiler unit the warden cancelled for using more than its grant: the package, the megabytes it used and the grant it ran under.
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct CancelledUnit{pub package:String,pub megabytes:u64,pub grant_megabytes:u64}

/// 🪦 Reads the units of one build that the warden cancelled (`<directory>/warden/cancelled/*.json`, kind `local-unit`) after `since_ms` below the process `pid`, the largest use per package; `rustc --crate-name` names the package with `_` for `-`. Best effort: unreadable records are skipped.
/// @see ../🧪️tests/🦀️cargo-grant/🧫️fixtures/🔣️.json (`cancelledUnits`)
pub fn cancelled_units(directory:&std::path::Path,pid:u64,since_ms:u64)->Vec<CancelledUnit> {
    let mut found:Vec<CancelledUnit>=Vec::new();
    let Ok(entries)=std::fs::read_dir(directory.join("warden").join("cancelled")) else{return found};
    for entry in entries.flatten() {
        let Some(record)=std::fs::read(entry.path()).ok().and_then(|bytes|serde_json::from_slice::<Value>(&bytes).ok()) else{continue};
        let below=record["ancestors"].as_array().is_some_and(|ancestors|ancestors.iter().any(|ancestor|ancestor.as_u64()==Some(pid)));
        let words:Vec<&str>=record["owner"].as_str().unwrap_or_default().split_whitespace().collect();
        let package=words.windows(2).find(|pair|pair[0]=="--crate-name").map(|pair|pair[1].replace('_',"-"));
        let (Some(package),Some(megabytes),Some(grant)) = (package,record["megabytes"].as_u64().filter(|value|*value>0),record["grantMegabytes"].as_u64()) else{continue};
        if record["kind"]!="local-unit" || !below || record["atMs"].as_u64().is_none_or(|at|at<since_ms) {continue;}
        match found.iter_mut().find(|known|known.package==package) {
            Some(known)=>if megabytes>known.megabytes {known.megabytes=megabytes;known.grant_megabytes=grant;},
            None=>found.push(CancelledUnit{package,megabytes,grant_megabytes:grant}),
        }
    }
    found.sort_by(|left,right|left.package.cmp(&right.package));
    found
}

/// 🔁 Remembers the peak of every unit the warden cancelled above its grant as the peak hint of its package, so the next sizing prices the unit right; returns the units that exceeded the grant they ran under.
/// @see cancelled_units
pub fn learn_cancelled_units(directory:&std::path::Path,pid:u64,since_ms:u64)->Vec<CancelledUnit> {
    let over:Vec<CancelledUnit>=cancelled_units(directory,pid,since_ms).into_iter().filter(|unit|unit.megabytes>unit.grant_megabytes).collect();
    for unit in &over {write_peak_hint(directory,&unit.package,unit.megabytes);}
    over
}

/// 🔎 The package a Cargo class lineage names (`cargo:<subcommand>:<package>`), `None` for a workspace or several packages.
pub fn lineage_package(lineage:&[String])->Option<&str> {
    lineage.get(2)?.strip_prefix(lineage.get(1)?.as_str())?.strip_prefix(':').filter(|name|!name.is_empty()&&Some(*name)!=POLICY["workspaceClass"].as_str())
}

/// 💶 Returns what one compiler unit of the subcommand named by a Cargo class lineage (`cargo`, `cargo:<subcommand>`, ...) is charged: the learned `subcommandUnitMegabytes` of the subcommand, else the typical unit.
pub fn unit_megabytes(lineage:&[String])->u64 {
    lineage.get(1).and_then(|name|name.strip_prefix("cargo:")).and_then(|subcommand|POLICY["subcommandUnitMegabytes"][subcommand].as_u64()).unwrap_or_else(typical_megabytes)
}

/// 🛰 What a Cargo invocation books while the fleet takes its compiler units (the rule of the portable `cargoOffloadGrantV1`): the orchestrator, a wrapper footprint per job, the jobs the fleet carries and the units that may compile here at once.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OffloadGrant { pub jobs: u64, pub fixed_megabytes: u64, pub per_job_megabytes: u64, pub local_slots: u64 }

/// 🛰 The environment variable the fleet probe exports the free fleet slots in.
pub fn fleet_slots_variable() -> &'static str { POLICY["offload"]["fleetSlotsEnvironment"].as_str().expect("Cargo offload slots variable") }

/// 🧮 The jobs a command line names itself with `-j`/`--jobs` (never the environment); `None` when it names none.
pub fn explicit_jobs(args: &[String]) -> Option<u64> {
    let mut value = None;
    let mut words = args.iter().map(String::as_str).take_while(|word| *word != "--");
    while let Some(word) = words.next() {
        if listed("jobsFlags", word) { value = words.next(); }
        else if let Some(number) = word.strip_prefix("--jobs=") { value = Some(number); }
        else if let Some(number) = word.strip_prefix("-j").filter(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())) { value = Some(number); }
    }
    value.and_then(job_number)
}

/// 🛰 The jobs an offloaded booking is reduced to at the least: its reduced start books the orchestrator and the wrappers of this many jobs.
pub fn offload_minimum_jobs() -> u64 { POLICY["offload"]["minimumJobs"].as_u64().expect("Cargo offload minimum jobs") }

/// 🛰 Sizes an invocation whose compiler units the fleet can take (the rule of the portable `cargoOffloadGrantV1`): jobs follow the fleet (cores plus the free slots, at most `jobsMaximum`, at most an explicit `-j`), the booking is the orchestrator plus a wrapper per job. `None` (the local formula applies) for a subcommand that runs a binary here or when no free fleet slot is known.
/// @see ../🧪️tests/🛰️offload-grant/🧫️cases.json
pub fn offload_grant(args: &[String], fleet_slots: Option<&str>, cores: u64, fixed_megabytes: u64) -> Option<OffloadGrant> {
    let rule = &POLICY["offload"];
    let slots = fleet_slots.and_then(|text| text.trim().parse::<u64>().ok()).filter(|slots| *slots > 0 && *slots < 1u64 << 53)?;
    let head = &args[..args.iter().position(|word| word == "--").unwrap_or(args.len())];
    if !rule["subcommands"].as_array().expect("Cargo offload subcommands").iter().any(|name| name.as_str() == subcommand(head)) { return None; }
    let number = |name: &str| rule[name].as_u64().expect("Cargo offload number");
    let own = cores.max(1);
    let carried = number("jobsMaximum").min(own + slots);
    let jobs = explicit_jobs(args).map_or(carried, |asked| asked.min(carried));
    Some(OffloadGrant { jobs, fixed_megabytes, per_job_megabytes: number("wrapperMegabytes"), local_slots: offload_local_slots(jobs, cores) })
}

/// 🛰 The jobs an offloaded launch carries for the memory it was granted (the rule of the portable `cargoOffloadJobsV1`): one per wrapper above the orchestrator, at least one, at most the `asked` jobs of the whole booking.
pub fn offload_jobs(asked: u64, orchestration_megabytes: u64, wrapper_megabytes: u64, reserved_megabytes: u64) -> u64 {
    (reserved_megabytes.saturating_sub(orchestration_megabytes) / wrapper_megabytes.max(1)).clamp(1, asked.max(1))
}

/// 🛰 How many compiler units may compile here at once while the fleet takes the others: the share of the cores the policy names, at most the jobs, at least one.
pub fn offload_local_slots(jobs: u64, cores: u64) -> u64 {
    (cores.max(1) * POLICY["offload"]["localSlotShareBasisPoints"].as_u64().expect("Cargo offload local share") / 10_000).min(jobs).max(1)
}

/// 🛰 The environment variable the launch tells its unit cache chain the local slots in.
pub fn local_slots_variable() -> &'static str { POLICY["offload"]["localSlotsEnvironment"].as_str().expect("Cargo offload local slots variable") }

/// 🪫 The least a Cargo build starts with (the rule of the portable `cargoReducedStartMegabytesV1`): the orchestrating process and one compiler unit of the subcommand. A host that cannot give the learned reservation admits the build with what is free, as long as it covers this, and the units grow their grant afterwards.
pub fn reduced_start(lineage:&[String])->u64 {
    POLICY["orchestration"]["floorMegabytes"].as_u64().expect("Cargo orchestration floor")+unit_megabytes(lineage)
}

/// 🎯 The peak a Cargo selection is priced at: the dependency-closure peak hint, never more than the peak the exact selection class measured over its own runs plus the estimate margin; the closure hint alone while the class is unmeasured.
/// @see ../📐️estimates/🟦️.ts (`measuredHostPeakV1`)
/// @see ./🟦️.ts (`cargoSelectionPeakHintV1`)
pub fn selection_peak_hint(hint:Option<u64>,measured:Option<u64>)->Option<u64> {
    match (hint,measured) {(Some(hint),Some(measured))=>Some(hint.min(measured)),(hint,_)=>hint}
}

/// 🧱 Bounds requested compiler jobs against the largest registered units first.
pub fn units_fitting(megabytes:u64)->u64 {
    let mut peaks:Vec<_>=POLICY["unitPeakClasses"].as_array().expect("Cargo unit peaks").iter()
        .map(|unit|unit["megabytes"].as_u64().expect("Cargo unit peak size")).collect();
    peaks.sort_unstable_by(|left,right|right.cmp(left));
    let mut count=0;
    let mut remaining=megabytes;
    for peak in peaks {
        if peak>remaining{return count.max(1);}
        remaining-=peak;
        count+=1;
    }
    (count+remaining/typical_megabytes()).max(1)
}

fn cap_jobs(words: &mut [String], jobs: u64) {
    let end = words.iter().position(|word| word == "--").unwrap_or(words.len());
    let limit = |word: &str| job_number(word).unwrap_or(jobs).min(jobs);
    let mut index = 0;
    while index < end {
        let word = &words[index];
        if listed("jobsFlags", word) && index+1 < end {
            index += 1;
            words[index] = limit(&words[index]).to_string();
        } else if let Some(value) = word.strip_prefix("--jobs=") {
            words[index] = format!("--jobs={}",limit(value));
        } else if let Some(value) = word.strip_prefix("-j").filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit())) {
            words[index] = format!("-j{}",limit(value));
        }
        index += 1;
    }
}

fn pinned_channel(source: &str, triple: &str) -> Option<String> {
    let channel = semio_framework_toml_syntax::string_field(source, "toolchain", "channel")?;
    if channel.is_empty() { return None; }
    let named = ["stable","beta","nightly"].into_iter().any(|name| {
        channel == name || channel.strip_prefix(name).and_then(|s| s.strip_prefix('-')).is_some_and(|date| {
            date.len() == 10 && date.bytes().enumerate().all(|(i,b)| if matches!(i,4|7) {b==b'-'} else {b.is_ascii_digit()})
        })
    });
    Some(if named { format!("{channel}-{triple}") } else { channel })
}

fn nearest_pin(cwd: &std::path::Path) -> std::io::Result<Option<String>> {
    let platform = if cfg!(target_os="macos") {"apple-darwin"} else if cfg!(windows) {"pc-windows-msvc"} else {"unknown-linux-gnu"};
    let triple = format!("{}-{platform}",if cfg!(target_arch="aarch64") {"aarch64"} else {"x86_64"});
    for directory in cwd.ancestors() {
        match std::fs::read_to_string(directory.join("rust-toolchain.toml")) {
            Ok(source) => return Ok(pinned_channel(&source,&triple)),
            Err(error) if error.kind()==std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        }
    }
    Ok(None)
}

/// 📌️ Resolves parent custody only if a session can use an observed attempt.
pub type ParentBookingSource<'a> = dyn Fn() -> std::io::Result<Option<ParentBookingAuthority>> + 'a;

/// 👁️ Observes exactly one configured Cargo attempt and releases its custody when dropped.
pub trait AttemptObservation: Send {
    fn started(&mut self, pid: u32);
    fn settled(self: Box<Self>, pid: u32, status: i32);
}

/// 🪝 The native Cargo session that joins one launch once its grant is known: it hands the job tokens, memory broker and lane to the child for the granted jobs and memory.
pub trait Session: Send {
    fn attach(&mut self, child: &mut std::process::Command, jobs: u64, memory_megabytes: u64) -> std::io::Result<()>;

    fn attach_observed(&mut self, child: &mut std::process::Command, jobs: u64, memory_megabytes: u64, _booking: &ParentBookingSource<'_>)
        -> std::io::Result<Option<Box<dyn AttemptObservation>>> {
        self.attach(child, jobs, memory_megabytes)?;
        Ok(None)
    }

    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any>;
}

static SESSION: std::sync::Mutex<Option<Box<dyn Session>>> = std::sync::Mutex::new(None);

/// 🔌 Registers the session the next configured Cargo child joins.
pub fn install_session(session: Box<dyn Session>) {
    *SESSION.lock().unwrap_or_else(|poisoned|poisoned.into_inner())=Some(session);
}

/// 🔌 Takes the registered session back once the launch has ended.
pub fn take_session() -> Option<Box<dyn Session>> {
    SESSION.lock().unwrap_or_else(|poisoned|poisoned.into_inner()).take()
}

/// 🦀 Keeps the Cargo operand boundary until the actual physical grant sets its job count.
#[derive(Clone)]
pub struct CargoChild {
    arguments: Vec<String>,
    suffix: Vec<String>,
}

impl CargoChild {
    pub fn new(arguments: &[String], suffix: &[String]) -> Self {
        Self { arguments: arguments.to_owned(), suffix: suffix.to_owned() }
    }

    pub fn operands(&self)->&[String] {&self.arguments}

    pub fn configure(self, child: &mut std::process::Command, jobs: u64, memory_megabytes: u64) -> std::io::Result<()> {
        self.configure_child(child, jobs, memory_megabytes, None).map(|_| ())
    }

    /// 🛂️ Configures a child whose authority can report actual spawn and tree settlement.
    pub fn configure_observed(self, child: &mut std::process::Command, jobs: u64, memory_megabytes: u64, booking: &ParentBookingSource<'_>)
        -> std::io::Result<Option<Box<dyn AttemptObservation>>> {
        self.configure_child(child, jobs, memory_megabytes, Some(booking))
    }

    fn configure_child(self, child: &mut std::process::Command, jobs: u64, memory_megabytes: u64, booking: Option<&ParentBookingSource<'_>>)
        -> std::io::Result<Option<Box<dyn AttemptObservation>>> {
        let environment = Environment::for_command(child, jobs)?;
        self.arguments(child, jobs);
        environment.apply(child);
        let mut session = SESSION.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(session) = session.as_mut() {
            if let Some(booking) = booking { return session.attach_observed(child, jobs, memory_megabytes, booking); }
            session.attach(child, jobs, memory_megabytes)?;
        }
        Ok(None)
    }

    pub fn arguments(mut self,child:&mut std::process::Command,jobs:u64) {
        cap_jobs(&mut self.arguments,jobs);
        child.args(self.arguments).args(self.suffix);
    }
}

/// 🌱 The toolchain and parallelism resolved once for all stages of a Cargo invocation.
pub struct Environment { jobs:u64, pin:Option<String> }

impl Environment {
    pub fn for_command(child:&std::process::Command,jobs:u64)->std::io::Result<Self> {
        if jobs==0 {return Err(std::io::Error::other("Empty Cargo grant"));}
        let pin=if std::env::var_os("RUSTUP_TOOLCHAIN").is_none() {
            let cwd=child.get_current_dir().ok_or_else(||std::io::Error::other("Missing Cargo working directory"))?;
            nearest_pin(cwd)?
        } else {None};
        Ok(Self{jobs,pin})
    }

    pub fn apply(&self,child:&mut std::process::Command) {
        child.env(POLICY["jobsVariable"].as_str().expect("Cargo jobs variable"),self.jobs.to_string());
        if let Some(pin)=&self.pin {child.env("RUSTUP_TOOLCHAIN",pin);}
    }

}

/// 🧱 The memory the process that orchestrates a Cargo build holds for a graph of `units` compilation units (the rule of the portable `cargoOrchestrationMegabytesV1`): the measured base plus the share per unit with the margin, never under the declared floor.
pub fn orchestration_floor(fixed_megabytes: u64, units: Option<u64>) -> u64 {
    let rule=&POLICY["orchestration"];
    let floor=fixed_megabytes.min(rule["floorMegabytes"].as_u64().expect("Cargo orchestration floor"));
    let Some(units)=units.filter(|count| *count>0) else {return floor;};
    let base=rule["baseMegabytes"].as_u64().expect("Cargo orchestration base") as f64;
    let share=rule["perUnitKilobytes"].as_u64().expect("Cargo orchestration share") as f64/1024.0;
    let margin=rule["marginBasisPoints"].as_u64().expect("Cargo orchestration margin") as f64;
    floor.max(((base+units as f64*share)*(10000.0+margin)/10000.0).ceil() as u64)
}

/// 🔒 The floor an inherited grant is checked against: the floor it was admitted for when `carried` (`<grant id>:<megabytes>`) names exactly this grant, else the floor of the moment; never under the declared floor.
pub fn grant_check_floor(carried: Option<&str>, grant: Option<&str>, current: u64, fixed_megabytes: u64) -> u64 {
    let admitted=carried.zip(grant).and_then(|(text,id)| text.rsplit_once(':').filter(|(name,_)| *name==id).and_then(|(_,number)| number.parse::<u64>().ok())).filter(|number| *number>0);
    admitted.map_or(current,|number| number.max(orchestration_floor(fixed_megabytes,None)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 🏔️ A class naming no single package is priced at the largest measured unit, which may exceed the initial parent grant (vector shared with the TypeScript twin and the Python oracle).
    /// @see ../🧪️tests/🦀️cargo-grant/🐍️oracle/peak-hint.py
    #[test]
    fn a_class_naming_no_single_package_is_priced_at_the_largest_measured_unit() {
        let fixture: Value = serde_json::from_str(include_str!("../🧪️tests/🦀️cargo-grant/🧫️fixtures/peak-hint-lineage.json")).unwrap();
        let directory = std::env::temp_dir().join(format!("semio-lineage-hint-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        for row in fixture["records"].as_array().unwrap() { write_peak_hint(&directory, row["package"].as_str().unwrap(), row["megabytes"].as_u64().unwrap()); }
        for row in fixture["cases"].as_array().unwrap() {
            let lineage: Vec<String> = serde_json::from_value(row["lineage"].clone()).unwrap();
            let hint = peak_hint_of_lineage(&directory, &lineage, fixture["lock"].as_str());
            let per_job = row["declaredPerJobMegabytes"].as_u64().unwrap().max(row["subcommand"].as_str().map_or_else(typical_megabytes, |name| POLICY["subcommandUnitMegabytes"][name].as_u64().unwrap_or_else(typical_megabytes))).max(hint.unwrap_or(0));
            let expected = &row["expected"];
            assert_eq!(serde_json::json!({"hintMegabytes": hint, "perJobMegabytes": per_job, "minimumMegabytes": row["fixedMegabytes"].as_u64().unwrap() + per_job}), *expected, "{}", row["name"]);
        }
        assert!(peak_hint_of_lineage(&directory, &["cargo".into()], None).unwrap() > fixture["initialGrantMegabytes"].as_u64().unwrap());
        let _ = std::fs::remove_dir_all(&directory);
    }

    /// 🛰 The offloaded grant of every case of the language-agnostic vectors (shared with the TypeScript twin and the Python oracle).
    /// @see ../🧪️tests/🛰️offload-grant/🐍️oracle.py
    #[test]
    fn the_offloaded_grant_matches_the_portable_cases() {
        let cases: Value = serde_json::from_str(include_str!("🧪️tests/🛰️offload-grant/🧫️cases.json")).unwrap();
        for row in cases["cases"].as_array().unwrap() {
            let args: Vec<String> = serde_json::from_value(row["arguments"].clone()).unwrap();
            let granted = offload_grant(&args, row["environment"][fleet_slots_variable()].as_str(), row["cores"].as_u64().unwrap(), row["fixed"].as_u64().unwrap());
            let expected = granted.map(|grant| serde_json::json!({"jobs": grant.jobs, "fixedMegabytes": grant.fixed_megabytes, "perJobMegabytes": grant.per_job_megabytes, "localSlots": grant.local_slots}));
            assert_eq!(expected.unwrap_or(Value::Null), row["grant"], "{}", row["name"]);
        }
        for row in cases["reserved"].as_array().unwrap() {
            let number = |name: &str| row[name].as_u64().unwrap();
            assert_eq!(offload_jobs(number("asked"), number("orchestration"), number("wrapper"), number("reserved")), number("jobs"), "{}", row["name"]);
        }
    }

    #[test]
    fn prepared_cargo_child_matches_the_portable_grant_cases() {
        let cases: Value = serde_json::from_str(include_str!("../🧪️tests/🦀️cargo-grant/🧫️fixtures/🔣️.json")).unwrap();
        for row in cases["jobs"].as_array().unwrap() {
            let args:Vec<String>=serde_json::from_value(row["arguments"].clone()).unwrap();
            assert_eq!(preferred_jobs(&args,row["environment"]["CARGO_BUILD_JOBS"].as_str(),row["cores"].as_u64().unwrap()),row["jobs"].as_u64().unwrap());
        }
        for row in cases["lineage"].as_array().unwrap() {
            let args:Vec<String>=serde_json::from_value(row["arguments"].clone()).unwrap();
            assert_eq!(serde_json::json!(lineage(&args)),row["lineage"]);
        }
        for row in cases["memory"].as_array().unwrap() {
            assert_eq!(units_fitting(row["megabytes"].as_u64().unwrap()),row["units"].as_u64().unwrap());
        }
        for row in cases["recordedPeaks"].as_array().unwrap() {
            let types:Vec<String>=serde_json::from_value(row["crateTypes"].clone()).unwrap();
            assert_eq!(recorded_peak_megabytes(row["package"].as_str().unwrap(),row["crate"].as_str().unwrap(),&types),row["megabytes"].as_u64(),"{}",row["name"]);
        }
        let directory=std::env::temp_dir().join(format!("semio-peak-hints-{}",std::process::id()));
        for row in cases["peakHints"].as_array().unwrap() {
            for write in row["writes"].as_array().unwrap() { write_peak_hint(&directory,row["package"].as_str().unwrap(),write.as_u64().unwrap()); }
            assert_eq!(read_peak_hint(&directory,row["package"].as_str().unwrap()),row["read"].as_u64(),"{}",row["name"]);
        }
        let largest=std::env::temp_dir().join(format!("semio-largest-hint-{}",std::process::id()));
        assert_eq!(largest_peak_hint(&largest),None,"no record");
        for row in cases["largestPeakHint"]["writes"].as_array().unwrap() {write_peak_hint(&largest,row["package"].as_str().unwrap(),row["megabytes"].as_u64().unwrap());}
        assert_eq!(largest_peak_hint(&largest),cases["largestPeakHint"]["largest"].as_u64(),"the largest record of the directory");
        let _=std::fs::remove_dir_all(&largest);
        let _=std::fs::remove_dir_all(&directory);
        for row in cases["cancelledUnits"].as_array().unwrap() {
            let directory=std::env::temp_dir().join(format!("semio-cancelled-{}-{}",std::process::id(),row["name"].as_str().unwrap().replace(' ',"-")));
            let _=std::fs::remove_dir_all(&directory);
            let folder=directory.join("warden").join("cancelled");
            std::fs::create_dir_all(&folder).unwrap();
            for (index,record) in row["records"].as_array().unwrap().iter().enumerate() {std::fs::write(folder.join(format!("{index}.json")),record.to_string()).unwrap();}
            let units=cancelled_units(&directory,row["pid"].as_u64().unwrap(),row["sinceMs"].as_u64().unwrap());
            let seen:Vec<Value>=units.iter().map(|unit|serde_json::json!({"package":unit.package,"megabytes":unit.megabytes,"grantMegabytes":unit.grant_megabytes})).collect();
            assert_eq!(Value::Array(seen),row["units"],"{}",row["name"]);
            let learned=learn_cancelled_units(&directory,row["pid"].as_u64().unwrap(),row["sinceMs"].as_u64().unwrap());
            assert_eq!(learned.len() as u64,row["exceeding"].as_u64().unwrap(),"{}",row["name"]);
            for (package,megabytes) in row["hints"].as_object().unwrap() {assert_eq!(read_peak_hint(&directory,package),megabytes.as_u64(),"{} {package}",row["name"]);}
            let _=std::fs::remove_dir_all(&directory);
        }
        for row in cases["lineagePackages"].as_array().unwrap() {
            let lineage:Vec<String>=serde_json::from_value(row["lineage"].clone()).unwrap();
            assert_eq!(lineage_package(&lineage),row["package"].as_str(),"{}",row["lineage"]);
        }
        for row in cases["caps"].as_array().unwrap() {
            let mut words: Vec<String> = serde_json::from_value(row["arguments"].clone()).unwrap();
            cap_jobs(&mut words, row["granted"].as_u64().unwrap());
            assert_eq!(serde_json::json!(words), row["capped"], "{}", row["name"]);
        }
        for row in cases["toolchains"].as_array().unwrap() {
            let actual = pinned_channel(row["file"].as_str().unwrap(), row["triple"].as_str().unwrap());
            assert_eq!(serde_json::json!(actual), row["toolchain"], "{}", row["name"]);
        }
    }

    #[test]
    fn orchestration_floor_matches_the_portable_cases() {
        let cases: Value = serde_json::from_str(include_str!("🧪️tests/🎻️orchestration/🧫️floor.json")).unwrap();
        for row in cases["floors"].as_array().unwrap() {
            assert_eq!(orchestration_floor(row["fixed"].as_u64().unwrap(),row["units"].as_u64()),row["floor"].as_u64().unwrap(),"{}",row["name"]);
        }
        for row in cases["admitted"].as_array().unwrap() {
            assert_eq!(grant_check_floor(row["carried"].as_str(),row["grant"].as_str(),row["current"].as_u64().unwrap(),row["fixed"].as_u64().unwrap()),row["check"].as_u64().unwrap(),"{}",row["name"]);
        }
    }

    /// 🎯 A measured selection class caps the closure hint; an unmeasured one keeps it (vector shared with the TypeScript twin and the Python oracle).
    /// @see ../🧪️tests/🦀️cargo-grant/🐍️oracle/selection-peak.py
    #[test]
    fn a_measured_selection_class_caps_the_closure_hint() {
        let fixture: Value = serde_json::from_str(include_str!("../🧪️tests/🦀️cargo-grant/🧫️fixtures/selection-peak.json")).unwrap();
        for row in fixture["cases"].as_array().unwrap() {
            assert_eq!(selection_peak_hint(row["hint"].as_u64(), row["measured"].as_u64()), row["expected"].as_u64(), "{}", row["name"]);
        }
    }
}
