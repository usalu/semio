//! ⏸️ Reads bounded Warden suspensions and accounts for them in another owner’s lease.

use serde_json::Value;
use std::sync::LazyLock;

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("Warden pause schema"));

/// 🧾️ An authenticated suspension and its bounded, completed intervals.
#[derive(Clone, Debug)]
pub struct Pause {
    pub suspended: u64,
    pub resumed: Option<u64>,
    history: Vec<(u64, u64)>,
}

/// 🕰️ Decodes the timing fields and refuses elapsed or overlapping interval claims.
pub fn timing(value: &Value) -> Option<Pause> {
    let suspended = value["suspendedAtMs"].as_u64().filter(|time| *time > 0)?;
    let resumed = match value.get("resumedAtMs") {
        Some(end) => Some(end.as_u64().filter(|end| *end >= suspended)?),
        None => None,
    };
    let mut history = Vec::new();
    if let Some(rows) = value.get("history") {
        let rows = rows.as_array()?;
        if rows.len() as u64 > SCHEMA["definitions"]["Protocol"]["const"]["maximumHistory"].as_u64()? { return None; }
        let mut previous_end = 0;
        for row in rows {
            if row.as_object()?.len() != 2 { return None; }
            let start = row["suspendedAtMs"].as_u64().filter(|start| *start > 0 && *start >= previous_end)?;
            let end = row["resumedAtMs"].as_u64().filter(|end| *end >= start && *end <= suspended)?;
            history.push((start, end));
            previous_end = end;
        }
    }
    Some(Pause { suspended, resumed, history })
}

/// ⏱️ Measures eligible heartbeat time, excluding suspensions before the first genuine expiry.
pub fn elapsed(last_seen: u64, at: u64, timeout: u64, pause: Option<Pause>) -> u64 {
    let mut credited = 0;
    if let Some(pause) = pause {
        for (start, end) in pause.history.into_iter().chain([(pause.suspended, pause.resumed.unwrap_or(at))]) {
            if start > at || start.saturating_sub(last_seen).saturating_sub(credited) >= timeout { break; }
            credited += end.min(at).saturating_sub(last_seen.max(start));
        }
    }
    at.saturating_sub(last_seen).saturating_sub(credited)
}

/// 🔏️ Proves a pause against the live POSIX subject and the machine Warden.
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub fn read(root: &std::path::Path, pid: u64, expected_start: Option<&str>, at: u64) -> Option<Pause> {
    read_inner(root, pid, expected_start, at, true)
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn read_inner(root: &std::path::Path, pid: u64, expected_start: Option<&str>, at: u64, retry: bool) -> Option<Pause> {
    use std::{fs, io::Read, os::unix::fs::{MetadataExt, OpenOptionsExt}, process::Command};
    unsafe extern "C" { fn getuid() -> u32; }

    static WARDEN: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).expect("Warden schema"));
    let policy = &WARDEN["definitions"]["Policy"]["const"];
    let root = root.join(policy["directory"].as_str()?);
    let protocol = &SCHEMA["definitions"]["Protocol"]["const"];
    let identity = |value: &Value| {
        let start = value["start"].as_str()?;
        let pid = u32::try_from(value["pid"].as_u64()?).ok()?;
        (value.as_object()?.len() == 2 && pid > 0 && !start.is_empty() && start.chars().count() <= 128).then_some(pid)
    };
    let pid = u32::try_from(pid).ok().filter(|pid| *pid > 0)?;
    let dir = root.join(protocol["directory"].as_str()?);
    let folder = fs::symlink_metadata(&dir).ok()?;
    let owner = unsafe { getuid() };
    if !folder.is_dir() || folder.uid() != owner || folder.mode() & 0o077 != 0 { return None; }
    let path = dir.join(format!("{pid}.json"));
    #[cfg(target_os = "macos")]
    const READ_FLAGS: i32 = 0x0100 | 0x0004;
    #[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "arm")))]
    const READ_FLAGS: i32 = 0x8000 | 0x0800;
    #[cfg(all(target_os = "linux", not(any(target_arch = "aarch64", target_arch = "arm"))))]
    const READ_FLAGS: i32 = 0x20000 | 0x0800;
    let read = |path: &std::path::Path, permission_mask| {
        let file = fs::OpenOptions::new().read(true).custom_flags(READ_FLAGS).open(path).ok()?;
        let before = file.metadata().ok()?;
        let limit = protocol["maximumBytes"].as_u64()?;
        if !before.is_file() || before.uid() != owner || before.mode() & permission_mask != 0 || before.nlink() != 1
            || !(2..=limit).contains(&before.len()) { return None; }
        let mut bytes = Vec::new();
        (&file).take(limit + 1).read_to_end(&mut bytes).ok()?;
        let after = file.metadata().ok()?;
        if bytes.len() as u64 != before.len() || before.len() != after.len() || before.ctime() != after.ctime()
            || before.ctime_nsec() != after.ctime_nsec() || before.mtime() != after.mtime() || before.mtime_nsec() != after.mtime_nsec() { return None; }
        serde_json::from_slice::<Value>(&bytes).ok()
    };
    let receipt = read(&path, 0o077)?;
    let fields = receipt.as_object()?;
    let warden = identity(&receipt["warden"])?;
    let subject = &receipt["subject"];
    let receipt_start = subject["start"].as_str()?;
    if receipt["version"].as_u64()? != 1 || identity(subject)? != pid
        || expected_start.is_some_and(|start| start != receipt_start) || !fields.keys().all(|key|
        matches!(key.as_str(),"version"|"subject"|"warden"|"suspendedAtMs"|"resumedAtMs"|"history")) { return None; }
    let pause = timing(&receipt)?;
    let age = protocol["maximumAgeMs"].as_u64()?;
    if pause.suspended > at { return None; }

    let ps = |pid: u32, kind: &str| {
        let locale = if cfg!(target_os = "macos") { "en_US.UTF-8" } else { "C.UTF-8" };
        let bin = if cfg!(target_os = "macos") { "/bin/ps" } else { "/usr/bin/ps" };
        let output = Command::new(bin).env("LC_ALL", locale).args(["-o", kind, "-p", &pid.to_string()]).output().ok()?;
        output.status.success().then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
    };
    if ps(pid, "lstart=")? != receipt_start { return None; }
    if let Some(time) = pause.resumed {
        let checked = if time > at && retry {
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_millis();
            at.max(u64::try_from(now).ok()?)
        } else { at };
        if time > checked || checked - time > age { return None; }
    } else {
        if at - pause.suspended > age { return None; }
        let authority = read(&root.join(policy["lockFile"].as_str()?), 0o022).is_some_and(|lock| lock == receipt["warden"])
            && ps(warden, "lstart=").as_deref() == receipt["warden"]["start"].as_str();
        if !authority || !ps(pid, "state=").is_some_and(|state| state.starts_with('T')) {
            if !retry { return None; }
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_millis();
            let checked = at.max(u64::try_from(now).ok()?);
            let latest = read_inner(root.parent()?, u64::from(pid), Some(receipt_start), checked, false)?;
            return (latest.suspended == pause.suspended && latest.resumed.is_some()).then_some(latest);
        }
    }
    Some(pause)
}

#[cfg(all(test, any(target_os = "linux", target_os = "macos")))]
mod tests {
    use serde_json::json;
    use std::{fs, os::unix::fs::{DirBuilderExt, OpenOptionsExt}, path::PathBuf, process::{Child, Command}};

    struct Fixture(Child, PathBuf);
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
            let _ = fs::remove_dir_all(&self.1);
        }
    }

    #[test]
    fn protected_pause_receipt_requires_the_real_owner() {
        let start = |pid: u32| {
            let locale = if cfg!(target_os = "macos") { "en_US.UTF-8" } else { "C.UTF-8" };
            let output = Command::new("/bin/ps").env("LC_ALL", locale).args(["-o","lstart=","-p",&pid.to_string()]).output().unwrap();
            String::from_utf8(output.stdout).unwrap().trim().to_owned()
        };
        let root = std::env::temp_dir().join(format!("semio-pause-{}",std::process::id()));
        let folder = root.join("warden/pauses");
        fs::DirBuilder::new().recursive(true).mode(0o700).create(&folder).unwrap();
        let process = Command::new("/bin/sleep").arg("30").spawn().unwrap();
        let fixture = Fixture(process, root);
        let pid = fixture.0.id();
        let warden_pid = std::process::id();
        let subject = json!({"pid":pid,"start":start(pid)});
        let warden = json!({"pid":warden_pid,"start":start(warden_pid)});
        let read = || super::read(&fixture.1,u64::from(pid),subject["start"].as_str(),92000);
        let path = folder.join(format!("{pid}.json"));
        let publish = |value: &serde_json::Value| {
            let mut file = fs::OpenOptions::new().write(true).truncate(true).create(true).mode(0o600).open(&path).unwrap();
            serde_json::to_writer(&mut file, value).unwrap();
        };
        let mut receipt = json!({"version":1,"subject":subject,"warden":warden,"suspendedAtMs":1000});
        publish(&receipt);
        assert!(read().is_none());
        fs::write(fixture.1.join("warden/lock.json"),serde_json::to_vec(&warden).unwrap()).unwrap();
        assert!(read().is_none());
        assert!(Command::new("/bin/kill").args(["-STOP",&pid.to_string()]).status().unwrap().success());
        let open = (0..20).find_map(|_| {
            let pause = read();
            if pause.is_none() { std::thread::sleep(std::time::Duration::from_millis(5)); }
            pause
        }).unwrap();
        assert!(open.resumed.is_none());
        receipt["resumedAtMs"] = json!(92000);
        publish(&receipt);
        assert!(Command::new("/bin/kill").args(["-CONT",&pid.to_string()]).status().unwrap().success());
        assert_eq!(read().unwrap().resumed, Some(92000));
        assert!(super::read(&fixture.1,u64::from(pid),Some("different"),92000).is_none());
        fs::hard_link(path, fixture.1.join("other")).unwrap();
        assert!(read().is_none());
    }
}
