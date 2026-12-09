//! 🎟️ The headroom lease as a command: one process holds the reservation of one compiler command in the image and talks JSON lines with its caller. The caller sends one admit request, the command reports its progress and answers with the admission; afterwards the caller may ask whether the write was uncontended and ends the lease with a release that records what the command wrote. A closed input or a cancellation ends the lease without a record.
//! @see ../🧬️schema/🔣️.json
//! @see https://jsonlines.org

use super::ledger::{self, Admission, Ports, Refused};
use super::measure::{self, Facts};
use super::{host, reclaim, Options};
use serde_json::{json, Value};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

fn deadline() -> u64 { super::policy()["lease"]["measureDeadlineMilliseconds"].as_u64().expect("lease policy deadline") }

/// 📏️ The facts of the image a cache root lives in by the cheap measure (`df`, bounded): the sum of the shard images of a sharded partition, else the volume of the root capped by its capacity; `None` while the volume cannot be read.
pub fn measure_root(root: &Path, capacity_bytes: u64) -> Option<Facts> { measure_host(root, capacity_bytes).map(|(facts, _)| facts) }

/// 📏️ What the cheap measure of a cache root sees: the facts of its image, the free bytes of the host volume under the images and the worst need of one image (both only for a sharded partition).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Measured { pub facts: Facts, pub host_free_bytes: Option<u64>, pub image_need_bytes: u64 }

/// 📏️ The full cheap measure of a cache root.
pub fn measure_full(root: &Path, capacity_bytes: u64) -> Option<Measured> {
    let run = super::kick::bounded_runner(deadline(), &|| false);
    let path = root.to_str()?;
    let df = host::measure(&run, path, path, false)?;
    if let Some((aggregate, rows)) = measure::partition_measures(&run, root, false) { return Some(Measured { facts: measure::volume_facts(&aggregate, capacity_bytes.max(aggregate.capacity_bytes)), host_free_bytes: Some(aggregate.host_free_bytes), image_need_bytes: measure::worst_need_bytes(&rows, &aggregate) }); }
    Some(Measured { facts: Facts { volume_bytes: df.capacity_bytes.max(1), free_bytes: df.available_bytes.min(df.capacity_bytes) }, host_free_bytes: None, image_need_bytes: 0 })
}

/// 📏️ [`measure_root`] with the free bytes of the host volume that backs the images (only known for a sharded partition).
pub fn measure_host(root: &Path, capacity_bytes: u64) -> Option<(Facts, Option<u64>)> { measure_full(root, capacity_bytes).map(|measured| (measured.facts, measured.host_free_bytes)) }

fn text<'a>(row: &'a Value, name: &str) -> Option<&'a str> { row[name].as_str() }

/// 🙋️ The admit request of the caller, read from its first line.
pub struct Ask { pub classes: Vec<String>, pub temperature: String, pub label: String, pub capacity_bytes: u64, pub minimum_bytes: Option<u64>, pub id: Option<String>, pub soft: Option<reclaim::Rule>, pub image: Option<reclaim::Image> }

/// 📥️ Reads one admit line; `None` when it is not a well formed request.
pub fn parse_ask(line: &str) -> Option<Ask> {
    let row: Value = serde_json::from_str(line).ok()?;
    if text(&row, "type")? != "admit" { return None; }
    let classes: Vec<String> = row["classes"].as_array()?.iter().map(|name| name.as_str().map(str::to_owned)).collect::<Option<_>>()?;
    let temperature = text(&row, "temperature").filter(|name| matches!(*name, "warm" | "cold"))?.to_owned();
    let soft = row["softRule"].as_object().and_then(|rule| Some(reclaim::Rule { soft_available_bytes: rule.get("softAvailableBytes")?.as_u64()?, target_available_bytes: rule.get("targetAvailableBytes")?.as_u64()? }));
    let image = row["image"].as_object().and_then(|image| Some(reclaim::Image { backing: image.get("backing")?.as_str()?.into(), mount: image.get("mount")?.as_str()?.into() }));
    Some(Ask { classes: if classes.is_empty() { return None } else { classes }, temperature, label: text(&row, "label")?.to_owned(), capacity_bytes: row["capacityBytes"].as_u64()?, minimum_bytes: row["minimumBytes"].as_u64(), id: row["id"].as_str().map(str::to_owned), soft, image })
}

fn refuse_with(key: &str) -> i32 { let mut out = std::io::stdout().lock(); let _ = writeln!(out, "{}", json!({"type": "refused", "reason": key})); let _ = out.flush(); 2 }

/// 🚫️ The refusal of a lease whose process could not resolve its repository, registry or language: the caller still gets its one protocol answer instead of a silent fallback to another command. Answers the exit code 2.
pub fn refuse_unavailable() -> i32 { refuse_with("cargo.native-lease-unavailable") }

/// 🙋️ Whether a command line is the disjoint lease command (`cache cargo-unit-hashes-lease`), so a failure to start it is answered in the protocol and never handed to another command.
pub fn asked(arguments: &[String]) -> bool { arguments.iter().any(|word| word == super::policy()["lease"]["operation"].as_str().expect("lease operation")) }

/// 🎟️ Serves one lease: `read` yields the next input line (`None` at its end), `emit` writes one event line. Every outcome before the admission is one event line: `admitted`, or `refused` with a message key of the caller's text catalog (a bad request, a cancellation and a full image included). Answers the exit code: 0 when the lease was held and ended, 2 for a bad request or a refusal, 130 when cancelled.
pub fn serve(u_root: &Path, language: &str, cancelled: &(dyn Fn() -> bool + Sync), read: &mut dyn FnMut() -> Option<String>, emit: &(dyn Fn(Value) + Sync)) -> i32 {
    let Some(ask) = read().as_deref().and_then(parse_ask) else { emit(json!({"type": "refused", "reason": "cargo.native-lease-invalid-request"})); return 2; };
    let root: PathBuf = u_root.to_owned();
    let capacity = ask.capacity_bytes;
    let measure_now: Arc<dyn Fn() -> Option<Facts> + Send + Sync> = { let root = root.clone(); Arc::new(move || measure_root(&root, capacity)) };
    let floor = super::policy()["headroom"]["floorMinimumBytes"].as_u64().expect("floor");
    let reclaim_now: Arc<dyn Fn(u64) -> bool + Send + Sync> = { let root = root.clone(); Arc::new(move |demand| {
        let options = Options { dry_run: false, now_ms: semio_framework_repo_cargo_lanes::now_ms(), cancelled: &|| false, progress: &|_, _, _| () };
        super::collect(&root, demand + floor, capacity, &options);
        true
    }) };
    let soft = || {
        let Some(rule) = ask.soft else { return };
        let measure_ref = &measure_now;
        let answer = || measure_ref().map(|facts| reclaim::Answer { facts: reclaim::Facts { volume_bytes: facts.volume_bytes, free_bytes: facts.free_bytes, unmeasured: false }, rule });
        let report = |line: &str| emit(json!({"type": "report", "line": line}));
        let _ = reclaim::serve(&root, ask.image.as_ref(), language, cancelled, &answer, &report);
    };
    let mut report = |line: String| emit(json!({"type": "report", "line": line}));
    let mut ports = Ports { measure: measure_now.clone(), reclaim: reclaim_now, soft: &soft, cancelled, report: &mut report };
    let admission = Admission { root: &root, classes: &ask.classes, temperature: &ask.temperature, label: &ask.label, language, minimum_bytes: ask.minimum_bytes, id: ask.id.clone() };
    let lease = match ledger::admit(&admission, &mut ports) {
        Ok(lease) => lease,
        Err(refused) => { emit(json!({"type": "refused", "reason": refused.message()})); return if refused == Refused::Cancelled { 130 } else { 2 }; }
    };
    emit(json!({"type": "admitted", "id": lease.id, "reservedBytes": lease.reserved_bytes, "waitedMs": lease.waited_ms}));
    while let Some(line) = read() {
        let Ok(row) = serde_json::from_str::<Value>(&line) else { continue };
        match text(&row, "type") {
            Some("uncontended") => emit(json!({"type": "uncontended", "value": lease.image_write_uncontended()})),
            Some("release") => {
                let grown = row["grownBytes"].as_u64();
                let temperature = text(&row, "temperature").filter(|name| matches!(*name, "warm" | "cold")).map(str::to_owned);
                lease.release(grown, temperature.as_deref());
                emit(json!({"type": "released"}));
                return 0;
            }
            _ => {}
        }
    }
    0
}
