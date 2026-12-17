//! 👟️ The in-place kick: returns the blocks a mounted image freed to the host while the image stays mounted and in use.
//! @see ../🧬️schema/🔣️.json
//! @see https://ss64.com/mac/diskutil.html
//! @see https://man7.org/linux/man-pages/man8/fstrim.8.html

use semio_framework_repo_cargo_unit_hashes_policy::{policy, say};
use semio_framework_image_detach as image_detach;
use semio_framework_repo_cargo_lanes as lanes;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn rule(name: &str) -> &'static Value { &policy()["kick"][name] }
fn number(name: &str) -> u64 { rule(name).as_u64().expect("kick policy number") }
fn mechanism(platform: &str, name: &str) -> &'static Value { &policy()["kick"]["mechanisms"][platform][name] }
fn words(platform: &str, name: &str, values: &[(&str, &str)]) -> Vec<String> {
    mechanism(platform, name).as_array().expect("mechanism arguments").iter().filter_map(Value::as_str).map(|part| values.iter().fold(part.to_owned(), |text, (key, value)| text.replace(&format!("<{key}>"), value))).collect()
}
fn text(platform: &str, name: &str) -> &'static str { mechanism(platform, name).as_str().expect("mechanism text") }

/// 🏃️ Runs one command and answers its standard output; the error is its failure text.
pub type Runner<'a> = &'a dyn Fn(&str, &[String]) -> Result<String, String>;

/// 🛡️ Unmounts the scratch volume the kick mounted itself through the one detach port: the mount table is re-read first and the mount must still be that volume device (`force` follows a polite refusal).
fn unmount(runner: Runner<'_>, scratch: &Path, device: &str, force: bool) -> Result<(), String> {
    let mount = scratch.to_string_lossy().into_owned();
    let device = format!("/dev/{device}");
    let request = image_detach::UnmountRequest { mount: &mount, device: Some(&device), root: None, force, direct: false, by_device: true };
    let outcome = image_detach::unmount_volume(&image_detach::ThrowingPorts(|program: &str, args: &[String]| runner(program, args)), &request, None, &image_detach::real_path, &|| false);
    if outcome.detached { Ok(()) } else { Err(image_detach::failure_text(&outcome, &[("mount", &mount), ("image", "")])) }
}

/// 🐤️ A test file written and deleted inside the sibling volume: how many bytes it was and what the backing held right after its write.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Canary { pub bytes: u64, pub allocated_after_write: u64 }

/// 🔌️ The effects of one kick: `ensure` prepares what the platform needs, `kick` makes the filesystem flush its trim, `allocated` reads the host blocks of the backing and `dispose` undoes every effect of the cycle, also after a failure.
pub trait Port {
    fn ensure(&mut self) -> Result<(), String>;
    fn kick(&mut self) -> Result<(), String>;
    fn allocated(&self) -> u64;
    fn dispose(&mut self) -> Result<(), String>;
    fn canary(&self) -> Option<Canary> { None }
}

/// 🚦️ Cancellation, progress and the settle sleep of a kick.
pub struct Hooks<'a> { pub cancelled: &'a dyn Fn() -> bool, pub progress: &'a dyn Fn(usize, usize), pub sleep: &'a dyn Fn(u64) }

/// 📊️ The host allocation before and after one kick, whether it stopped shrinking within the bound and whether the kick provably works.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome { pub before_bytes: u64, pub after_bytes: u64, pub settled: bool, pub effective: bool, pub canary_bytes: Option<u64>, pub canary_returned_bytes: Option<u64> }

/// 💥️ A cancelled kick or the failures of the kick and of its disposal, all retained.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure { Cancelled, Failed(Vec<String>) }

/// 🧭️ Whether an operating system returns freed blocks while the image stays mounted (`darwin`, `linux`); Windows is `offline-only`.
pub fn supported(platform: &str) -> bool { matches!(platform, "darwin" | "linux") }

/// 🔢️ The bytes that came back after the canary was written: the sum of every decrease between consecutive allocation samples starting at the allocation right after the write. Pure.
pub fn returned_bytes(allocated_after_write: u64, samples: &[u64]) -> u64 {
    let (mut previous, mut returned) = (allocated_after_write, 0);
    for sample in samples { returned += previous.saturating_sub(*sample); previous = *sample; }
    returned
}

/// 🔢️ Whether a canary of `bytes` came back: the returned bytes reach the percentage of it. Pure.
pub fn canary_returned(bytes: u64, returned: u64) -> bool { returned * 100 >= bytes * number("canaryReturnedPercent") }

/// ⏳️ Until when an image whose kick returned nothing is left alone. Pure.
pub fn backoff_until(now_ms: u64) -> u64 { now_ms + number("ineffectiveBackoffMilliseconds") }

/// 💬️ The line of an image whose kick is ineffective, in `en`, `de` or both.
pub fn ineffective(language: &str, image: &str, returned: &str, written: &str) -> String { say("kickIneffective", language, &[("image", image.to_owned()), ("returned", returned.to_owned()), ("written", written.to_owned())]) }

fn settle(port: &dyn Port, hooks: &Hooks<'_>, samples: &mut Vec<u64>) -> Result<bool, Failure> {
    let (mut last, mut stable, mut waited) = (port.allocated(), 0, 0);
    samples.push(last);
    while stable < number("settleStablePolls") && waited < number("maximumSettleMilliseconds") {
        if (hooks.cancelled)() { return Err(Failure::Cancelled); }
        (hooks.sleep)(number("settlePollMilliseconds"));
        waited += number("settlePollMilliseconds");
        let now = port.allocated();
        samples.push(now);
        stable = if now == last { stable + 1 } else { 0 };
        last = now;
    }
    Ok(stable >= number("settleStablePolls"))
}

/// 👟️ Returns the blocks the mounted image freed without detaching it, resizing it or touching its busy volume: prepares the platform, kicks, waits until the host allocation stops shrinking, and always disposes. Cancellation is honored between steps and polls; a failure of the kick and of the disposal are both retained.
pub fn kick(port: &mut dyn Port, hooks: &Hooks<'_>) -> Result<Outcome, Failure> {
    let total = number("progressSteps") as usize;
    let mut samples = Vec::new();
    if (hooks.cancelled)() { return Err(Failure::Cancelled); }
    (hooks.progress)(0, total);
    let before = port.allocated();
    let mut failures: Vec<Failure> = Vec::new();
    let mut settled = false;
    let mut body = || -> Result<bool, Failure> {
        port.ensure().map_err(|error| Failure::Failed(vec![error]))?;
        if (hooks.cancelled)() { return Err(Failure::Cancelled); }
        (hooks.progress)(1, total);
        port.kick().map_err(|error| Failure::Failed(vec![error]))?;
        (hooks.progress)(2, total);
        settle(&*port, hooks, &mut samples)
    };
    match body() { Ok(done) => settled = done, Err(failure) => failures.push(failure) }
    if let Err(error) = port.dispose() { failures.push(Failure::Failed(vec![error])); }
    if failures.len() > 1 {
        return Err(Failure::Failed(failures.into_iter().flat_map(|failure| match failure { Failure::Failed(rows) => rows, Failure::Cancelled => vec!["cancelled".to_owned()] }).collect()));
    }
    if let Some(failure) = failures.pop() { return Err(failure); }
    (hooks.progress)(total, total);
    if settled { settle(&*port, hooks, &mut samples)?; }
    let after = samples.last().copied().unwrap_or_else(|| port.allocated());
    let canary = port.canary();
    let returned = canary.map(|row| { let mut all = samples.clone(); all.push(after); returned_bytes(row.allocated_after_write, &all) });
    Ok(Outcome { before_bytes: before, after_bytes: after, settled, effective: match (canary, returned) { (Some(row), Some(back)) => canary_returned(row.bytes, back), _ => after < before }, canary_bytes: canary.map(|row| row.bytes), canary_returned_bytes: returned })
}

/// 🧾️ The value of a property list in the XML form of `diskutil` and `hdiutil` (`dict`, `array`, `string`, `integer`, `real`, `true`, `false`); `Null` for what it cannot read.
pub fn plist(source: &str) -> Value {
    fn element(source: &str, at: &mut usize) -> Option<Value> {
        loop {
            let open = source[*at..].find('<')? + *at;
            let close = source[open..].find('>')? + open;
            let tag = &source[open + 1..close];
            *at = close + 1;
            if tag.starts_with('?') || tag.starts_with('!') || tag.starts_with("plist") { continue; }
            if tag.starts_with('/') { return None; }
            let empty = tag.ends_with('/');
            let name = tag.trim_end_matches('/').split_whitespace().next().unwrap_or("");
            let leaf = |at: &mut usize| -> String { let end = source[*at..].find('<').map_or(source.len(), |end| end + *at); let body = source[*at..end].to_owned(); *at = source[end..].find('>').map_or(source.len(), |gt| gt + end + 1); unescape(&body) };
            return Some(match name {
                "dict" => { let mut map = serde_json::Map::new(); if !empty { loop { let Some(name) = property(source, at) else { break }; let Some(value) = element(source, at) else { break }; map.insert(name, value); } } Value::Object(map) }
                "array" => { let mut rows = Vec::new(); if !empty { while let Some(value) = element(source, at) { rows.push(value); } } Value::Array(rows) }
                "string" | "date" | "data" => if empty { Value::String(String::new()) } else { Value::String(leaf(&mut *at)) },
                "integer" => leaf(&mut *at).trim().parse::<i64>().map_or(Value::Null, Value::from),
                "real" => leaf(&mut *at).trim().parse::<f64>().map_or(Value::Null, Value::from),
                "true" => Value::Bool(true),
                "false" => Value::Bool(false),
                _ => Value::Null,
            });
        }
    }
    fn property(source: &str, at: &mut usize) -> Option<String> {
        let open = source[*at..].find('<')? + *at;
        let close = source[open..].find('>')? + open;
        if &source[open + 1..close] != "key" { *at = close + 1; return None; }
        let end = source[close..].find('<')? + close;
        let name = unescape(&source[close + 1..end]);
        *at = source[end..].find('>')? + end + 1;
        Some(name)
    }
    element(source, &mut 0).unwrap_or(Value::Null)
}

fn unescape(raw: &str) -> String { raw.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&") }

#[cfg(unix)]
fn allocated_of(path: &Path) -> u64 { use std::os::unix::fs::MetadataExt; std::fs::symlink_metadata(path).map_or(0, |row| row.blocks() * 512) }
#[cfg(not(unix))]
fn allocated_of(path: &Path) -> u64 { std::fs::symlink_metadata(path).map_or(0, |row| row.len()) }
#[cfg(unix)]
fn device_of(path: &Path) -> Option<u64> { use std::os::unix::fs::MetadataExt; std::fs::symlink_metadata(path).ok().map(|row| row.dev()) }
#[cfg(not(unix))]
fn device_of(_: &Path) -> Option<u64> { None }

fn find<'a>(value: &'a Value, key: &str) -> Option<&'a Value> { value.get(key) }
fn rows<'a>(value: Option<&'a Value>) -> Vec<&'a Value> { value.and_then(Value::as_array).map(|rows| rows.iter().collect()).unwrap_or_default() }

/// 🍎️ The macOS port: `diskutil info` names the APFS container of the mount point, `diskutil apfs list` finds the sibling volume and `diskutil apfs addVolume -nomount` creates it online when absent. The kick mounts the sibling at a private scratch directory and unmounts it: the unmount makes the container flush its trim to the UNMAP-capable image stack while the main volume stays mounted and in use. Disposal unmounts again (forced when it must), deletes the sibling and removes the scratch directory.
pub struct Darwin<'a> { pub image: PathBuf, pub mount_point: PathBuf, pub run: Runner<'a>, pub cleanup: Runner<'a>, pub allocated: Option<&'a dyn Fn(&Path) -> u64>, device: Option<String>, scratch: Option<PathBuf>, mounted: bool, measured: Option<Canary> }

impl<'a> Darwin<'a> {
    pub fn new(image: &Path, mount_point: &Path, run: Runner<'a>, cleanup: Runner<'a>) -> Self { Darwin { image: image.to_owned(), mount_point: mount_point.to_owned(), run, cleanup, allocated: None, device: None, scratch: None, mounted: false, measured: None } }
    fn size(&self) -> u64 { self.allocated.map_or_else(|| allocated_of(&self.image), |read| read(&self.image)) }
    fn program(&self) -> &'static str { text("darwin", "program") }
    fn sibling(&self, container: &str) -> Result<Option<String>, String> {
        let listed = plist(&(self.run)(self.program(), &words("darwin", "listArguments", &[("container", container)]))?);
        for entry in rows(find(&listed, text("darwin", "containersKey"))) {
            for volume in rows(find(entry, text("darwin", "volumesKey"))) {
                if volume.get(text("darwin", "nameKey")).and_then(Value::as_str) == Some(text("darwin", "volumeName")) {
                    if let Some(device) = volume.get(text("darwin", "deviceKey")).and_then(Value::as_str) { return Ok(Some(device.to_owned())); }
                }
            }
        }
        Ok(None)
    }
    fn probe(&mut self, directory: &Path) -> std::io::Result<()> {
        use std::io::Write;
        let parent = directory.parent().unwrap_or(directory);
        if device_of(directory) == device_of(parent) { return Ok(()); }
        let room = lanes::volume_bytes(self.image.parent().unwrap_or(parent)).map_or(0, |(_, free)| free);
        if room < number("canaryBytes") * number("canaryHostFreeMultiplier") { return Ok(()); }
        let file = directory.join(rule("canaryFile").as_str().expect("canary file"));
        let mut handle = std::fs::File::create(&file)?;
        let chunk = vec![7u8; 1 << 20];
        let mut done = 0;
        while done < number("canaryBytes") { handle.write_all(&chunk)?; done += chunk.len() as u64; }
        handle.sync_all()?;
        drop(handle);
        self.measured = Some(Canary { bytes: number("canaryBytes"), allocated_after_write: self.size() });
        std::fs::remove_file(&file)?;
        if let Ok(handle) = std::fs::File::open(directory) { let _ = handle.sync_all(); }
        Ok(())
    }
}

impl Port for Darwin<'_> {
    fn ensure(&mut self) -> Result<(), String> {
        let mount = self.mount_point.to_string_lossy().into_owned();
        let info = plist(&(self.run)(self.program(), &words("darwin", "infoArguments", &[("mountPoint", &mount)]))?);
        let container = info.get(text("darwin", "containerKey")).and_then(Value::as_str).filter(|name| name.strip_prefix("disk").is_some_and(|rest| !rest.is_empty() && rest.bytes().all(|byte| byte.is_ascii_digit()))).ok_or_else(|| format!("storage.apfs-container-of-required {mount}"))?.to_owned();
        let owners = plist(&(self.run)(&semio_framework_native_image_attach::program(text("darwin", "ownerProgram")), &words("darwin", "ownerArguments", &[]))?);
        let image = self.image.to_string_lossy().into_owned();
        let belongs = rows(find(&owners, text("darwin", "imagesKey"))).into_iter().find(|row| row.get(text("darwin", "imagePathKey")).and_then(Value::as_str) == Some(image.as_str())).is_some_and(|row| rows(row.get(text("darwin", "entitiesKey"))).iter().any(|entity| entity.get(text("darwin", "entryKey")).and_then(Value::as_str) == Some(format!("/dev/{container}").as_str())));
        if !belongs { return Err(format!("storage.apfs-container-does-not-belong-to-the {container} {image}")); }
        self.device = self.sibling(&container)?;
        if self.device.is_none() {
            (self.run)(self.program(), &words("darwin", "addArguments", &[("container", &container), ("filesystem", text("darwin", "filesystem")), ("name", text("darwin", "volumeName"))]))?;
            self.device = self.sibling(&container)?;
        }
        if self.device.is_none() { return Err(format!("storage.sibling-volume-required-in {} {container}", text("darwin", "volumeName"))); }
        Ok(())
    }
    fn kick(&mut self) -> Result<(), String> {
        let device = self.device.clone().ok_or("storage.ensured-sibling-volume-required")?;
        let scratch = std::env::temp_dir().join(format!("{}{}", rule("scratchPrefix").as_str().expect("scratch prefix"), lanes::nonce()));
        std::fs::create_dir_all(&scratch).map_err(|error| error.to_string())?;
        self.scratch = Some(scratch.clone());
        (self.run)(self.program(), &words("darwin", "mountArguments", &[("scratch", &scratch.to_string_lossy()), ("device", &device)]))?;
        self.mounted = true;
        if self.probe(&scratch).is_err() { self.measured = None; }
        unmount(self.run, &scratch, &device, false)?;
        self.mounted = false;
        Ok(())
    }
    fn allocated(&self) -> u64 { self.size() }
    fn canary(&self) -> Option<Canary> { self.measured }
    fn dispose(&mut self) -> Result<(), String> {
        let outcome = (|| -> Result<(), String> {
            if let (true, Some(device), Some(scratch)) = (self.mounted, self.device.clone(), self.scratch.clone()) {
                unmount(self.cleanup, &scratch, &device, true)?;
                self.mounted = false;
            }
            if let (false, Some(device)) = (self.mounted, self.device.clone()) { (self.cleanup)(self.program(), &words("darwin", "deleteArguments", &[("device", &device)]))?; self.device = None; }
            Ok(())
        })();
        if let (Some(scratch), false) = (self.scratch.clone(), self.mounted) {
            if let Err(error) = std::fs::remove_dir(&scratch) { if error.kind() != std::io::ErrorKind::NotFound { return outcome.and(Err(error.to_string())); } }
            self.scratch = None;
        }
        outcome
    }
}

/// 🐧️ The Linux port: the image is a sparse loop file mounted with `discard`, `fstrim` on the mounted filesystem returns its free blocks; nothing is prepared and nothing needs undoing.
pub struct Linux<'a> { pub image: PathBuf, pub mount_point: PathBuf, pub run: Runner<'a>, pub allocated: Option<&'a dyn Fn(&Path) -> u64> }

impl Port for Linux<'_> {
    fn ensure(&mut self) -> Result<(), String> { Ok(()) }
    fn kick(&mut self) -> Result<(), String> { (self.run)(text("linux", "program"), &words("linux", "trimArguments", &[("mountPoint", &self.mount_point.to_string_lossy())])).map(|_| ()) }
    fn allocated(&self) -> u64 { self.allocated.map_or_else(|| allocated_of(&self.image), |read| read(&self.image)) }
    fn dispose(&mut self) -> Result<(), String> { Ok(()) }
}

/// 🏃️ A real command runner: a clean environment, a bound of `commandMilliseconds`, output captured, the child killed on cancellation.
pub fn system_runner<'a>(cancelled: &'a dyn Fn() -> bool) -> impl Fn(&str, &[String]) -> Result<String, String> + 'a { bounded_runner(number("commandMilliseconds"), cancelled) }

/// 🏃️ The same runner with its own deadline in milliseconds: a command that does not end by then is killed and answers `Err`, so a wedged system daemon never blocks the caller beyond it.
pub fn bounded_runner<'a>(deadline_milliseconds: u64, cancelled: &'a dyn Fn() -> bool) -> impl Fn(&str, &[String]) -> Result<String, String> + 'a {
    move |program, args| {
        use std::io::Read;
        use std::process::{Command, Stdio};
        let mut child = Command::new(program).args(args).env_clear().env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin").env("LANG", "C").env("LC_ALL", "C").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|error| format!("{program}: {error}"))?;
        let (mut out, mut err) = (child.stdout.take().expect("stdout"), child.stderr.take().expect("stderr"));
        let reader = std::thread::spawn(move || { let mut text = String::new(); let _ = out.read_to_string(&mut text); text });
        let errors = std::thread::spawn(move || { let mut text = String::new(); let _ = err.read_to_string(&mut text); text });
        let started = std::time::Instant::now();
        let status = loop {
            if let Some(status) = child.try_wait().map_err(|error| error.to_string())? { break status; }
            if cancelled() || started.elapsed().as_millis() as u64 > deadline_milliseconds { let _ = child.kill(); let _ = child.wait(); return Err(format!("{program}: {}", if cancelled() { "cancelled" } else { "timed out" })); }
            std::thread::sleep(std::time::Duration::from_millis(20));
        };
        let (stdout, stderr) = (reader.join().unwrap_or_default(), errors.join().unwrap_or_default());
        if status.success() { Ok(stdout) } else { Err(format!("{program} {}: {}", args.join(" "), stderr.trim())) }
    }
}

/// 🗂️ The commands of a scripted run grouped by `program subcommand`, for tests that replace the operating system.
pub fn scripted<'a>(outputs: &'a BTreeMap<String, Vec<String>>, log: &'a std::cell::RefCell<Vec<String>>) -> impl Fn(&str, &[String]) -> Result<String, String> + 'a {
    let seen = std::cell::RefCell::new(BTreeMap::<String, usize>::new());
    let outputs = outputs.clone();
    move |program, args| {
        let name = Path::new(program).file_name().map_or(String::new(), |name| name.to_string_lossy().into_owned());
        let key = format!("{name} {}", args.first().cloned().unwrap_or_default());
        let index = { let mut seen = seen.borrow_mut(); let slot = seen.entry(key.clone()).or_insert(0); let at = *slot; *slot += 1; at };
        log.borrow_mut().push(format!("{name} {}", args.join(" ")));
        Ok(outputs.get(&key).map_or(String::new(), |values| values[index.min(values.len() - 1)].clone()))
    }
}
