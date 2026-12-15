//! 🧪️ The grow protocol against the independent oracle of the TypeScript twin and the cycle against a recording port.

use semio_framework_io_ordered_json::Json;
use semio_framework_native_image_grow::*;
use std::sync::Mutex;

fn cases() -> Json { Json::parse(include_str!("🔣️.json")).expect("fixture") }

#[test]
fn admission_and_receipt_equal_the_oracle() {
    let cases = cases();
    for case in cases.get("admission").unwrap().as_array() {
        let n = |key: &str| case.get(key).unwrap().as_f64().map(|value| value as u64);
        let verdict = admission(n("currentBytes").unwrap(), n("targetBytes").unwrap(), n("hostFreeBytes")).unwrap();
        assert_eq!(verdict.name(), case.get("expected").unwrap().as_str().unwrap(), "{}", case.get("name").unwrap().as_str().unwrap());
    }
    for case in cases.get("receipt").unwrap().as_array() {
        let fs = case.get("filesystemBytes").unwrap().as_f64().unwrap() as u64;
        let next = grown_receipt(&Json::obj().with("version", Json::Int(1)), fs);
        assert_eq!(next.get("size").unwrap().as_f64(), case.get("size").unwrap().as_f64());
        assert_eq!(next.get("maximumPhysicalBytes").unwrap().as_f64(), case.get("maximumPhysicalBytes").unwrap().as_f64());
        assert_eq!(next.get("version").unwrap().as_f64(), Some(1.0));
    }
}

#[test]
fn unaligned_sizes_are_refused_and_arguments_are_closed() {
    assert!(admission(1, 1000, None).is_err());
    assert!(resize_arguments(1000, "x").is_err());
    assert_eq!(resize_arguments(209715200, "/a/fixed.dmg").unwrap(), ["resize", "-size", "200m", "/a/fixed.dmg"]);
}

#[test]
fn messages_render_in_both_languages_with_their_values() {
    let values = Json::obj().with("image", Json::str("graph")).with("from", Json::Int(8)).with("to", Json::Float(16.0));
    let note = both("current", &values);
    assert_eq!(note, "Image graph already holds 8 MiB, its target is 16 MiB. / Image graph fasst bereits 8 MiB, sein Ziel sind 16 MiB.");
    let row = Row::skipped("graph", "current", "current", values);
    assert_eq!(row.json().get("kind").unwrap().as_str(), Some("current"));
    assert_eq!(Row::failed("graph", "boom\nmore", 200).json().get("note").unwrap().as_str(), Some("graph: boom"));
}

struct Recorder { log: Mutex<Vec<String>>, attached: Mutex<Option<String>>, fail_resize: bool }

impl GrowPort for Recorder {
    fn attached_device(&self, cleanup: bool) -> Result<Option<String>, String> { self.log.lock().unwrap().push(format!("find{}", if cleanup { "-cleanup" } else { "" })); Ok(self.attached.lock().unwrap().clone()) }
    fn detach(&self, device: &str, _: bool) -> Result<(), String> { self.log.lock().unwrap().push(format!("detach {device}")); *self.attached.lock().unwrap() = None; Ok(()) }
    fn attach(&self, _: bool) -> Result<(), String> { self.log.lock().unwrap().push("attach".into()); *self.attached.lock().unwrap() = Some("/dev/disk9".into()); Ok(()) }
    fn resize(&self, bytes: u64) -> Result<(), String> { self.log.lock().unwrap().push(format!("resize {bytes}")); if self.fail_resize { Err("hdiutil exited with 22".into()) } else { Ok(()) } }
    fn backing_bytes(&self) -> u64 { 7 }
    fn mounts_canonically(&self) -> bool { true }
    fn dispose(&self) { self.log.lock().unwrap().push("dispose".into()); }
}

fn run(port: &Recorder) -> (Result<Outcome, String>, Vec<String>) {
    let steps = Mutex::new(Vec::new());
    let control = Control { cancelled: &|| false, progress: &|line| steps.lock().unwrap().push(line.to_owned()) };
    (grow(port, &control, 209715200, "graph"), steps.into_inner().unwrap())
}

#[test]
fn an_attached_image_is_detached_stretched_and_attached_again_in_four_steps() {
    let port = Recorder { log: Mutex::new(Vec::new()), attached: Mutex::new(Some("/dev/disk9".into())), fail_resize: false };
    let (result, steps) = run(&port);
    assert_eq!(result, Ok(Outcome { before_bytes: 7, after_bytes: 7 }));
    assert_eq!(*port.log.lock().unwrap(), ["find", "detach /dev/disk9", "resize 209715200", "find-cleanup", "attach", "dispose"]);
    assert_eq!(steps.first().map(String::as_str), Some("storage-grow:graph:0/4"));
    assert_eq!(steps.last().map(String::as_str), Some("storage-grow:graph:4/4"));
}

#[test]
fn a_failed_stretch_still_attaches_the_image_again_and_reports_the_failure() {
    let port = Recorder { log: Mutex::new(Vec::new()), attached: Mutex::new(Some("/dev/disk9".into())), fail_resize: true };
    let (result, _) = run(&port);
    assert_eq!(result, Err("hdiutil exited with 22".into()));
    assert!(port.log.lock().unwrap().contains(&"attach".to_owned()));
}

#[test]
fn a_cancelled_cycle_stops_before_it_touches_anything() {
    let port = Recorder { log: Mutex::new(Vec::new()), attached: Mutex::new(None), fail_resize: false };
    let control = Control { cancelled: &|| true, progress: &|_| {} };
    assert_eq!(grow(&port, &control, 209715200, "graph"), Err("cancelled".into()));
    assert!(port.log.lock().unwrap().is_empty());
}

#[test]
fn a_busy_backing_is_retried_with_doubling_pauses_and_other_failures_are_not() {
    let (mut calls, pauses) = (0, Mutex::new(Vec::new()));
    let result = retry_busy(|| { calls += 1; if calls < 3 { Err("/usr/bin/hdiutil exited with 35".into()) } else { Ok(()) } }, |ms| pauses.lock().unwrap().push(ms));
    assert_eq!(result, Ok(()));
    assert_eq!(*pauses.lock().unwrap(), [500, 1000]);
    assert_eq!(retry_busy(|| Err("hdiutil exited with 22".into()), |_| {}), Err("hdiutil exited with 22".into()));
}

#[test]
fn a_resize_waits_on_a_held_backing_until_it_is_free_within_the_declared_deadline() {
    let (probes, sleeps) = (Mutex::new(0u32), Mutex::new(Vec::<u64>::new()));
    let clock = Mutex::new(0u64);
    let held = || { let mut count = probes.lock().unwrap(); *count += 1; *count <= 2 };
    let now = || *clock.lock().unwrap();
    let sleep = |ms: u64| { sleeps.lock().unwrap().push(ms); *clock.lock().unwrap() += ms; };
    assert_eq!(wait_backing_free(&held, &now, &sleep, &|| false), Ok(()));
    assert_eq!(*probes.lock().unwrap(), 3);
    assert_eq!(*sleeps.lock().unwrap(), [250, 250]);
    let (forever, spent) = (|| true, Mutex::new(0u64));
    let tick = |ms: u64| *spent.lock().unwrap() += ms;
    let stuck = wait_backing_free(&forever, &|| *spent.lock().unwrap(), &tick, &|| false).unwrap_err();
    assert!(stuck.contains(" / ") && *spent.lock().unwrap() >= 120000 && *spent.lock().unwrap() < 120250);
    assert_eq!(wait_backing_free(&forever, &|| 0, &|_| {}, &|| true), Err("cancelled".into()));
}
