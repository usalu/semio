//! 🌱️ The image of a lane of the native Cargo pool: born before its first byte is written, mounted again after a reboot and grown in place before a build enters the lane, the Rust twin of `ensureLaneImageV1`. A lane whose files live in the home image has no image of its own and is left alone (it is relocated into one when idle).
//! Growth is the plan of the growth twin under the lane rule (never above the platform cap: a lane image above the unmap limit could never return blocks), executed as detach, resize, attach while no process holds the mount; a mount that stays held is waited for a bounded time and then reported with its holders, never silently skipped.
//! @see ../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image/🟦️.ts

use super::{Birth, Layout, Record, append_event, born_event, cap_bytes, critical_host_free_bytes, detach_layout, fold, home_layout, host_floor_bytes, key_of, lifecycle_command, protocol, read_ledger, require_rule, select, shard_layout, sized_bytes, supported, Decision, Event, Flavor};
use semio_framework_io_ordered_json::Json;
use semio_framework_native_image_shard_growth as growth;
use semio_framework_repo_cargo_lanes as lanes;
use serde_json::Value;
use std::path::Path;
use std::sync::LazyLock;

static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json")).expect("budget policy"));
static PLACEMENT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/📍️placement/🔣️.json")).expect("lane placement policy"));
static SILENCE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🤫️silence/🧬️schema/🔣️.json")).expect("volume silence schema"));
static SPARSE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪶️sparse/🧬️schema/🔣️.json")).expect("sparse image schema"));

/// 🧭️ What became of the image of one lane: it has none (`Home`), is as it was (`Existing`), was mounted again (`Mounted`), was born (`Born`), was grown (`Grown`), could not grow for a named reason (`Waiting`, `Failed`) or could not be born because the host has no room for it (`Refused`: the lane waits, it never enters the home image).
#[derive(Clone, Debug, PartialEq)]
pub enum Outcome { Home, Existing, Mounted, Born { capacity_bytes: i64 }, Grown { from_bytes: i64, to_bytes: i64 }, Waiting { reason: String }, Refused { reason: String }, Failed { reason: String } }

/// 🌍️ What the growth reads and does in the world, replaceable in a test: run a program, list the holders of a mount, say whether a path is a mount point, measure the total and free bytes of a volume, sleep and be cancelled.
pub trait World {
    fn run(&mut self, program: &str, arguments: &[String]) -> Result<(), String>;
    fn detach(&mut self, layout: &Layout) -> Result<(), String>;
    fn holders(&mut self, mount: &Path) -> Vec<String>;
    fn mounted(&mut self, path: &Path) -> bool;
    fn measure(&mut self, path: &Path) -> Option<(i64, i64)>;
    fn sleep(&mut self, milliseconds: u64);
    fn cancelled(&mut self) -> bool;
    /// 🗂️ Creates a directory and its parents.
    fn create_directory(&mut self, _path: &Path) -> Result<(), String> { Ok(()) }
    /// ✍️ Writes a small text file.
    fn write(&mut self, _path: &Path, _text: &str) -> Result<(), String> { Ok(()) }
    /// 🤫️ Fills the seed directory of a new image with the volume silence markers.
    fn seed(&mut self, _directory: &Path) -> Result<(), String> { Ok(()) }
    /// 🗑️ Removes a directory tree, best effort.
    fn remove_tree(&mut self, _path: &Path) {}
    /// 📦️ Whether a directory exists and holds an entry.
    fn occupied(&mut self, _path: &Path) -> bool { false }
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
    fn create_directory(&mut self, path: &Path) -> Result<(), String> { std::fs::create_dir_all(path).map_err(|error| format!("{}: {error}", path.display())) }
    fn write(&mut self, path: &Path, text: &str) -> Result<(), String> { std::fs::write(path, text).map_err(|error| format!("{}: {error}", path.display())) }
    fn seed(&mut self, directory: &Path) -> Result<(), String> {
        let text = |key: &str| SILENCE["definitions"]["Protocol"]["const"][key].as_str().map(str::to_owned).ok_or_else(|| format!("silence {key}"));
        let service = directory.join(text("serviceDirectory")?);
        std::fs::create_dir_all(&service).map_err(|error| error.to_string())?;
        let (marker, spotlight) = (service.join(text("serviceMarker")?), directory.join(text("spotlightMarker")?));
        std::fs::write(marker, "").and_then(|()| std::fs::write(spotlight, "")).map_err(|error| error.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = |key: &str| SILENCE["definitions"]["Protocol"]["const"][key].as_u64().map(|bits| bits as u32);
            if let Some(bits) = mode("serviceDirectoryMode") { std::fs::set_permissions(&service, std::fs::Permissions::from_mode(bits)).map_err(|error| error.to_string())?; }
        }
        Ok(())
    }
    fn remove_tree(&mut self, path: &Path) { let _ = std::fs::remove_dir_all(path); }
    fn occupied(&mut self, path: &Path) -> bool { std::fs::read_dir(path).is_ok_and(|mut entries| entries.next().is_some()) }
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

/// 📏️ What a lane image is born with: the wanted capacity cut to what the host volume holds free beyond its keep and within `reserve_percent` of its free bytes, aligned down; `Err(available)` when even the smallest birth, or the capacity the asking build `required`, does not fit, so the lane waits for room instead of falling back to the home image. Pure; the twin of `laneBirthCapacityV1`.
/// @see ../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/📍️placement/🟦️.ts
pub fn lane_birth_capacity(wanted_bytes: i64, host_free_bytes: i64, host_keep_bytes: i64, reserve_percent: i64, align_bytes: i64, required_bytes: i64) -> Result<i64, i64> {
    let available = (host_free_bytes - host_keep_bytes).min(host_free_bytes * reserve_percent / 100).max(0);
    let fitted = wanted_bytes.min(available.div_euclid(align_bytes) * align_bytes);
    let smallest = PLACEMENT["minimumBirthBytes"].as_i64().unwrap_or(0).min(wanted_bytes).max(required_bytes.min(wanted_bytes));
    if fitted > 0 && fitted >= smallest { Ok(fitted) } else { Err(available) }
}

/// 🏠️ Whether the rule of the rust partition gives every new lane an image of its own on this platform.
pub fn lane_images_enabled(platform: &str) -> bool { supported(platform) && POLICY["partitions"]["rust"]["imageShards"]["enabled"].as_bool() == Some(true) }

/// 💽️ The directory whose volume would hold the image of a new lane of the compiler store mounted at `store` (`<partition>/m`): the partition directory on the host volume while lanes get images of their own, `None` while every lane lives in the home image. The room a new lane needs is the free bytes of this volume, never those of the home image it no longer fills.
pub fn lane_host_volume(store: &Path, platform: &str) -> Option<std::path::PathBuf> {
    (lane_images_enabled(platform) && store.file_name().and_then(|name| name.to_str()) == protocol()["mountDirectory"].as_str()).then(|| store.parent().map(Path::to_path_buf)).flatten()
}

/// 🧮️ The bytes the live lane images of the compiler store mounted at `store` declare in all: the pool counts them with the home image, because the lanes they hold no longer take their room.
pub fn lane_shard_bytes(store: &Path) -> u64 {
    let Some(directory) = store.parent() else { return 0 };
    read_ledger(directory).ok().and_then(|events| fold(&events).ok()).map_or(0, |live| u64::try_from(live.values().map(|record| record.capacity_bytes).sum::<i64>()).unwrap_or(0))
}

fn now_ms() -> i64 { i64::try_from(lanes::now_ms()).unwrap_or(i64::MAX) }

/// 🌱️ Gives the lane `id` an image of its own before its first byte is written: the rule decides (`select`), the birth is cut to the host room (`lane_birth_capacity`), the ledger records it, the image is created sparse at its initial extent with the silence seed, stretched to its capacity without writing a byte, described by its receipt and mounted at the logical path of the lane inside the home mount. A refusal for room is `Refused` (the lane waits); a lane that already has files, an unmounted home image or a platform without images is `Home`; every failure removes what the birth made, records the retirement and leaves the lane in the home image as `Failed`.
/// @see ../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image/🟦️.ts (`ensureLaneImageV1`)
pub fn birth_lane_image(root: &Path, id: &str, platform: &str, world: &mut dyn World) -> Outcome {
    let (Some(mount), Some(directory)) = (root.parent(), root.parent().and_then(Path::parent)) else { return Outcome::Home };
    if root.file_name().and_then(|name| name.to_str()) != Some("u") || mount.file_name().and_then(|name| name.to_str()) != protocol()["mountDirectory"].as_str() || !lane_images_enabled(platform) { return Outcome::Home; }
    let Some(partition) = directory.parent() else { return Outcome::Home };
    let Some((volume, host_free)) = world.measure(partition) else { return Outcome::Home };
    let Ok(rule) = require_rule(&lane_rule(platform, volume)) else { return Outcome::Home };
    let (text, wanted_path) = (directory.to_string_lossy().into_owned(), lanes::lane_image_path(id));
    if !world.mounted(&home_layout(&text, Flavor::host()).mount_path()) { return Outcome::Home; }
    if lanes::lane_paths(root, id).is_none_or(|paths| world.occupied(&paths.base)) { return Outcome::Home; }
    let Ok(events) = read_ledger(directory) else { return Outcome::Home };
    let Ok(live) = fold(&events) else { return Outcome::Home };
    let Some(hit) = key_of(&rule.roots, &wanted_path) else { return Outcome::Home };
    if live.contains_key(&hit.id) { return Outcome::Home; }
    let align = protocol()["alignBytes"].as_i64().unwrap_or(1 << 30);
    let need = rule.roots[hit.root].need_bytes;
    let measured = lanes::lane_need_bytes(root, id).and_then(|bytes| i64::try_from(bytes).ok());
    let allowed = match select(&super::Selection { rule: &rule, platform, live: &live, path: &wanted_path, host_free_bytes: host_free, budget_bytes: None, host_room_bytes: None }) {
        Decision::Birth { capacity_bytes, .. } => capacity_bytes,
        Decision::Refused { reason, .. } => return Outcome::Refused { reason: reason.to_owned() },
        Decision::Home | Decision::Existing { .. } => return Outcome::Home,
    };
    let keep = host_floor_bytes(&rule).max(i64::try_from(critical_host_free_bytes()).unwrap_or(i64::MAX));
    let capacity_bytes = match lane_birth_capacity(sized_bytes(platform, &rule, need, measured), host_free, keep, rule.host_free_reserve_percent.unwrap_or(100), align, need + align) {
        Ok(fitted) => fitted.min(allowed),
        Err(_) => return Outcome::Refused { reason: "host-free".to_owned() },
    };
    let event = match born_event(&Birth { rule: &rule, platform, live: &live, key: &hit.key, root: hit.root, capacity_bytes, at_ms: now_ms(), budget_bytes: None, host_room_bytes: None }) {
        Ok(event) => event,
        Err(reason) => return Outcome::Failed { reason },
    };
    let Event::Born { path, .. } = &event else { return Outcome::Home };
    let layout = shard_layout(&text, &Record { id: hit.id.clone(), key: hit.key.clone(), root: hit.root as i64, path: path.clone(), capacity_bytes }, Flavor::host());
    if let Err(reason) = append_event(directory, &event) { return Outcome::Failed { reason }; }
    match create_image(&layout, capacity_bytes, platform, world) {
        Ok(()) => Outcome::Born { capacity_bytes },
        Err(reason) => {
            let _ = world.detach(&layout);
            world.remove_tree(Path::new(&layout.directory));
            let _ = append_event(directory, &Event::Retired { id: hit.id, at_ms: now_ms() });
            Outcome::Failed { reason }
        }
    }
}

fn create_image(layout: &Layout, capacity_bytes: i64, platform: &str, world: &mut dyn World) -> Result<(), String> {
    let mebibytes = |bytes: i64| (bytes / 1_048_576).to_string();
    let initial = capacity_bytes.min(SPARSE["definitions"]["Protocol"]["const"]["initialBytes"].as_i64().unwrap_or(capacity_bytes));
    let seed = Path::new(&layout.directory).join(protocol()["seedDirectory"].as_str().unwrap_or("seed"));
    world.remove_tree(Path::new(&layout.directory));
    world.create_directory(&seed)?;
    world.seed(&seed)?;
    let step = |world: &mut dyn World, name: &str, values: &[(&str, String)]| -> Result<(), String> {
        let (program, arguments) = lifecycle_command(platform, name, values).ok_or_else(|| format!("{name}: no lifecycle"))?;
        world.run(&program, &arguments).map_err(|reason| format!("{name}: {reason}"))
    };
    step(world, "create", &[("megabytes", mebibytes(initial)), ("volumeName", protocol()["volumeName"].as_str().unwrap_or("semio").to_owned()), ("seed", seed.to_string_lossy().into_owned()), ("image", layout.image.clone())])?;
    world.remove_tree(&seed);
    if initial != capacity_bytes {
        let mut attempt = 0;
        while let Err(reason) = step(world, "resize", &[("megabytes", mebibytes(capacity_bytes)), ("image", layout.image.clone())]) {
            attempt += 1;
            if attempt >= 20 || world.cancelled() { return Err(reason); }
            world.sleep(500);
        }
    }
    world.write(Path::new(&layout.receipt), &format!("{}\n", serde_json::json!({"version": 1, "id": layout.id, "key": layout.key, "capacityBytes": capacity_bytes})))?;
    world.create_directory(&layout.mount_path())?;
    step(world, "attach", &[("mountPoint", layout.mount_point.clone()), ("image", layout.image.clone())])?;
    if world.mounted(&layout.mount_path()) { Ok(()) } else { Err(format!("Image shard {} is not mounted at {}", layout.id, layout.mount_point)) }
}

/// 🌱️ Makes the image of the lane `id` ready before a build enters it: the image of a lane that has one is mounted again and grown ([`ensure_lane_image`]), a lane without files and without an image is born one ([`birth_lane_image`]), a lane whose files live in the home image stays there.
pub fn prepare_lane_image(root: &Path, id: &str, platform: &str, wait_milliseconds: u64, world: &mut dyn World) -> Outcome {
    match ensure_lane_image(root, id, platform, wait_milliseconds, world) {
        Outcome::Home => birth_lane_image(root, id, platform, world),
        other => other,
    }
}

/// 💬️ The bilingual line a lane image outcome is reported with, `None` for an outcome that needs no word.
pub fn report_text(lane: &str, outcome: &Outcome) -> Option<String> {
    let gib = |bytes: i64| format!("{:.1}", bytes as f64 / (1u64 << 30) as f64);
    match outcome {
        Outcome::Grown { from_bytes, to_bytes } => Some(format!("[repo cargo] lane {lane}: its image grew from {} GiB to {} GiB before the build / Lane {lane}: ihr Image wuchs vor dem Build von {} GiB auf {} GiB", gib(*from_bytes), gib(*to_bytes), gib(*from_bytes), gib(*to_bytes))),
        Outcome::Mounted => Some(format!("[repo cargo] lane {lane}: its image was mounted again / Lane {lane}: ihr Image wurde wieder eingehängt")),
        Outcome::Born { capacity_bytes } => Some(format!("[repo cargo] lane {lane}: born with an image of its own of {} GiB on the host volume / Lane {lane}: mit einem eigenen Image von {} GiB auf dem Host-Volume geboren", gib(*capacity_bytes), gib(*capacity_bytes))),
        Outcome::Refused { reason } => Some(format!("[repo cargo] lane {lane} waits: the host volume has no room for an image of its own ({reason}); it never enters the home image / Lane {lane} wartet: das Host-Volume hat keinen Platz für ein eigenes Image ({reason}); sie betritt das Home-Image nie")),
        Outcome::Waiting { reason } => Some(format!("[repo cargo] lane {lane} is near its image capacity and its image does not grow: {reason}; processes holding the lane (a shell inside it) keep it from being resized / Lane {lane} ist nahe an der Kapazität ihres Images und das Image wächst nicht: {reason}; Prozesse, die die Lane halten (eine Shell darin), verhindern die Größenänderung")),
        Outcome::Failed { reason } => Some(format!("[repo cargo] lane {lane}: growing its image failed ({reason}); the lane stays as it is / Lane {lane}: das Wachsen ihres Images scheiterte ({reason}); die Lane bleibt wie sie ist")),
        Outcome::Home | Outcome::Existing => None,
    }
}
