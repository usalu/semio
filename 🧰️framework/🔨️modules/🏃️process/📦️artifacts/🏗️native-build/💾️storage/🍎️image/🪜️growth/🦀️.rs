//! 🪜️ Growing the shard images of a partition between stages: the growth plan, the shard ledger and the macOS detach, stretch and attach cycle behind a replaceable world.
//! @see ./🟦️.ts `growNativeImageShardPlannedV1`
//! @see ../🧩️shard/🟦️.ts

use semio_framework_image_detach as image_detach;
use semio_framework_io_ordered_json::Json;
use semio_framework_native_image_attach::{attach as attach_image, attempt_of, program};
use semio_framework_native_image_grow::{at, Control, ImageLease, Leased, Row};
use std::{collections::BTreeMap, fs, io::Write, path::{Path, PathBuf}, sync::LazyLock, time::Duration};

static GROWTH: LazyLock<Json> = LazyLock::new(|| at(&Json::parse(include_str!("🧬️schema/🔣️.json")).expect("authored growth schema"), &["definitions", "Protocol", "const"]).clone());
/// 📜 Authored shard layout and event contract.
pub const SHARD_SCHEMA:&str=include_str!("../🧩️shard/🧬️schema/🔣️.json");
static SHARD: LazyLock<Json> = LazyLock::new(|| at(&Json::parse(SHARD_SCHEMA).expect("authored shard schema"), &["definitions", "Protocol", "const"]).clone());
static DETACH: LazyLock<Json> = LazyLock::new(|| Json::parse(include_str!("../🔁️detach/🧬️schema/🔣️.json")).expect("authored detach schema"));

fn int(value: &Json) -> i64 { value.as_f64().map_or(0, |value| value as i64) }
fn growth(key: &str) -> i64 { int(at(&GROWTH, &[key])) }
fn shard(key: &str) -> i64 { int(at(&SHARD, &[key])) }
fn align() -> i64 { shard("alignBytes") }
fn align_down(value: i64) -> i64 { value.div_euclid(align()) * align() }
fn mib(bytes: i64) -> i64 { bytes.div_euclid(1048576) }

/// 🗂️ Where one image lives: its directory, backing, receipt and the logical mount point inside the home mount.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout { pub id: String, pub key: Option<String>, pub directory: PathBuf, pub image: PathBuf, pub receipt: PathBuf, pub mount_point: PathBuf }

/// 🏠️ The layout of the home image of a partition directory.
pub fn home_layout(directory: &Path) -> Layout {
    Layout { id: "home".into(), key: None, directory: directory.to_path_buf(), image: directory.join(at(&SHARD, &["imageName"]).as_str().unwrap_or("")), receipt: directory.join("image.json"), mount_point: directory.join(at(&SHARD, &["mountDirectory"]).as_str().unwrap_or("")) }
}

/// 🧩️ The layout of one shard: its mount point is the logical path of its key inside the home mount.
pub fn shard_layout(directory: &Path, record: &Record) -> Layout {
    let own = directory.join(at(&SHARD, &["directory"]).as_str().unwrap_or("")).join(&record.id);
    let mount = record.path.split('/').fold(directory.join(at(&SHARD, &["mountDirectory"]).as_str().unwrap_or("")), |path, part| path.join(part));
    Layout { id: record.id.clone(), key: Some(record.key.clone()), image: own.join(at(&SHARD, &["imageName"]).as_str().unwrap_or("")), receipt: own.join(at(&SHARD, &["receiptName"]).as_str().unwrap_or("")), directory: own, mount_point: mount }
}

/// 🧾️ One live shard of the ledger.
#[derive(Clone, Debug, PartialEq)]
pub struct Record { pub id: String, pub key: String, pub root: i64, pub path: String, pub capacity_bytes: i64 }

fn id_valid(id: &str) -> bool { (1..=12).contains(&id.len()) && id.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit()) }

fn event_valid(event: &Json) -> bool {
    let keys: &[&str] = match event.get("type").and_then(Json::as_str) {
        Some("born") => &["type", "id", "key", "root", "path", "capacityBytes", "atMs"],
        Some("grown" | "shrunk") => &["type", "id", "capacityBytes", "atMs"],
        Some("retired") => &["type", "id", "atMs"],
        _ => return false,
    };
    let exact = event.entries().len() == keys.len() && keys.iter().all(|key| event.get(key).is_some());
    let whole = |key: &str, minimum: f64| event.get(key).is_none_or(|value| value.as_f64().is_some_and(|number| number.fract() == 0.0 && number >= minimum));
    exact && event.get("id").and_then(Json::as_str).is_some_and(id_valid) && whole("capacityBytes", 1073741824.0) && whole("atMs", 0.0) && whole("root", 0.0)
        && event.get("root").and_then(Json::as_f64).is_none_or(|root| root <= 7.0)
        && event.get("key").is_none_or(|key| key.as_str().is_some_and(|text| (1..=100).contains(&text.chars().count())))
        && event.get("path").is_none_or(|path| path.as_str().is_some_and(|text| (1..=200).contains(&text.chars().count())))
}

/// 📖️ Reads the event log of a partition; a torn last line is ignored, anything else invalid is an error.
pub fn read_ledger(directory: &Path) -> Result<Vec<Json>, String> {
    let text = match fs::read_to_string(directory.join(at(&SHARD, &["ledgerFile"]).as_str().unwrap_or(""))) { Ok(text) => text, Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()), Err(error) => return Err(error.to_string()) };
    let mut lines: Vec<&str> = text.split('\n').collect();
    lines.pop();
    let lines: Vec<&str> = lines.into_iter().filter(|line| !line.is_empty()).collect();
    if lines.len() as i64 > shard("maximumLedgerEvents") { return Err("Image shard ledger exceeds its bound".into()); }
    lines.into_iter().map(|line| Json::parse(line).ok_or_else(|| "Image shard ledger line is not JSON".to_owned())).collect()
}

/// 🗂️ Folds the event log into the live shards by id.
pub fn fold(events: &[Json]) -> Result<BTreeMap<String, Record>, String> {
    let mut live: BTreeMap<String, Record> = BTreeMap::new();
    for event in events {
        if !event_valid(event) { return Err("Closed image shard event required".into()); }
        let id = event.get("id").and_then(Json::as_str).unwrap_or("").to_owned();
        let capacity = event.get("capacityBytes").map_or(0, int);
        match event.get("type").and_then(Json::as_str).unwrap_or("") {
            "born" => {
                let key = event.get("key").and_then(Json::as_str).unwrap_or("").to_owned();
                match live.get(&id) { Some(before) if before.key != key => return Err(format!("Image shard id {id} belongs to {}", before.key)), Some(_) => {}, None => { live.insert(id.clone(), Record { id, key, root: event.get("root").map_or(0, int), path: event.get("path").and_then(Json::as_str).unwrap_or("").to_owned(), capacity_bytes: capacity }); } }
            }
            "grown" => { let before = live.get_mut(&id).ok_or_else(|| format!("Live image shard required to grow {id}"))?; if capacity > before.capacity_bytes { before.capacity_bytes = capacity; } }
            "shrunk" => { let before = live.get_mut(&id).ok_or_else(|| format!("Live image shard required to shrink {id}"))?; if capacity < before.capacity_bytes { before.capacity_bytes = capacity; } }
            _ => { if live.remove(&id).is_none() { return Err(format!("Live image shard required to retire {id}")); } }
        }
    }
    Ok(live)
}

/// 🧮 Reports whether a complete shard journal contains live shards.
pub fn complete_snapshot_has_live(bytes: &[u8], cancelled: &dyn Fn() -> bool) -> Option<bool> {
    if cancelled() || (!bytes.is_empty() && !bytes.ends_with(b"\n")) { return None; }
    let text = std::str::from_utf8(bytes).ok()?;
    let mut events = Vec::new();
    for line in text.split_terminator('\n').filter(|line| !line.is_empty()) {
        if cancelled() || events.len() as i64 >= shard("maximumLedgerEvents")
            || line.len() as i64 >= shard("maximumLedgerLineBytes") { return None; }
        events.push(Json::parse(line)?);
    }
    let live = fold(&events).ok()?;
    (!cancelled()).then_some(!live.is_empty())
}

/// ✍️ Appends one `grown` event as one line with one write and syncs it.
pub fn append_grown(directory: &Path, id: &str, capacity_bytes: i64, at_ms: u64) -> Result<(), String> {
    let line = format!("{}\n", Json::obj().with("type", Json::str("grown")).with("id", Json::str(id)).with("capacityBytes", Json::Int(capacity_bytes)).with("atMs", Json::from(at_ms)).compact());
    if line.len() as i64 > shard("maximumLedgerLineBytes") { return Err("Image shard event exceeds its line bound".into()); }
    fs::create_dir_all(directory).map_err(|error| error.to_string())?;
    let mut file = fs::OpenOptions::new().append(true).create(true).open(directory.join(at(&SHARD, &["ledgerFile"]).as_str().unwrap_or(""))).map_err(|error| error.to_string())?;
    file.write_all(line.as_bytes()).and_then(|()| file.sync_all()).map_err(|error| error.to_string())
}

fn cap_bytes(platform: &str, rule: &Json) -> i64 {
    if platform != "darwin" { return 0; }
    let declared = int(at(&SHARD, &["maximumImageBytes", "darwin"]));
    let own = rule.get("maximumImageBytes").and_then(Json::as_f64).map_or(declared, |limit| declared.min(limit as i64));
    volume_bytes(rule).map_or(own, |total| own.min(volume_scaled(&["volume", "imageMaximum"], total)))
}

fn volume_bytes(rule: &Json) -> Option<i64> { rule.get("volumeBytes").and_then(Json::as_f64).map(|value| value as i64) }

fn volume_scaled(path: &[&str], total: i64) -> i64 {
    let node = at(&SHARD, path);
    let (high, low) = (int(at(node, &["maximumBytes"])), int(at(node, &["minimumBytes"])));
    if total <= 0 { high } else { high.min(low.max(total * int(at(node, &["basisPoints"])) / 10000)) }
}

fn want_bytes(rule: &Json, need: i64) -> i64 {
    let headroom = rule.get("headroomPercent").map_or(0, int);
    let raw = need * (100 + headroom) / 100;
    shard("minimumImageBytes").max((raw + align() - 1).div_euclid(align()) * align())
}

/// 🧭️ How a platform stretches an image: `detached` (macOS) or `unsupported`.
pub fn mode(platform: &str) -> &'static str {
    match at(&GROWTH, &["modes", platform]).as_str() { Some("detached") => "detached", _ => "unsupported" }
}

/// 📊️ The numbers that decide the growth of one image.
#[derive(Clone, Copy, Debug, Default)]
pub struct Facts { pub capacity_bytes: i64, pub used_bytes: i64, pub measured_bytes: Option<i64>, pub host_free_bytes: i64, pub host_keep_bytes: Option<i64>, pub budget_room_bytes: Option<i64>, pub held: bool }

/// 🪞️ What one image does next: nothing, grow to `target_bytes`, wait for a quiet moment or be refused.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan { pub action: &'static str, pub mode: &'static str, pub reason: &'static str, pub target_bytes: i64, pub delta_bytes: i64 }

/// 📈️ Decides the growth of one image: it never shrinks, never passes the platform cap, starts at the grow threshold, aims at the peak plus headroom and is cut to the share of the host free bytes, its keep and the commitment budget.
pub fn plan(platform: &str, rule: &Json, facts: &Facts) -> Plan {
    let mode = mode(platform);
    let no = |action: &'static str, reason: &'static str, target: i64| Plan { action, mode, reason, target_bytes: target, delta_bytes: target - facts.capacity_bytes };
    if mode == "unsupported" { return no("refused", "unsupported", facts.capacity_bytes); }
    let base = align_down(cap_bytes(platform, rule));
    let platform_cap = align_down(volume_bytes(rule).map_or(cap_bytes(platform, &Json::obj()), |total| cap_bytes(platform, &Json::obj().with("volumeBytes", Json::Int(total)))));
    let hosted = at(&SHARD, &["volume", "hostGrowth"]);
    let extra = int(at(hosted, &["maximumBytes"])).min(int(at(hosted, &["minimumBytes"])).max(facts.host_free_bytes * int(at(hosted, &["shareBasisPoints"])) / 10000));
    let cap = if facts.capacity_bytes >= platform_cap && facts.capacity_bytes >= base {
        base.max(align_down(int(at(hosted, &["imageMaximumBytes"])).min(volume_bytes(rule).map_or(i64::MAX, |total| volume_scaled(&["volume", "imageMaximum"], total))).min(rule.get("maximumImageBytes").and_then(Json::as_f64).map_or(i64::MAX, |limit| limit as i64)).min(facts.capacity_bytes + extra)))
    } else { base };
    if facts.capacity_bytes >= cap { return no("none", "at-cap", facts.capacity_bytes); }
    let peak = facts.used_bytes.max(facts.measured_bytes.unwrap_or(0));
    if peak * 100 < facts.capacity_bytes * growth("growAtPercent") { return no("none", "below-threshold", facts.capacity_bytes); }
    let wanted = cap.min(want_bytes(rule, peak));
    if wanted <= facts.capacity_bytes { return no("none", "enough", facts.capacity_bytes); }
    let keep = growth("hostKeepMaximumBytes").min(growth("hostKeepBytes").max(facts.host_keep_bytes.unwrap_or(0)));
    let share = (facts.host_free_bytes - volume_bytes(rule).map_or(0, |total| volume_scaled(&["volume", "hostFloor"], total))).max(0);
    let left = facts.host_free_bytes - keep - growth("initialBytes");
    let allowed = align_down(0.max(share.min(left)));
    let budget = facts.budget_room_bytes.map_or(i64::MAX / 4, |room| align_down(room.max(0)));
    if allowed < align() { return no("refused", "host-short", facts.capacity_bytes); }
    if budget < align() { return no("refused", "budget", facts.capacity_bytes); }
    let target = wanted.min(facts.capacity_bytes + allowed).min(facts.capacity_bytes + budget);
    if facts.held && mode == "detached" { no("wait", "held", target) } else { no("grow", "ok", target) }
}

/// 💬️ One growth message in English and German.
pub fn growth_text(key: &str, values: &Json) -> String {
    let render = |language: &str| {
        let template = at(&GROWTH, &["messages", key, language]).as_str().unwrap_or("");
        values.entries().iter().fold(template.to_owned(), |text, (name, value)| text.replace(&format!("{{{name}}}"), &value.display().unwrap_or_default()))
    };
    format!("{} / {}", render("en"), render("de"))
}

/// 📏️ What the measurement of a mounted shard answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Measure { pub used_bytes: i64, pub host_free_bytes: i64 }

/// 🌍️ Everything a pass reads or does outside its own ledger: the measurement, the holders of a mount point, one stretch of an idle image, the clock and the exclusive lease of an image.
pub trait World: ImageLease {
    fn measure(&self, layout: &Layout) -> Option<Measure>;
    fn holders(&self, layout: &Layout) -> usize;
    fn resize(&self, layout: &Layout, capacity_bytes: i64, home: &Layout, control: &Control<'_>) -> Result<(), String>;
    fn now(&self) -> u64;
}

/// 🧯️ Whether a failed detach only reports that something still uses the image.
pub fn detach_busy(error: &str) -> bool {
    let policy = at(&DETACH, &["definitions", "Policy", "const"]);
    let status = |code: i64| error.match_indices(&format!(" exited with {code}")).any(|(at, hit)| !error[at + hit.len()..].starts_with(|c: char| c.is_ascii_digit()));
    policy.get("busyStatuses").map_or(&[][..], Json::as_array).iter().any(|code| status(int(code))) || policy.get("busyTexts").map_or(&[][..], Json::as_array).iter().any(|text| text.as_str().is_some_and(|text| error.contains(text)))
}

fn describe(holders: &[(i64, String)]) -> String {
    if holders.is_empty() { return both_text("none", &[]); }
    let limit = int(at(&DETACH, &["definitions", "Policy", "const", "maximumReportedHolders"])) as usize;
    let shown: Vec<String> = holders.iter().take(limit).map(|(pid, command)| format!("{command} pid {pid}")).collect();
    format!("{}{}", shown.join(", "), if holders.len() > limit { format!(", +{}", holders.len() - limit) } else { String::new() })
}

fn both_text(key: &str, values: &[(&str, String)]) -> String {
    let render = |language: &str| values.iter().fold(at(&DETACH, &["definitions", "Texts", "const", key, language]).as_str().unwrap_or("").to_owned(), |text, (name, value)| text.replace(&format!("<{name}>"), value));
    format!("{} / {}", render("en"), render("de"))
}

/// 📋️ Reads the holders from `lsof -F pc` output, each pid once, ascending.
pub fn parse_holders(text: &str) -> Vec<(i64, String)> {
    let mut rows: BTreeMap<i64, String> = BTreeMap::new();
    let mut pid = 0;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix('p') { pid = rest.parse::<i64>().ok().filter(|value| *value > 0).unwrap_or(0); if pid > 0 { rows.entry(pid).or_default(); } }
        else if let (Some(rest), true) = (line.strip_prefix('c'), pid > 0) { if let Some(name) = rows.get_mut(&pid).filter(|name| name.is_empty()) { *name = rest.to_owned(); } }
    }
    rows.into_iter().collect()
}

/// 🔌️ The effects of the replaceable commands: a program run to completion that answers its output.
pub type Run<'a> = &'a (dyn Fn(&str, &[&str]) -> Result<String, String> + Sync);

fn mounted(path: &Path) -> bool {
    #[cfg(unix)] {
        use std::os::unix::fs::MetadataExt;
        let (Ok(inner), Some(Ok(outer))) = (fs::symlink_metadata(path), path.parent().map(fs::symlink_metadata)) else { return false };
        inner.dev() != outer.dev()
    }
    #[cfg(not(unix))] { let _ = path; false }
}

fn fill(template: &Json, values: &[(&str, String)]) -> Vec<String> {
    template.as_array().iter().filter_map(Json::as_str).map(|part| values.iter().fold(part.to_owned(), |text, (name, value)| text.replace(&format!("<{name}>"), value))).collect()
}

/// 🍎️ The real world of macOS: `df` for the measurements, `lsof` for the holders, `hdiutil` and `diskutil` for the cycle, all through the given runner, and the lease of the caller.
pub struct Darwin<'a> { pub run: Run<'a>, pub lease: &'a dyn ImageLease }

fn call(run: Run, program: &str, arguments: &[String]) -> Result<String, String> { run(program, &arguments.iter().map(String::as_str).collect::<Vec<_>>()) }

impl ImageLease for Darwin<'_> { fn try_exclusive(&self, id: &str, directory: &Path) -> Result<Leased, String> { self.lease.try_exclusive(id, directory) } }

fn volume(run: Run, path: &Path) -> Option<(i64, i64)> {
    let text = run("df", &["-Pk", &path.to_string_lossy()]).ok()?;
    let columns: Vec<&str> = text.lines().last()?.split_whitespace().collect();
    Some((columns.get(1)?.parse::<i64>().ok()? * 1024, columns.get(3)?.parse::<i64>().ok()? * 1024))
}

impl Darwin<'_> {
    fn pause(&self, control: &Control, milliseconds: u64) -> Result<(), String> {
        let mut left = milliseconds;
        while left > 0 { control.check()?; let step = left.min(250); std::thread::sleep(Duration::from_millis(step)); left -= step; }
        control.check()
    }

    fn guarded_detach(&self, layout: &Layout, force: image_detach::Force) -> Result<(), String> {
        let (image, mount) = (layout.image.to_string_lossy().into_owned(), layout.mount_point.to_string_lossy().into_owned());
        let ports = image_detach::ThrowingPorts(|program: &str, args: &[String]| call(self.run, program, args));
        let request = image_detach::Request { image: &image, mount: Some(&mount), device: None, device_attached_by_caller: false, root: None, force };
        let outcome = image_detach::detach(&ports, &request, None, &image_detach::real_path, &|| false);
        if outcome.detached { Ok(()) } else { Err(image_detach::failure_text(&outcome, &[("image", &image), ("mount", &mount)])) }
    }

    fn detach_politely(&self, layout: &Layout, control: &Control<'_>) -> Result<(), String> {
        let policy = at(&DETACH, &["definitions", "Policy", "const"]);
        let (attempts, steps) = (int(at(policy, &["maximumAttempts"])), policy.get("backoffMilliseconds").map_or(&[][..], Json::as_array));
        let mount = layout.mount_point.to_string_lossy().into_owned();
        for attempt in 0..attempts {
            control.check()?;
            let error = match self.guarded_detach(layout, image_detach::Force::Never) { Ok(()) => return Ok(()), Err(error) => error };
            control.check()?;
            if !detach_busy(&error) { return Err(error); }
            if !mounted(&layout.mount_point) { return Ok(()); }
            let holders = self.holder_rows(layout);
            control.check()?;
            if attempt + 1 >= attempts { return Err(both_text("exhausted", &[("mountPoint", mount.clone()), ("attempts", attempts.to_string()), ("holders", describe(&holders))])); }
            let wait = int(&steps[(attempt as usize).min(steps.len().saturating_sub(1))]) as u64;
            (control.progress)(&both_text("waiting", &[("mountPoint", mount.clone()), ("attempt", (attempt + 1).to_string()), ("attempts", attempts.to_string()), ("seconds", (wait / 1000).to_string()), ("holders", describe(&holders))]));
            self.pause(control, wait)?;
        }
        Err("unreachable".into())
    }

    fn holder_rows(&self, layout: &Layout) -> Vec<(i64, String)> {
        let policy = at(&DETACH, &["definitions", "Policy", "const"]);
        let arguments = fill(at(policy, &["holderArguments"]), &[("mountPoint", layout.mount_point.to_string_lossy().into_owned())]);
        call(self.run, at(policy, &["holderProgram"]).as_str().unwrap_or("lsof"), &arguments).map(|text| parse_holders(&text)).unwrap_or_default()
    }

    fn detach(&self, layout: &Layout, control: &Control<'_>) -> Result<(), String> {
        if !mounted(&layout.mount_point) { return Ok(()); }
        if let Err(error) = self.detach_politely(layout, control) {
            if error == "cancelled" || detach_busy(&error) { return Err(error); }
            self.guarded_detach(layout, image_detach::Force::Direct).map_err(|_| error)?;
        }
        if mounted(&layout.mount_point) { return Err(format!("Shard {} is still mounted at {}", layout.id, layout.mount_point.display())); }
        Ok(())
    }

    fn attach(&self, layout: &Layout, home: &Layout) -> Result<(), String> {
        if !mounted(&home.mount_point) { return Err(format!("Mounted home image required before a shard is mounted: {}", home.mount_point.display())); }
        fs::create_dir_all(&layout.mount_point).map_err(|error| error.to_string())?;
        if mounted(&layout.mount_point) { return Ok(()); }
        let run = |program: &str, args: &[String], _: Duration| attempt_of(call(self.run, program, args));
        attach_image(&run, &layout.mount_point.to_string_lossy(), &layout.image.to_string_lossy(), Duration::from_secs(120))?;
        if mounted(&layout.mount_point) { Ok(()) } else { Err(format!("Shard {} is not mounted at {}", layout.id, layout.mount_point.display())) }
    }
}

impl World for Darwin<'_> {
    fn measure(&self, layout: &Layout) -> Option<Measure> {
        fs::symlink_metadata(&layout.image).ok()?;
        let (capacity, available) = volume(self.run, &layout.mount_point)?;
        let (_, host_free) = volume(self.run, layout.image.parent()?)?;
        Some(Measure { used_bytes: (capacity - available).max(0), host_free_bytes: host_free })
    }

    fn holders(&self, layout: &Layout) -> usize { self.holder_rows(layout).len() }

    fn resize(&self, layout: &Layout, capacity_bytes: i64, home: &Layout, control: &Control<'_>) -> Result<(), String> {
        if capacity_bytes % 1048576 != 0 { return Err("Whole mebibytes required".into()); }
        self.detach(layout, control)?;
        let lifecycle = at(&SHARD, &["lifecycle", "darwin"]);
        let stretched = (|| {
            let arguments = fill(at(lifecycle, &["resizeArguments"]), &[("megabytes", (capacity_bytes / 1048576).to_string()), ("image", layout.image.to_string_lossy().into_owned())]);
            call(self.run, &program(at(lifecycle, &["resizeProgram"]).as_str().unwrap_or("")), &arguments)?;
            let receipt = Json::obj().with("version", Json::Int(1)).with("id", Json::str(layout.id.as_str())).with("key", layout.key.as_deref().map_or(Json::Null, Json::str)).with("capacityBytes", Json::Int(capacity_bytes));
            fs::write(&layout.receipt, format!("{}\n", receipt.compact())).map_err(|error| error.to_string())
        })();
        self.attach(layout, home)?;
        stretched
    }

    fn now(&self) -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |span| span.as_millis() as u64) }
}

fn growth_row(id: &str, key: &'static str, message: &str, values: Json) -> Row { Row::Skipped { id: id.to_owned(), kind: key, note: growth_text(message, &values), values } }

fn held_row(name: &str) -> Row { growth_row(name, "held", "wait", Json::obj().with("image", Json::str(name)).with("to", Json::Int(0))) }

fn pass(world: &dyn World, directory: &Path, rule: &Json, platform: &str, id: &str, control: &Control<'_>) -> Result<Option<Row>, String> {
    let name = format!("r/{id}");
    let live = fold(&read_ledger(directory)?)?;
    let Some(record) = live.get(id) else { return Ok(None) };
    let layout = shard_layout(directory, record);
    let Some(measure) = world.measure(&layout) else { return Ok(None) };
    let decision = plan(platform, rule, &Facts { capacity_bytes: record.capacity_bytes, used_bytes: measure.used_bytes, host_free_bytes: measure.host_free_bytes, ..Facts::default() });
    if decision.action != "grow" {
        return Ok(match (decision.action, decision.reason) {
            ("wait", _) => Some(held_row(&name)),
            ("refused", "host-short") => Some(growth_row(&name, "unfit", "hostShort", Json::obj().with("image", Json::str(name.as_str())).with("free", Json::Int(mib(measure.host_free_bytes))).with("keep", Json::Int(mib(growth("hostKeepBytes")))))),
            _ => None,
        });
    }
    let guard = match world.try_exclusive(id, &layout.directory)? { Leased::Busy => return Ok(Some(held_row(&name))), other => other };
    let outcome = (|| {
        control.check()?;
        if world.holders(&layout) > 0 { return Ok(false); }
        world.resize(&layout, decision.target_bytes, &home_layout(directory), control).map(|()| true)
    })();
    drop(guard);
    match outcome {
        Ok(false) => Ok(Some(held_row(&name))),
        Err(error) if detach_busy(&error) => Ok(Some(held_row(&name))),
        Err(error) => Err(error),
        Ok(true) => { append_grown(directory, id, decision.target_bytes, world.now())?; Ok(Some(Row::Grown { id: name, added_bytes: (decision.target_bytes - record.capacity_bytes) as u64 })) }
    }
}

/// 🪴️ Grows the shard images of the compiler partition between stages, never while a build holds them: the exclusive lease of the partition image (`r`) and of each shard is tried once without waiting, the processes that keep files open on a shard are counted (any is `held`), the plan never shrinks, never passes the cap and leaves the host its keep. Only macOS has images; a cancelled pass answers `Err("cancelled")`.
pub fn grow_shards(directory: &Path, rule: &Json, platform: &str, world: &dyn World, control: &Control<'_>) -> Result<Vec<Row>, String> {
    if platform != "darwin" { return Ok(Vec::new()); }
    let Ok(live) = read_ledger(directory).and_then(|events| fold(&events)) else { return Ok(Vec::new()) };
    if live.is_empty() { return Ok(Vec::new()); }
    let home = match world.try_exclusive("r", directory) { Ok(Leased::Busy) => return Ok(vec![held_row("r")]), Ok(other) => other, Err(error) => return Ok(vec![Row::failed("r", &error, 200)]) };
    let mut rows = Vec::new();
    let result = (|| {
        for id in live.keys() {
            control.check()?;
            match pass(world, directory, rule, platform, id, control) {
                Ok(Some(row)) => rows.push(row),
                Ok(None) => {}
                Err(error) if error == "cancelled" => return Err(error),
                Err(error) => rows.push(Row::failed(&format!("r/{id}"), &error, 200)),
            }
        }
        Ok(())
    })();
    drop(home);
    result.map(|()| rows)
}
