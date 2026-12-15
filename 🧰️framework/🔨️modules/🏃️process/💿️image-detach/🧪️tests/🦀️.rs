//! 🧪️ The Rust twin of the detach port against the shared vectors (also answered by the Python oracle of the TypeScript tests), and its executor against a scripted listing: a reused device number, the CAS bundle, a mount of another image, the force paths.

use semio_framework_image_detach::*;
use semio_framework_io_ordered_json::Json;
use std::{cell::{Cell, RefCell}, collections::BTreeSet};

fn vectors() -> Json { Json::parse(include_str!("🔣️.json")).expect("vectors") }
fn real(path: &str) -> String { path.to_owned() }
fn text(json: &Json, key: &str) -> Option<String> { json.get(key).and_then(Json::as_str).map(str::to_owned) }
fn strings(json: Option<&Json>) -> Vec<String> { json.map(|json| json.as_array().iter().filter_map(Json::as_str).map(str::to_owned).collect()).unwrap_or_default() }
fn rows(json: &Json) -> Vec<Row> { json.as_array().iter().map(|row| Row { image: text(row, "image").unwrap(), devices: strings(row.get("devices")), mounts: strings(row.get("mounts")) }).collect() }

#[test]
fn the_plan_equals_the_shared_table() {
    let vectors = vectors();
    for case in vectors.get("plan").unwrap().as_array() {
        let request = case.get("request").unwrap();
        let (image, mount, device, root) = (text(request, "image").unwrap(), text(request, "mount"), text(request, "device"), text(request, "root"));
        let request = Request { image: &image, mount: mount.as_deref(), device: device.as_deref(), device_attached_by_caller: request.get("deviceAttachedByCaller").and_then(Json::as_bool).unwrap_or(false), root: root.as_deref(), force: Force::Never };
        let owner = text(case, "owner");
        let verdict = plan(&rows(case.get("rows").unwrap()), &request, owner.as_deref(), &real);
        let expected = case.get("expected").unwrap();
        let name = text(case, "name").unwrap();
        match (&verdict, text(expected, "action").unwrap().as_str()) {
            (Verdict::Detach { target, mounts }, "detach") => { assert_eq!(Some(target.clone()), text(expected, "target"), "{name}"); assert_eq!(*mounts, strings(expected.get("mounts")), "{name}"); }
            (Verdict::Refuse(reason), "refuse") => assert_eq!(Some(reason.clone()), text(expected, "reason"), "{name}"),
            _ => panic!("{name}: {verdict:?}"),
        }
    }
}

#[test]
fn the_plist_reader_equals_the_shared_rows() {
    for case in vectors().get("plists").unwrap().as_array() {
        let document = parse_plist(&text(case, "text").unwrap()).expect("plist");
        assert_eq!(rows_of_info(&document, &real), rows(case.get("rows").unwrap()), "{}", text(case, "name").unwrap());
    }
}

#[test]
fn the_protected_list_names_the_cas_volume_only() {
    for path in ["/Users/u/.cache/semio/cas.sparsebundle", "/Users/u/.cache/semio/cas", "/Users/u/.cache/semio/cas.dmg", "/Users/u/.cache/semio/cas.next", "/Users/u/.cache/semio/cas.migrating.sparsebundle"] { assert!(is_protected(path, &real), "{path}"); }
    for path in ["/tmp/x/cas.sparsebundle", "/Users/u/.cache/semio/other.sparsebundle", "/Users/u/.cache/cas", "/tmp/x/fixed.dmg"] { assert!(!is_protected(path, &real), "{path}"); }
    assert_eq!(whole_disk("/dev/disk30s1").as_deref(), Some("/dev/disk30"));
    assert_eq!(whole_disk("/dev/disk9s1x"), None);
    assert!(refusal_text("busy", &[("image", "i")]).contains(" / "));
}

struct Script { listings: Vec<Vec<Row>>, reads: Cell<usize>, calls: RefCell<Vec<String>>, polite: i32, force: i32, holders: (i32, &'static str) }
impl Script {
    fn new(listings: Vec<Vec<Row>>) -> Self { Script { listings, reads: Cell::new(0), calls: RefCell::new(Vec::new()), polite: 0, force: 0, holders: (1, "") } }
    fn detaches(&self) -> Vec<String> { self.calls.borrow().iter().filter(|call| call.contains("hdiutil detach")).cloned().collect() }
}
fn plist(rows: &[Row]) -> String {
    let body: String = rows.iter().map(|row| format!("<dict><key>image-path</key><string>{}</string><key>system-entities</key><array>{}</array></dict>", row.image, row.devices.iter().map(|device| format!("<dict><key>dev-entry</key><string>{device}</string>{}</dict>", row.mounts.iter().map(|mount| format!("<key>mount-point</key><string>{mount}</string>")).collect::<String>())).collect::<String>())).collect();
    format!("<?xml version=\"1.0\"?><plist version=\"1.0\"><dict><key>images</key><array>{body}</array></dict></plist>")
}
impl Ports for Script {
    fn run(&self, program: &str, args: &[String]) -> Ran {
        self.calls.borrow_mut().push(format!("{program} {}", args.join(" ")));
        if args.first().map(String::as_str) == Some("info") { let at = self.reads.get().min(self.listings.len() - 1); self.reads.set(self.reads.get() + 1); return Ran { status: Some(0), stdout: plist(&self.listings[at]), message: String::new() }; }
        if program.ends_with("lsof") { return Ran { status: Some(self.holders.0), stdout: self.holders.1.to_owned(), message: String::new() }; }
        let forced = args.get(1).map(String::as_str) == Some("-force");
        Ran { status: Some(if forced { self.force } else { self.polite }), stdout: String::new(), message: String::new() }
    }
}
fn own() -> Row { Row { image: "/tmp/x/fixed.dmg".into(), devices: vec!["/dev/disk9".into()], mounts: vec!["/tmp/x/mnt".into()] } }
fn cas() -> Row { Row { image: "/Users/u/.cache/semio/cas.sparsebundle".into(), devices: vec!["/dev/disk30".into()], mounts: vec!["/Users/u/.cache/semio/cas".into()] } }
fn request<'a>(mount: Option<&'a str>, device: Option<&'a str>, force: Force) -> Request<'a> { Request { image: "/tmp/x/fixed.dmg", mount, device, device_attached_by_caller: device.is_some(), root: None, force } }
const NEVER: &dyn Fn() -> bool = &|| false;

#[test]
fn a_reused_device_number_and_the_cas_bundle_are_never_detached() {
    let other = Row { image: "/tmp/x/other.dmg".into(), devices: vec!["/dev/disk9".into()], mounts: vec!["/tmp/x/o".into()] };
    let script = Script::new(vec![vec![other]]);
    let outcome = detach(&script, &request(None, Some("/dev/disk9s1"), Force::Always), None, &real, NEVER);
    assert_eq!(outcome.reason.as_deref(), Some("device-reused"));
    assert!(script.detaches().is_empty());
    let script = Script::new(vec![vec![cas()]]);
    assert_eq!(detach(&script, &request(None, Some("/dev/disk30"), Force::Always), None, &real, NEVER).reason.as_deref(), Some("protected-image"));
    assert_eq!(detach(&script, &request(Some("/Users/u/.cache/semio/cas"), None, Force::Always), None, &real, NEVER).reason.as_deref(), Some("protected-mount"));
    assert!(script.detaches().is_empty());
}

#[test]
fn only_the_owner_detaches_the_cas_bundle() {
    let script = Script::new(vec![vec![cas()]]);
    let mut asked = request(Some("/Users/u/.cache/semio/cas"), None, Force::Never);
    asked.image = "/Users/u/.cache/semio/cas.sparsebundle";
    assert!(!detach(&script, &asked, None, &real, NEVER).detached);
    assert!(detach(&script, &asked, Some(issue_owner("cas-volume")), &real, NEVER).detached);
    assert_eq!(script.detaches(), ["/usr/bin/hdiutil detach /Users/u/.cache/semio/cas"]);
}

#[test]
fn the_force_paths_reread_the_listing_and_respect_the_holders() {
    let mut script = Script::new(vec![vec![own()], vec![own()]]);
    script.polite = 16;
    assert_eq!(detach(&script, &request(Some("/tmp/x/mnt"), None, Force::Never), None, &real, NEVER).reason.as_deref(), Some("busy"));
    script.holders = (0, "p1\ncbun\np1\n");
    assert_eq!(detach(&script, &request(Some("/tmp/x/mnt"), None, Force::Unheld), None, &real, NEVER).reason.as_deref(), Some("holders"));
    script.holders = (2, "");
    assert_eq!(detach(&script, &request(Some("/tmp/x/mnt"), None, Force::Unheld), None, &real, NEVER).reason.as_deref(), Some("holders-unknown"));
    script.holders = (1, "");
    script.reads.set(0);
    script.calls.borrow_mut().clear();
    let outcome = detach(&script, &request(Some("/tmp/x/mnt"), None, Force::Unheld), None, &real, NEVER);
    assert!(outcome.detached && outcome.forced);
    assert_eq!(script.detaches(), ["/usr/bin/hdiutil detach /tmp/x/mnt", "/usr/bin/hdiutil detach -force /tmp/x/mnt"]);
    assert_eq!(script.calls.borrow().iter().filter(|call| call.contains(" info ")).count(), 2);
    let swapped = Row { image: "/tmp/x/other.dmg".into(), ..own() };
    let mut late = Script::new(vec![vec![own()], vec![swapped]]);
    late.polite = 16;
    assert_eq!(detach(&late, &request(Some("/tmp/x/mnt"), None, Force::Always), None, &real, NEVER).reason.as_deref(), Some("other-image"));
    assert_eq!(late.detaches(), ["/usr/bin/hdiutil detach /tmp/x/mnt"]);
    assert_eq!(detach(&script, &request(Some("/tmp/x/mnt"), None, Force::Never), None, &real, &|| true).reason.as_deref(), Some("cancelled"));
}

#[test]
fn a_random_listing_never_detaches_anything_but_the_expected_unprotected_image() {
    let (mut seed, mut detaches) = (20261214u64, 0);
    let mut next = |bound: u64| { seed = (seed * 1103515245 + 12345) % 2147483648; (seed >> 8) % bound };
    let images = ["/tmp/x/fixed.dmg", "/tmp/x/other.dmg", "/Users/u/.cache/semio/cas.sparsebundle", "/Users/u/.cache/semio/cas.dmg", "/tmp/y/z.sparsebundle"];
    let mounts = ["/tmp/x/mnt", "/tmp/x/o", "/Users/u/.cache/semio/cas", "/tmp/y/m", "/tmp/x/mnt/nested"];
    for _ in 0..3000 {
        let listing: Vec<Row> = (0..next(5)).map(|_| Row { image: images[next(5) as usize].into(), devices: vec![format!("/dev/disk{}", next(12))], mounts: if next(4) == 0 { vec![] } else { vec![mounts[next(5) as usize].into()] } }).collect();
        let pick = listing.get(next(5) as usize % listing.len().max(1)).filter(|_| next(4) != 0);
        let image = pick.map_or(images[next(5) as usize], |row| row.image.as_str());
        let mount = if next(3) == 0 { None } else { Some(pick.and_then(|row| row.mounts.first().map(String::as_str)).unwrap_or(mounts[next(5) as usize])) };
        let device = if next(2) == 0 { Some(match pick { Some(row) => format!("{}s{}", row.devices[0], next(3)), None => format!("/dev/disk{}s{}", next(12), next(3)) }) } else { None };
        let attached = next(2) == 0;
        let ask = Request { image, mount, device: device.as_deref(), device_attached_by_caller: attached, root: None, force: Force::Never };
        let owner = if next(5) == 0 { Some("cas-volume") } else { None };
        let Verdict::Detach { target, .. } = plan(&listing, &ask, owner, &real) else { continue };
        detaches += 1;
        let hit: BTreeSet<&str> = listing.iter().filter(|row| match mount { Some(mount) => row.mounts.iter().any(|at| at == mount), None => row.devices.contains(&target) }).map(|row| row.image.as_str()).collect();
        assert!(!hit.is_empty() && hit.iter().all(|found| *found == image));
        if owner.is_none() { assert!(!is_protected(image, &real)); }
        if mount.is_none() { assert!(attached); }
    }
    assert!(detaches > 50);
}

#[test]
fn the_volume_unmount_equals_the_shared_table() {
    let vectors = vectors();
    for case in vectors.get("unmount").unwrap().as_array() {
        let request = case.get("request").unwrap();
        let (mount, device, root) = (text(request, "mount").unwrap(), text(request, "device"), text(request, "root"));
        let table: Vec<MountRow> = case.get("table").unwrap().as_array().iter().map(|row| MountRow { device: text(row, "device").unwrap(), mount: text(row, "mount").unwrap() }).collect();
        let ask = UnmountRequest { mount: &mount, device: device.as_deref(), root: root.as_deref(), force: false, direct: false, by_device: false };
        let owner = text(case, "owner");
        let expected = case.get("expected").unwrap();
        let verdict = plan_unmount(&table, &ask, owner.as_deref(), &real);
        let name = text(case, "name").unwrap();
        match (verdict, text(expected, "action").unwrap().as_str()) {
            (Ok(target), "unmount") => assert_eq!(Some(target), text(expected, "target"), "{name}"),
            (Err(reason), "refuse") => assert_eq!(Some(reason), text(expected, "reason"), "{name}"),
            (other, _) => panic!("{name}: {other:?}"),
        }
    }
    for case in vectors.get("tables").unwrap().as_array() {
        let rows: Vec<MountRow> = case.get("rows").unwrap().as_array().iter().map(|row| MountRow { device: text(row, "device").unwrap(), mount: text(row, "mount").unwrap() }).collect();
        assert_eq!(parse_mount_table(&text(case, "text").unwrap(), &real), rows, "{}", text(case, "name").unwrap());
    }
}

#[test]
fn a_volume_unmount_rereads_the_table_and_never_touches_the_cas_mount() {
    struct Mounts { reads: Cell<usize>, calls: RefCell<Vec<String>> }
    impl Ports for Mounts {
        fn run(&self, program: &str, args: &[String]) -> Ran {
            self.calls.borrow_mut().push(format!("{program} {}", args.join(" ")));
            if program == "/sbin/mount" { let n = self.reads.get(); self.reads.set(n + 1); return Ran { status: Some(0), stdout: format!("{} on /tmp/k (apfs, local)\n", if n == 0 { "/dev/disk5s3" } else { "/dev/disk9s1" }), message: String::new() }; }
            Ran { status: Some(1), ..Ran::default() }
        }
    }
    let ports = Mounts { reads: Cell::new(0), calls: RefCell::new(Vec::new()) };
    let ask = UnmountRequest { mount: "/tmp/k", device: Some("/dev/disk5s3"), root: None, force: true, direct: false, by_device: false };
    assert_eq!(unmount_volume(&ports, &ask, None, &real, NEVER).reason.as_deref(), Some("device-reused"));
    assert_eq!(ports.calls.borrow().iter().filter(|call| call.contains("unmount")).count(), 1);
    let cas = Mounts { reads: Cell::new(0), calls: RefCell::new(Vec::new()) };
    let ask = UnmountRequest { mount: "/Users/u/.cache/semio/cas", device: None, root: None, force: true, direct: false, by_device: false };
    assert_eq!(unmount_volume(&cas, &ask, None, &real, NEVER).reason.as_deref(), Some("protected-mount"));
    assert!(plan_unmount(&[MountRow { device: "/dev/disk30s1".into(), mount: "/Users/u/.cache/semio/cas".into() }], &ask, None, &real) == Err("protected-mount".into()));
}
