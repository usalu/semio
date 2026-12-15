//! 🛡️ The one place that detaches a disk image, the Rust twin of `detachDiskImageV1`: it reads the kernel listing right before each polite and each forced detach and refuses unless the mount (or the device of the caller's own attach) still maps to the expected image; protected images need the owner capability.
//! @see ./🟦️.ts
//! @see ./🧬️schema/🔣️.json

use semio_framework_io_ordered_json::Json;
use std::{fs, path::{Path, PathBuf}, process::Command, sync::LazyLock};

static SCHEMA: LazyLock<Json> = LazyLock::new(|| Json::parse(include_str!("🧬️schema/🔣️.json")).expect("authored detach schema"));
fn at<'a>(value: &'a Json, path: &[&str]) -> &'a Json { static NULL: Json = Json::Null; path.iter().fold(value, |value, key| value.get(key).unwrap_or(&NULL)) }
fn definition(name: &str) -> &'static Json { at(&SCHEMA, &["definitions", name, "const"]) }
fn words(json: &Json) -> Vec<String> { json.as_array().iter().filter_map(Json::as_str).map(str::to_owned).collect() }
fn fill(template: &str, values: &[(&str, &str)]) -> String { values.iter().fold(template.to_owned(), |text, (key, value)| text.replace(&format!("<{key}>"), value)) }
fn program() -> &'static str { at(definition("Protocol"), &["program"]).as_str().unwrap_or("/usr/bin/hdiutil") }

/// 💿️ One attached image of the kernel listing: backing file, whole-disk devices and mount points.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row { pub image: String, pub devices: Vec<String>, pub mounts: Vec<String> }

/// 🔥️ How far a busy image may be forced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Force { Never, Unheld, Always, Direct }

/// 🛡️ What one detach asks for (see the TypeScript twin `ImageDetachRequestV1`).
#[derive(Clone, Copy, Debug)]
pub struct Request<'a> { pub image: &'a str, pub mount: Option<&'a str>, pub device: Option<&'a str>, pub device_attached_by_caller: bool, pub root: Option<&'a str>, pub force: Force }

/// 🔑️ The capability of the module that owns a protected volume.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Owner(&'static str);

/// 🔑️ Issues the owner capability of a protected volume; only the modules the schema lists may call it (law test).
pub fn issue_owner(id: &str) -> Owner {
    let row = definition("Protected").as_array().iter().find(|row| at(row, &["owner"]).as_str() == Some(id)).unwrap_or_else(|| panic!("unknown protected image owner {id}"));
    Owner(at(row, &["owner"]).as_str().map_or("", |name| Box::leak(name.to_owned().into_boxed_str())))
}

/// 🧭️ The pure verdict of the listing against the request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict { Detach { target: String, mounts: Vec<String> }, Refuse(String) }

fn refuse(reason: &str) -> Verdict { Verdict::Refuse(reason.to_owned()) }

fn protected_by(path: &str, kind: &str, real: &dyn Fn(&str) -> String) -> Option<String> {
    for candidate in [path.to_owned(), real(path)] {
        let mut parts: Vec<&str> = candidate.split('/').filter(|part| !part.is_empty()).collect();
        let name = parts.pop().unwrap_or("");
        for row in definition("Protected").as_array() {
            let parent = words(at(row, &["parent"]));
            let tail = parts.len() >= parent.len() && parent.iter().enumerate().all(|(index, part)| parts[parts.len() - parent.len() + index] == part);
            if tail && words(at(row, &[kind])).iter().any(|row| row == name) { return at(row, &["owner"]).as_str().map(str::to_owned); }
        }
    }
    None
}

/// 🛡️ Tells whether a backing image or a mount point is on the protected list.
pub fn is_protected(path: &str, real: &dyn Fn(&str) -> String) -> bool { protected_by(path, "images", real).is_some() || protected_by(path, "mounts", real).is_some() }

/// 🔎️ The whole disk of a device (`/dev/disk30s1` is `/dev/disk30`), `None` for anything that is no disk device.
pub fn whole_disk(device: &str) -> Option<String> {
    let rest = device.strip_prefix("/dev/disk")?;
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0 { return None; }
    let mut tail = &rest[digits..];
    while let Some(slice) = tail.strip_prefix('s') {
        let count = slice.bytes().take_while(u8::is_ascii_digit).count();
        if count == 0 { return None; }
        tail = &slice[count..];
    }
    if tail.is_empty() { Some(format!("/dev/disk{}", &rest[..digits])) } else { None }
}

/// 🧭️ Decides, from one fresh listing alone, whether the request may detach; the twin of `planImageDetachV1`, equal to it on the shared vectors.
pub fn plan(rows: &[Row], request: &Request<'_>, owner: Option<&str>, real: &dyn Fn(&str) -> String) -> Verdict {
    let denied = |path: &str, kind: &str| protected_by(path, kind, real).is_some_and(|row| Some(row.as_str()) != owner);
    let image = real(request.image);
    if denied(request.image, "images") { return refuse("protected-image"); }
    if request.mount.is_none() && request.device.is_none() { return refuse("no-target"); }
    let mut by_mount: Option<Vec<&Row>> = None;
    let mut by_device: Option<Vec<&Row>> = None;
    let mut whole = String::new();
    if let Some(mount) = request.mount {
        if !mount.starts_with('/') || mount.starts_with("/dev/") { return refuse("not-a-mount"); }
        let found = real(mount);
        if let Some(root) = request.root { if !found.starts_with(&format!("{}/", real(root).trim_end_matches('/'))) { return refuse("outside-root"); } }
        if denied(&found, "mounts") { return refuse("protected-mount"); }
        let listed: Vec<&Row> = rows.iter().filter(|row| row.mounts.iter().any(|at| real(at) == found)).collect();
        if listed.is_empty() { return refuse("unlisted"); }
        by_mount = Some(listed);
    }
    if let Some(device) = request.device {
        let Some(disk) = whole_disk(device) else { return refuse("not-a-device") };
        whole = disk;
        if request.mount.is_none() && !request.device_attached_by_caller { return refuse("device-not-own"); }
        let listed: Vec<&Row> = rows.iter().filter(|row| row.devices.contains(&whole)).collect();
        if listed.is_empty() { return refuse("unlisted"); }
        by_device = Some(listed);
    }
    let listed: Vec<&Row> = by_mount.clone().or_else(|| by_device.clone()).unwrap_or_default();
    if listed.iter().any(|row| denied(&row.image, "images")) { return refuse("protected-image"); }
    if let (Some(mounted), Some(devices)) = (&by_mount, &by_device) {
        if mounted.iter().any(|row| !devices.contains(row)) || devices.iter().any(|row| !mounted.contains(row)) { return refuse("device-reused"); }
    }
    if listed.iter().any(|row| real(&row.image) != image) { return refuse(if by_mount.is_none() { "device-reused" } else { "other-image" }); }
    Verdict::Detach { target: request.mount.map_or(whole, str::to_owned), mounts: listed.iter().flat_map(|row| row.mounts.iter().cloned()).collect() }
}

#[derive(Clone, Debug)]
enum Token { Open { name: String, empty: bool }, Close, Text(String) }

fn decode(text: &str) -> String { text.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&") }

fn tokens(text: &str) -> Vec<Token> {
    let mut found = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        if let Some(body) = rest.strip_prefix('<') {
            let skip = if body.starts_with('?') { "?>" } else if body.starts_with("!--") { "-->" } else { ">" };
            let end = body.find(skip).map_or(body.len(), |at| at + skip.len());
            let tag = &body[..end.saturating_sub(skip.len()).min(body.len())];
            rest = &body[end.min(body.len())..];
            if body.starts_with('?') || body.starts_with('!') { continue; }
            if tag.starts_with('/') { found.push(Token::Close); continue; }
            let empty = tag.ends_with('/');
            let name: String = tag.chars().take_while(char::is_ascii_alphabetic).collect();
            found.push(Token::Open { name, empty });
        } else {
            let end = rest.find('<').unwrap_or(rest.len());
            found.push(Token::Text(decode(&rest[..end])));
            rest = &rest[end..];
        }
    }
    found
}

fn value(items: &[Token], at: &mut usize) -> Option<Json> {
    while let Some(Token::Text(_)) = items.get(*at) { *at += 1; }
    let Some(Token::Open { name, empty }) = items.get(*at).cloned() else { return None };
    *at += 1;
    match name.as_str() {
        "true" | "false" => { if !empty { *at += 1; } Some(Json::Bool(name == "true")) }
        "dict" | "array" => {
            let mut object = Json::obj();
            let mut list = Vec::new();
            if !empty {
                loop {
                    match items.get(*at)? {
                        Token::Text(_) => { *at += 1; }
                        Token::Close => { *at += 1; break; }
                        Token::Open { .. } if name == "array" => list.push(value(items, at)?),
                        Token::Open { name: key, .. } => {
                            if key != "key" { return None; }
                            *at += 1;
                            let text = if let Some(Token::Text(text)) = items.get(*at) { *at += 1; text.clone() } else { String::new() };
                            *at += 1;
                            object.set(&text, value(items, at)?);
                        }
                    }
                }
            }
            Some(if name == "dict" { object } else { Json::Arr(list) })
        }
        _ => {
            let mut body = String::new();
            if !empty { if let Some(Token::Text(text)) = items.get(*at) { body = text.clone(); *at += 1; } *at += 1; }
            Some(if name == "integer" { body.trim().parse::<i64>().map_or(Json::Null, Json::Int) } else if name == "real" { body.trim().parse::<f64>().map_or(Json::Null, Json::Float) } else { Json::Str(body) })
        }
    }
}

/// 📄️ Reads an XML property list (`hdiutil info -plist`) into JSON, the twin of `parseDiskImagePlistV1`; the independent oracle is `plutil -convert json`.
pub fn parse_plist(text: &str) -> Option<Json> {
    let items = tokens(text);
    let mut at = 0;
    while let Some(Token::Text(_)) = items.get(at) { at += 1; }
    if let Some(Token::Open { name, .. }) = items.get(at) { if name == "plist" { at += 1; } }
    value(&items, &mut at)
}

/// 🧲️ Reduces the parsed `hdiutil info -plist` to rows; backing files go through `real`.
pub fn rows_of_info(document: &Json, real: &dyn Fn(&str) -> String) -> Vec<Row> {
    at(document, &["images"]).as_array().iter().filter_map(|row| {
        let path = at(row, &["image-path"]).as_str().filter(|path| !path.is_empty())?;
        let entities = at(row, &["system-entities"]).as_array();
        let mut devices: Vec<String> = Vec::new();
        for entity in entities { if let Some(device) = at(entity, &["dev-entry"]).as_str() { let whole = whole_disk(device).unwrap_or_else(|| device.to_owned()); if !devices.contains(&whole) { devices.push(whole); } } }
        let mounts = entities.iter().filter_map(|entity| at(entity, &["mount-point"]).as_str().map(str::to_owned)).collect();
        Some(Row { image: real(path), devices, mounts })
    }).collect()
}

/// 🔎️ Resolves a path through links, or lexically when it does not exist.
pub fn real_path(path: &str) -> String { fs::canonicalize(path).unwrap_or_else(|_| PathBuf::from(path)).to_string_lossy().into_owned() }

/// 🧪️ A finished command: exit status (`None` when it never ran or was killed), output and failure text.
#[derive(Clone, Debug, Default)]
pub struct Ran { pub status: Option<i32>, pub stdout: String, pub message: String }

/// 🔌️ The effects of a detach: one command run; callers with their own bounded, cancellable runner implement it.
pub trait Ports { fn run(&self, program: &str, args: &[String]) -> Ran; }

/// ⚙️ The system runner (no time bound; bounded callers bring their own `Ports`).
pub struct SystemPorts;
impl Ports for SystemPorts {
    fn run(&self, program: &str, args: &[String]) -> Ran {
        match Command::new(program).args(args).output() {
            Ok(out) => Ran { status: out.status.code(), stdout: String::from_utf8_lossy(&out.stdout).into_owned(), message: String::from_utf8_lossy(&out.stderr).trim().to_owned() },
            Err(error) => Ran { status: None, stdout: String::new(), message: error.to_string() },
        }
    }
}

/// 📋️ What a detach did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome { pub detached: bool, pub forced: bool, pub reason: Option<String>, pub status: Option<i32>, pub message: String }

fn done(detached: bool, forced: bool, reason: Option<&str>, ran: Option<&Ran>) -> Outcome {
    Outcome { detached, forced, reason: reason.map(str::to_owned), status: ran.and_then(|ran| ran.status), message: ran.map_or_else(String::new, |ran| ran.message.clone()) }
}

fn fill_all(template: &Json, values: &[(&str, &str)]) -> Vec<String> { words(template).iter().map(|part| fill(part, values)).collect() }

/// 📋️ Lists the attached images through the port, `None` when the listing failed.
pub fn list_images(ports: &dyn Ports, real: &dyn Fn(&str) -> String) -> Option<Vec<Row>> {
    let ran = ports.run(program(), &words(at(definition("Protocol"), &["listArguments"])));
    if ran.status != Some(0) { return None; }
    Some(rows_of_info(&parse_plist(&ran.stdout)?, real))
}

fn holders(ports: &dyn Ports, mounts: &[String]) -> i64 {
    let protocol = definition("Protocol");
    let mut sum = 0;
    for mount in mounts {
        let ran = ports.run(at(protocol, &["holderProgram"]).as_str().unwrap_or("/usr/sbin/lsof"), &fill_all(at(protocol, &["holderArguments"]), &[("mount", mount)]));
        match ran.status {
            Some(1) => {}
            Some(0) => sum += ran.stdout.lines().filter(|line| line.len() > 1 && line.starts_with('p') && line[1..].bytes().all(|byte| byte.is_ascii_digit())).collect::<std::collections::BTreeSet<_>>().len() as i64,
            _ => return -1,
        }
    }
    sum
}

/// 🛡️ The one way to detach a disk image: reads the listing right before each polite and each forced detach, refuses unless the target still maps to `request.image`, never touches a protected image without the owner capability, and forces only as `request.force` allows. `cancelled` is polled before each step.
pub fn detach(ports: &dyn Ports, request: &Request<'_>, owner: Option<Owner>, real: &dyn Fn(&str) -> String, cancelled: &dyn Fn() -> bool) -> Outcome {
    let protocol = definition("Protocol");
    let owner = owner.map(|owner| owner.0);
    let verdict = |ports: &dyn Ports| -> Result<(String, Vec<String>), String> {
        match list_images(ports, real) { None => Err("listing-failed".to_owned()), Some(rows) => match plan(&rows, request, owner, real) { Verdict::Detach { target, mounts } => Ok((target, mounts)), Verdict::Refuse(reason) => Err(reason) } }
    };
    if cancelled() { return done(false, false, Some("cancelled"), None); }
    let (target, mounts) = match verdict(ports) { Ok(found) => found, Err(reason) => return done(false, false, Some(&reason), None) };
    if cancelled() { return done(false, false, Some("cancelled"), None); }
    let mut polite = Ran::default();
    let mut target = target;
    if request.force != Force::Direct {
        polite = ports.run(program(), &fill_all(at(protocol, &["politeArguments"]), &[("target", &target)]));
        if polite.status == Some(0) { return done(true, false, None, None); }
        if request.force == Force::Never { return done(false, false, Some("busy"), Some(&polite)); }
        if request.force == Force::Unheld {
            let count = holders(ports, &mounts);
            if count != 0 { return done(false, false, Some(if count < 0 { "holders-unknown" } else { "holders" }), Some(&polite)); }
        }
        if cancelled() { return done(false, false, Some("cancelled"), Some(&polite)); }
        target = match verdict(ports) { Ok((found, _)) => found, Err(reason) => return done(false, false, Some(&reason), Some(&polite)) };
    }
    let forced = ports.run(program(), &fill_all(at(protocol, &["forceArguments"]), &[("target", &target)]));
    if forced.status == Some(0) { done(true, true, None, None) } else { done(false, true, Some("failed"), Some(&forced)) }
}

/// 📣️ The bilingual line of a refusal (`English / Deutsch`).
pub fn refusal_text(reason: &str, values: &[(&str, &str)]) -> String {
    let row = at(definition("Refusals"), &[reason]);
    ["en", "de"].iter().map(|language| fill(at(row, &[language]).as_str().unwrap_or(reason), values)).collect::<Vec<_>>().join(" / ")
}

/// 🧱️ Convenience for tests and callers: the path as text.
pub fn text_of(path: &Path) -> String { path.to_string_lossy().into_owned() }

/// 🧱️ One row of the kernel mount table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MountRow { pub device: String, pub mount: String }

/// 🧾️ Reads the output of `mount` (`/dev/disk5s3 on /private/tmp/x (apfs, local)`) into rows; the twin of `parseMountTableV1`.
pub fn parse_mount_table(text: &str, real: &dyn Fn(&str) -> String) -> Vec<MountRow> {
    text.lines().filter_map(|line| {
        let (device, rest) = line.split_once(" on ")?;
        if device.is_empty() || device.contains(char::is_whitespace) || !rest.ends_with(')') { return None; }
        let at = rest.rfind(" (")?;
        if rest[at + 2..rest.len() - 1].contains(')') || at == 0 { return None; }
        Some(MountRow { device: device.to_owned(), mount: real(&rest[..at]) })
    }).collect()
}

/// 🛡️ What an unmount of one volume asks for (see `VolumeUnmountRequestV1`).
#[derive(Clone, Copy, Debug)]
pub struct UnmountRequest<'a> { pub mount: &'a str, pub device: Option<&'a str>, pub root: Option<&'a str>, pub force: bool, pub direct: bool, pub by_device: bool }

/// 🧭️ Decides from one fresh mount table whether the unmount may run; the twin of `planVolumeUnmountV1`: `Ok(target)` or `Err(reason)`.
pub fn plan_unmount(table: &[MountRow], request: &UnmountRequest<'_>, owner: Option<&str>, real: &dyn Fn(&str) -> String) -> Result<String, String> {
    if !request.mount.starts_with('/') || request.mount.starts_with("/dev/") { return Err("not-a-mount".to_owned()); }
    let found = real(request.mount);
    if let Some(root) = request.root { if !found.starts_with(&format!("{}/", real(root).trim_end_matches('/'))) { return Err("outside-root".to_owned()); } }
    if protected_by(&found, "mounts", real).is_some_and(|row| Some(row.as_str()) != owner) { return Err("protected-mount".to_owned()); }
    let rows: Vec<&MountRow> = table.iter().filter(|row| real(&row.mount) == found).collect();
    if rows.is_empty() { return Err("unlisted".to_owned()); }
    if request.device.is_some_and(|device| rows.iter().any(|row| row.device != device)) { return Err("device-reused".to_owned()); }
    Ok(if request.by_device { request.device.map_or(request.mount, |device| device.strip_prefix("/dev/").unwrap_or(device)).to_owned() } else { request.mount.to_owned() })
}

/// 🛡️ Unmounts one volume the caller mounted itself (never an image): re-reads the mount table before the polite and before the forced `diskutil unmount`; the twin of `unmountVolumeV1`.
pub fn unmount_volume(ports: &dyn Ports, request: &UnmountRequest<'_>, owner: Option<Owner>, real: &dyn Fn(&str) -> String, cancelled: &dyn Fn() -> bool) -> Outcome {
    let protocol = definition("Protocol");
    let owner = owner.map(|owner| owner.0);
    let target = |ports: &dyn Ports| -> Result<String, String> {
        let ran = ports.run(at(protocol, &["mountProgram"]).as_str().unwrap_or("/sbin/mount"), &[]);
        if ran.status != Some(0) { return Err("listing-failed".to_owned()); }
        plan_unmount(&parse_mount_table(&ran.stdout, real), request, owner, real)
    };
    let program = at(protocol, &["unmountProgram"]).as_str().unwrap_or("/usr/sbin/diskutil");
    if cancelled() { return done(false, false, Some("cancelled"), None); }
    let first = match target(ports) { Ok(found) => found, Err(reason) => return done(false, false, Some(&reason), None) };
    let mut polite = Ran::default();
    let mut again = first.clone();
    if !request.direct {
        polite = ports.run(program, &fill_all(at(protocol, &["unmountArguments"]), &[("target", &first)]));
        if polite.status == Some(0) { return done(true, false, None, None); }
        if !request.force { return done(false, false, Some("busy"), Some(&polite)); }
        if cancelled() { return done(false, false, Some("cancelled"), Some(&polite)); }
        again = match target(ports) { Ok(found) => found, Err(reason) => return done(false, false, Some(&reason), Some(&polite)) };
    }
    let forced = ports.run(program, &fill_all(at(protocol, &["forceUnmountArguments"]), &[("target", &again)]));
    if forced.status == Some(0) { done(true, true, None, None) } else { done(false, true, Some("failed"), Some(&forced)) }
}

/// 🔁️ Lifts a runner that answers its output text or fails with its message (the runners of the native image crates) to `Ports`: a failure keeps its message and the status named in `exited with status N`.
pub struct ThrowingPorts<F: Fn(&str, &[String]) -> Result<String, String>>(pub F);
impl<F: Fn(&str, &[String]) -> Result<String, String>> Ports for ThrowingPorts<F> {
    fn run(&self, program: &str, args: &[String]) -> Ran {
        match (self.0)(program, args) {
            Ok(stdout) => Ran { status: Some(0), stdout, message: String::new() },
            Err(message) => {
                let status = message.split("exited with status ").nth(1).and_then(|rest| rest.split(|c: char| !c.is_ascii_digit()).next()).and_then(|digits| digits.parse().ok()).unwrap_or(1);
                Ran { status: Some(status), stdout: String::new(), message }
            }
        }
    }
}

/// 🚧️ The error text of an outcome that did not detach: a tool failure keeps its own message, a refusal its bilingual line.
pub fn failure_text(outcome: &Outcome, values: &[(&str, &str)]) -> String {
    if outcome.status.is_some() && !outcome.message.is_empty() { outcome.message.clone() } else { refusal_text(outcome.reason.as_deref().unwrap_or("failed"), values) }
}
