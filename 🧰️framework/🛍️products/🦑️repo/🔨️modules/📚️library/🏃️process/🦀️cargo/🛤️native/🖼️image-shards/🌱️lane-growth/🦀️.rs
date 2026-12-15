//! 🌱️ The image of a lane of the native Cargo pool: mounted again after a reboot and grown in place before a build enters the lane, the Rust twin of `ensureLaneImageV1`. A lane whose files live in the home image has no image of its own and is left alone (the TypeScript acquisition births images).
//! Growth is the plan of the growth twin under the lane rule (never above the platform cap: a lane image above the unmap limit could never return blocks), executed as detach, resize, attach while no process holds the mount; a mount that stays held is waited for a bounded time and then reported with its holders, never silently skipped.
//! @see ../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image/🟦️.ts

use super::{Layout, append_event, cap_bytes, detach_layout, fold, lifecycle_command, protocol, read_ledger, shard_layout, Event, Flavor};
use semio_framework_io_ordered_json::Json;
use semio_framework_native_image_shard_growth as growth;
use semio_framework_repo_cargo_lanes as lanes;
use serde_json::Value;
use std::path::Path;
use std::sync::LazyLock;

static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json")).expect("budget policy"));

/// 🧭️ What became of the image of one lane: it has none (`Home`), is as it was (`Existing`), was mounted again (`Mounted`), was grown (`Grown`), could not grow for a named reason (`Waiting`, `Failed`).
#[derive(Clone, Debug, PartialEq)]
pub enum Outcome { Home, Existing, Mounted, Grown { from_bytes: i64, to_bytes: i64 }, Waiting { reason: String }, Failed { reason: String } }

/// 🌍️ What the growth reads and does in the world, replaceable in a test: run a program, list the holders of a mount, say whether a path is a mount point, measure the total and free bytes of a volume, sleep and be cancelled.
pub trait World {
    fn run(&mut self, program: &str, arguments: &[String]) -> Result<(), String>;
    fn detach(&mut self, layout: &Layout) -> Result<(), String>;
    fn holders(&mut self, mount: &Path) -> Vec<String>;
    fn mounted(&mut self, path: &Path) -> bool;
    fn measure(&mut self, path: &Path) -> Option<(i64, i64)>;
    fn sleep(&mut self, milliseconds: u64);
    fn cancelled(&mut self) -> bool;
}

/// 🌍️ The real world of the host: `lsof -F pc +f -- <mount>` for the holders, a changed device for a mount point, the volume call of the lanes for the bytes.
pub struct Host<'a> { pub cancelled: &'a dyn Fn() -> bool }

impl World for Host<'_> {
    fn run(&mut self, program: &str, arguments: &[String]) -> Result<(), String> {
        let output = std::process::Command::new(program).args(arguments).output().map_err(|error| error.to_string())?;
        if output.status.success() { Ok(()) } else { Err(String::from_utf8_lossy(&output.stderr).trim().to_owned()) }
    }
    fn detach(&mut self, layout: &Layout) -> Result<(), String> { detach_layout(layout, self.cancelled) }
    fn holders(&mut self, mount: &Path) -> Vec<String> {
        let Ok(output) = std::process::Command::new("lsof").args(["-F", "pc", "+f", "--"]).arg(mount).output() else { return Vec::new() };
        parse_holders(&String::from_utf8_lossy(&output.stdout))
    }
    fn mounted(&mut self, path: &Path) -> bool {
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            let (Ok(own), Some(parent)) = (std::fs::metadata(path), path.parent()) else { return false };
            std::fs::metadata(parent).is_ok_and(|outer| outer.dev() != own.dev())
        }
        #[cfg(not(unix))]
        { let _ = path; false }
    }
    fn measure(&mut self, path: &Path) -> Option<(i64, i64)> { lanes::volume_bytes(path).map(|(total, free)| (i64::try_from(total).unwrap_or(i64::MAX), i64::try_from(free).unwrap_or(i64::MAX))) }
    fn sleep(&mut self, milliseconds: u64) { std::thread::sleep(std::time::Duration::from_millis(milliseconds)); }
    fn cancelled(&mut self) -> bool { (self.cancelled)() }
}

/// 📋️ The holders of `lsof -F pc` output (`p<pid>` starts a process, `c<command>` names it) as `command pid <pid>`, each pid once, ascending. Pure.
pub fn parse_holders(text: &str) -> Vec<String> {
    let mut rows: Vec<(u64, String)> = Vec::new();
    let mut pid: Option<u64> = None;
    for line in text.lines() {
        if let Some(number) = line.strip_prefix('p') { pid = number.parse().ok(); }
        else if let (Some(command), Some(id)) = (line.strip_prefix('c'), pid) { if !rows.iter().any(|(known, _)| *known == id) { rows.push((id, command.to_owned())); } }
    }
    rows.sort();
    rows.into_iter().map(|(id, command)| format!("{command} pid {id}")).collect()
}

/// 📜️ The rule lane images grow under: the rust partition's authored rule on this volume, its own bound never above the platform cap (a lane image above the unmap limit could never return blocks).
pub fn lane_rule(platform: &str, volume_bytes: i64) -> Value {
    let mut rule = POLICY["partitions"]["rust"]["imageShards"].clone();
    rule["volumeBytes"] = Value::from(volume_bytes);
    let cap = cap_bytes(platform, rule["maximumImageBytes"].as_i64());
    rule["maximumImageBytes"] = Value::from(cap);
    rule
}

/// 🌱️ Makes the image of the lane `id` of the cache root `root` (`<partition>/m/u`) ready before a build enters it: mounted again when it is not mounted, grown in place when the plan says so, waiting up to `wait_milliseconds` for a held mount. Never throws; every refusal leaves the lane as it is and names its reason.
pub fn ensure_lane_image(root: &Path, id: &str, platform: &str, wait_milliseconds: u64, world: &mut dyn World) -> Outcome {
    let (Some(mount), Some(directory)) = (root.parent(), root.parent().and_then(Path::parent)) else { return Outcome::Home };
    if root.file_name().and_then(|name| name.to_str()) != Some("u") || mount.file_name().and_then(|name| name.to_str()) != protocol()["mountDirectory"].as_str() { return Outcome::Home; }
    let Ok(events) = read_ledger(directory) else { return Outcome::Home };
    let Ok(live) = fold(&events) else { return Outcome::Home };
    let wanted = lanes::lane_image_path(id);
    let Some(record) = live.values().find(|record| record.path == wanted) else { return Outcome::Home };
    let layout = shard_layout(&directory.to_string_lossy(), record, Flavor::host());
    let base = layout.mount_path();
    let mut outcome = Outcome::Existing;
    if !world.mounted(&base) {
        let Some((program, arguments)) = lifecycle_command(platform, "attach", &[("mountPoint", layout.mount_point.clone()), ("image", layout.image.clone())]) else { return Outcome::Home };
        if let Err(reason) = world.run(&program, &arguments) { return Outcome::Failed { reason: format!("attach: {reason}") }; }
        outcome = Outcome::Mounted;
    }
    let (Some((capacity_total, free)), Some(partition)) = (world.measure(&base), directory.parent()) else { return outcome };
    let Some((volume, host_free)) = world.measure(partition) else { return outcome };
    let used = capacity_total - free;
    let measured = lanes::lane_need_bytes(root, id).and_then(|bytes| i64::try_from(bytes).ok());
    let Some(rule) = Json::parse(&lane_rule(platform, volume).to_string()) else { return outcome };
    let facts = growth::Facts { capacity_bytes: record.capacity_bytes, used_bytes: used, measured_bytes: measured, host_free_bytes: host_free, host_keep_bytes: None, budget_room_bytes: None, held: false };
    let plan = growth::plan(platform, &rule, &facts);
    let full = used.max(measured.unwrap_or(0)) * 100 >= record.capacity_bytes * protocol()["growAtPercent"].as_i64().unwrap_or(85);
    match plan.action {
        "grow" => {}
        "refused" => return Outcome::Waiting { reason: plan.reason.to_owned() },
        _ => return if full && plan.reason == "at-cap" { Outcome::Waiting { reason: plan.reason.to_owned() } } else { outcome },
    }
    let mut waited = 0;
    let holders = loop {
        let holders = world.holders(&base);
        if holders.is_empty() || waited >= wait_milliseconds || world.cancelled() { break holders; }
        world.sleep(1000);
        waited += 1000;
    };
    if !holders.is_empty() { return Outcome::Waiting { reason: format!("busy ({})", holders.iter().take(6).cloned().collect::<Vec<_>>().join(", ")) }; }
    let values = [("mountPoint", layout.mount_point.clone()), ("image", layout.image.clone()), ("megabytes", (plan.target_bytes / 1_048_576).to_string())];
    let step = |world: &mut dyn World, name: &str| -> Result<(), String> {
        let (program, arguments) = lifecycle_command(platform, name, &values).ok_or_else(|| format!("{name}: no lifecycle"))?;
        world.run(&program, &arguments).map_err(|reason| format!("{name}: {reason}"))
    };
    let result = world.detach(&layout).map_err(|reason| format!("detach: {reason}")).and_then(|()| step(world, "resize"));
    let attached = step(world, "attach");
    match (result, attached) {
        (Ok(()), Ok(())) => {
            let _ = append_event(directory, &Event::Grown { id: record.id.clone(), capacity_bytes: plan.target_bytes, at_ms: i64::try_from(lanes::now_ms()).unwrap_or(i64::MAX) });
            Outcome::Grown { from_bytes: record.capacity_bytes, to_bytes: plan.target_bytes }
        }
        (Err(reason), _) | (Ok(()), Err(reason)) => Outcome::Failed { reason },
    }
}

/// 💬️ The bilingual line a lane image outcome is reported with, `None` for an outcome that needs no word.
pub fn report_text(lane: &str, outcome: &Outcome) -> Option<String> {
    let gib = |bytes: i64| format!("{:.1}", bytes as f64 / (1u64 << 30) as f64);
    match outcome {
        Outcome::Grown { from_bytes, to_bytes } => Some(format!("[repo cargo] lane {lane}: its image grew from {} GiB to {} GiB before the build / Lane {lane}: ihr Image wuchs vor dem Build von {} GiB auf {} GiB", gib(*from_bytes), gib(*to_bytes), gib(*from_bytes), gib(*to_bytes))),
        Outcome::Mounted => Some(format!("[repo cargo] lane {lane}: its image was mounted again / Lane {lane}: ihr Image wurde wieder eingehängt")),
        Outcome::Waiting { reason } => Some(format!("[repo cargo] lane {lane} is near its image capacity and its image does not grow: {reason}; processes holding the lane (a shell inside it) keep it from being resized / Lane {lane} ist nahe an der Kapazität ihres Images und das Image wächst nicht: {reason}; Prozesse, die die Lane halten (eine Shell darin), verhindern die Größenänderung")),
        Outcome::Failed { reason } => Some(format!("[repo cargo] lane {lane}: growing its image failed ({reason}); the lane stays as it is / Lane {lane}: das Wachsen ihres Images scheiterte ({reason}); die Lane bleibt wie sie ist")),
        Outcome::Home | Outcome::Existing => None,
    }
}
