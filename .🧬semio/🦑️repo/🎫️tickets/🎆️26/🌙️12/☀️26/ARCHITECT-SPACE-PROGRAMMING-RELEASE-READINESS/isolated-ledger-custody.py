from pathlib import Path
import json
import re
import sys

root, out = map(Path, sys.argv[1:])
src = (root / "📒️ledger/🦀️.rs").read_text(encoding="utf-8")
rows = json.loads((root / "🧪️tests/🧫️fixtures/headroom-custody.json").read_text(encoding="utf-8"))
policy = json.loads((root / "🧬️schema/🔣️.json").read_text(encoding="utf-8"))["definitions"]["Policy"]["const"]["headroom"]
headroom = (root / "🏦️headroom/🦀️.rs").read_text(encoding="utf-8")
row_definition = headroom.rindex("#[derive", 0, headroom.index("pub struct Row"))
decision = headroom[row_definition:headroom.index("/// 🧮️ The most one image")]
decision = re.sub(r"#\[serde\([^\n]*?\)\]\s*", "", decision).replace("Deserialize, Serialize, ", "")
policy_numbers = ("floorMinimumBytes", "floorBasisPoints")
number_cases = ", ".join(json.dumps(name) + " => " + str(policy[name]) for name in policy_numbers)
floor = [next(line for line in headroom.splitlines() if line.startswith(prefix)) for prefix in ("fn bytes(", "pub fn floor_bytes(")]
decision = 'fn number(name: &str) -> u128 { match name { ' + number_cases + ', _ => panic!("missing policy: {name}") } }\n' + "\n".join(floor) + "\n" + decision
helpers = r"""
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

macro_rules! json { ($($token:tt)*) => { "{\"state\":\"isolated\"}" }; }

mod headroom {
"""
helpers += decision + r"""
}
use headroom::{decide, Decision, Input, Request, Row};

#[derive(Clone, Copy)]
struct Facts { volume_bytes: u64, free_bytes: u64 }
struct Estimate { reserved_bytes: u64, ramp_milliseconds: u64 }
fn estimate(_: &(), _: &[String], _: &(), _: u64) -> Estimate {
    Estimate { reserved_bytes: 4096, ramp_milliseconds: 1_000 }
}
fn prior(_: &[String], _: &str) -> Option<()> { Some(()) }
fn read_history(_: &Path) {}
fn read_rows(_: &Path) -> Vec<Row> { Vec::new() }
fn class_name(input: &str, _: &str) -> String { input.to_owned() }
fn directory(root: &Path) -> PathBuf { root.join("ledger") }
fn locks(root: &Path) -> PathBuf { root.join("locks") }
fn word(name: &str) -> &str { name }
fn gib(bytes: u64) -> String { bytes.to_string() }
fn say(key: &str, _: &str, _: &[(&str, String)]) -> String { key.to_owned() }
fn beat(_: PathBuf, _: Arc<AtomicBool>) {}

mod relief {
    pub fn ensure_ballast(_: &std::path::Path, _: Option<u64>) {}
    pub fn release_ballast(_: &std::path::Path) -> bool { false }
}
mod lanes {
    use super::*;
    static NONCE: AtomicUsize = AtomicUsize::new(1);
    pub fn nonce() -> String { format!("{:032x}", NONCE.fetch_add(1, Ordering::SeqCst).reverse_bits()) }
    pub fn now_ms() -> u64 { 10_000 }
    pub fn create_below_existing(path: &Path) -> std::io::Result<()> { std::fs::create_dir_all(path) }
    pub struct Claim;
    impl Claim { pub fn release(self) {} }
    pub fn try_claim(_: &Path, _: &str, _: Option<()>) -> Option<Claim> { Some(Claim) }
    pub fn claim_held(_: &Path, _: &str) -> bool { false }
}
mod semio_framework_process_identity {
    pub fn process_start(_: u64) -> Option<u64> { Some(1) }
}
"""
names = ("labelMaximum", "monitorMilliseconds", "claimPollMilliseconds", "claimAttempts", "pollMilliseconds", "minimumBytes", "progressMilliseconds", "reclaimIntervalMilliseconds", "watchPollMilliseconds", "pollMaximumMilliseconds", "pollBackoffBasisPoints")
helpers += "fn number(name: &str) -> u64 { match name {" + ",".join(json.dumps(name) + " => " + str(policy[name]) for name in names) + ',_ => panic!("missing policy: {name}") } }\n'
cut = lambda start, end: src[src.index(start):src.index(end)]
helpers += cut("fn write_atomic", "fn age_ms")
helpers += cut("pub struct Admission", "/// 🎟️ An admitted command")
helpers += cut("pub struct Lease", "    /// 🔒️ Whether no other measured writer") + "}\n"
helpers += cut("impl Drop for Lease", "fn beat")
helpers += cut("fn monitor", "/// 🔒️ A shared flag a caller").replace("super::headroom::", "headroom::")
helpers += r"""
fn run_case(root: &Path, start: bool, at_claim: bool, record: &str, expected: &str) {
    std::fs::create_dir_all(root).unwrap();
    let ledger = directory(root);
    let waiting = ledger.join("exact.json");
    if record == "waiting-blocked" { std::fs::write(&ledger, "blocked").unwrap(); }
    let pending = waiting.clone();
    let calls = AtomicUsize::new(0);
    let fail_running = record == "running-blocked";
    let measured = move || {
        let call = calls.fetch_add(1, Ordering::SeqCst);
        if call == 1 && fail_running {
            std::fs::remove_file(&pending).unwrap();
            std::fs::create_dir(&pending).unwrap();
        }
        (if call == 0 { start } else { at_claim })
            .then_some(Facts { volume_bytes: 100 * 1024 * 1024 * 1024, free_bytes: 90 * 1024 * 1024 * 1024 })
    };
    let classes = ["component".to_owned()];
    let request = Admission {
        root, classes: &classes, temperature: "warm", label: "fixture", language: "en",
        minimum_bytes: None, minimum_free_bytes: Some(5 * 1024 * 1024 * 1024),
        headroom_yield_milliseconds: None, id: Some("exact".to_owned()),
    };
    let mut report = |_| ();
    let mut ports = Ports { measure: Arc::new(measured), reclaim: Arc::new(|_, _| false), soft: &|_| (), cancelled: &|| false, report: &mut report };
    let actual = match admit(&request, &mut ports) {
        Ok(_lease) => "admitted",
        Err(Refused::Unmeasured) => "unmeasured",
        Err(Refused::Full) => "full",
        Err(error) => panic!("unexpected admission outcome: {error:?}"),
    };
    assert_eq!(actual, expected, "{record}, first measure {start}, claim measure {at_claim}");
    assert!(!waiting.is_file());
    std::fs::remove_dir_all(root).unwrap();
}

fn verify_collection_cancellation(root: &Path) {
    std::fs::create_dir_all(root).unwrap();
    let cancel = Arc::new(AtomicBool::new(false));
    let observed = Arc::new(AtomicBool::new(false));
    let from_collector = cancel.clone();
    let collector_observed = observed.clone();
    let cancelled = || cancel.load(Ordering::Acquire);
    let mut report = |_| ();
    let mut ports = Ports {
        measure: Arc::new(|| Some(Facts { volume_bytes: 10 * 1024 * 1024 * 1024, free_bytes: 1024 })),
        reclaim: Arc::new(move |_, interrupted| {
            from_collector.store(true, Ordering::Release);
            collector_observed.store(interrupted(), Ordering::Release);
            false
        }),
        soft: &|_| (), cancelled: &cancelled, report: &mut report,
    };
    let classes = ["component".to_owned()];
    let request = Admission {
        root, classes: &classes, temperature: "warm", label: "fixture", language: "en",
        minimum_bytes: None, minimum_free_bytes: Some(4096),
        headroom_yield_milliseconds: None, id: Some("during-collection".to_owned()),
    };
    assert_eq!(admit(&request, &mut ports).err(), Some(Refused::Cancelled));
    assert!(observed.load(Ordering::Acquire));
    assert!(!directory(root).join("during-collection.json").exists());
    std::fs::remove_dir_all(root).unwrap();
}

fn main() {
    let output = PathBuf::from(std::env::args().nth(1).unwrap());
    verify_collection_cancellation(&output.join("custody-cancellation"));
"""
for i, row in enumerate(rows):
    args = [str(row["start"]).lower(), str(row["atClaim"]).lower(), json.dumps(row["record"]), json.dumps(row["expected"])]
    helpers += f'    run_case(&output.join("custody-{i}"), {", ".join(args)});\n'
helpers += '    println!("' + str(len(rows)) + ' native custody scenarios and collector cancellation passed with isolated ports");\n}\n'
out.write_text(helpers, encoding="utf-8")
