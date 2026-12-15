//! 📈️ Growing an existing fixed image or directory partition: the closed protocol, the rows one pass reports and the idle-image cycle behind tool-independent ports.
//! @see ./🧬️schema/🔣️.json

use semio_framework_io_ordered_json::Json;
use std::{path::Path, sync::LazyLock};

static PROTOCOL: LazyLock<Json> = LazyLock::new(|| document(include_str!("🧬️schema/🔣️.json"), &["definitions", "Protocol", "const"]));
static IMAGE: LazyLock<Json> = LazyLock::new(|| document(include_str!("../../🧬️schema/🔣️.json"), &["definitions", "ImageProtocol", "const"]));
static SPARSE: LazyLock<Json> = LazyLock::new(|| document(include_str!("../🪶️sparse/🧬️schema/🔣️.json"), &["definitions", "Protocol", "const"]));
static DETACH: LazyLock<Json> = LazyLock::new(|| document(include_str!("../🔁️detach/🧬️schema/🔣️.json"), &["definitions", "Policy", "const"]));

fn document(source: &str, path: &[&str]) -> Json { at(&Json::parse(source).expect("authored image schema"), path).clone() }

/// 🔭️ The value at a key path; `Null` where the path does not lead anywhere.
pub fn at<'a>(value: &'a Json, path: &[&str]) -> &'a Json {
    static NULL: Json = Json::Null;
    path.iter().fold(value, |value, key| value.get(key).unwrap_or(&NULL))
}

fn number(value: &Json) -> u64 { value.as_f64().map_or(0, |value| value as u64) }

/// 📐️ The closed protocol of one grow: sizes, trailer, progress steps and the bilingual messages.
pub fn protocol() -> &'static Json { &PROTOCOL }

/// 📏️ The bytes of one image unit; every image size is a whole number of them.
pub fn unit_bytes() -> u64 { number(at(&IMAGE, &["unitBytes"])) }

/// 📏️ The smallest filesystem an image may hold.
pub fn minimum_filesystem_bytes() -> u64 { number(at(&IMAGE, &["minimumFilesystemBytes"])) }

/// 🪶️ The bytes a fresh sparse image occupies on the host before it grows.
pub fn initial_bytes() -> u64 { number(at(&SPARSE, &["initialBytes"])) }

/// 📏️ The bytes the image file holds beyond its filesystem.
pub fn trailer_bytes() -> u64 { number(at(&PROTOCOL, &["trailerBytes"])) }

/// 🏷️ The name of the backing file of an image.
pub const BACKING: &str = "fixed.dmg";

/// 🏷️ The name of the mount directory of an image.
pub const MOUNT: &str = "m";

/// 🏷️ The name of the receipt of an image.
pub fn receipt_name() -> &'static str { at(&PROTOCOL, &["receiptName"]).as_str().unwrap_or("image.json") }

/// 💬️ Renders one closed message in one language; a missing value renders empty.
pub fn text(language: &str, key: &str, values: &Json) -> String {
    let template = at(&PROTOCOL, &["messages", key, language]).as_str().unwrap_or("");
    let mut out = String::new();
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        match rest[open..].find('}') {
            Some(close) if rest[open + 1..open + close].bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_') && close > 1 => {
                out.push_str(&values.get(&rest[open + 1..open + close]).and_then(Json::display).unwrap_or_default());
                rest = &rest[open + close + 1..];
            }
            _ => { out.push('{'); rest = &rest[open + 1..]; }
        }
    }
    out.push_str(rest);
    out
}

/// 🌐️ One message in English and German, joined as the doctor and the stage say it.
pub fn both(key: &str, values: &Json) -> String { format!("{} / {}", text("en", key, values), text("de", key, values)) }

/// 📈️ What one grow pass did with one image: it grew, was skipped for a named reason, or failed.
#[derive(Clone, Debug, PartialEq)]
pub enum Row {
    Grown { id: String, added_bytes: u64 },
    Skipped { id: String, kind: &'static str, values: Json, note: String },
    Failed { id: String, note: String },
}

impl Row {
    /// 🧾️ A skipped row whose note is the closed message `key` of the protocol rendered from `values`.
    pub fn skipped(id: &str, kind: &'static str, key: &str, values: Json) -> Self { let note = both(key, &values); Row::Skipped { id: id.to_owned(), kind, values, note } }

    /// 💥️ A failed row with the first line of the error, at most `limit` characters.
    pub fn failed(id: &str, error: &str, limit: usize) -> Self { Row::Failed { id: id.to_owned(), note: format!("{id}: {}", error.lines().next().unwrap_or("").chars().take(limit).collect::<String>()) } }

    /// 🏷️ The partition the row is about.
    pub fn id(&self) -> &str { match self { Row::Grown { id, .. } | Row::Skipped { id, .. } | Row::Failed { id, .. } => id } }

    /// 🖨️ The row as the stage and the doctor read it.
    pub fn json(&self) -> Json {
        match self {
            Row::Grown { id, added_bytes } => Json::obj().with("id", Json::str(id.as_str())).with("state", Json::str("grown")).with("addedBytes", Json::from(*added_bytes)),
            Row::Skipped { id, kind, values, note } => Json::obj().with("id", Json::str(id.as_str())).with("state", Json::str("skipped")).with("kind", Json::str(*kind)).with("values", values.clone()).with("note", Json::str(note.as_str())),
            Row::Failed { id, note } => Json::obj().with("id", Json::str(id.as_str())).with("state", Json::str("failed")).with("note", Json::str(note.as_str())),
        }
    }
}

/// 🚦️ What a pass may ask of its caller: whether it was cancelled and where progress goes.
pub struct Control<'a> { pub cancelled: &'a (dyn Fn() -> bool + Sync), pub progress: &'a (dyn Fn(&str) + Sync) }

impl Control<'_> {
    /// 🛑️ Fails with `cancelled` once the caller cancelled.
    pub fn check(&self) -> Result<(), String> { if (self.cancelled)() { Err("cancelled".to_owned()) } else { Ok(()) } }
}

/// 🔒️ What the exclusive lease of one image answered: nobody keeps it (a partition without lease directory has none), the guard of the held lease, or that somebody else holds it.
pub enum Leased { Unneeded, Held(Box<dyn Send>), Busy }

/// 🔒️ The only lease a grow takes: the exclusive lease of one image, tried once without waiting.
pub trait ImageLease: Sync { fn try_exclusive(&self, id: &str, directory: &Path) -> Result<Leased, String>; }

/// ⚖️ Whether an image already holds the target, the host cannot hold the larger envelope or the grow may start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Admission { Already, Grow, HostShort }

impl Admission {
    /// 🏷️ The word of the protocol fixtures.
    pub fn name(self) -> &'static str { match self { Admission::Already => "already", Admission::Grow => "grow", Admission::HostShort => "host-short" } }
}

/// 🪶️ The free host bytes a grow to `maximum_physical` needs: `hdiutil resize` refuses any size beyond them although the backing stays sparse.
pub fn sparse_admission_bytes(maximum_physical: u64) -> u64 { maximum_physical + initial_bytes() }

/// ⚖️ Decides what one grow does from three numbers; refuses sizes that are not whole image units.
pub fn admission(current: u64, target: u64, host_free: Option<u64>) -> Result<Admission, String> {
    if target % unit_bytes() != 0 || target < minimum_filesystem_bytes() { return Err("Unit-aligned Native image sizes required".to_owned()); }
    if target <= current { return Ok(Admission::Already); }
    Ok(if host_free.is_some_and(|free| free < sparse_admission_bytes(target).saturating_sub(current)) { Admission::HostShort } else { Admission::Grow })
}

/// 🧮️ The closed `hdiutil resize` arguments that stretch the backing of an image to `filesystem_bytes` without writing a byte.
pub fn resize_arguments(filesystem_bytes: u64, backing: &str) -> Result<Vec<String>, String> {
    if filesystem_bytes % unit_bytes() != 0 || filesystem_bytes < minimum_filesystem_bytes() { return Err("Unit-aligned Native image size required".to_owned()); }
    let field = |key: &str| at(&SPARSE, &[key]).as_str().unwrap_or("").to_owned();
    Ok(vec![field("growVerb"), field("growSizeFlag"), format!("{}{}", filesystem_bytes / unit_bytes(), field("growUnit")), backing.to_owned()])
}

/// 🧾️ The receipt fields a grown image has: the file holds the filesystem plus the trailer, the envelope is the filesystem plus one unit.
pub fn grown_receipt(receipt: &Json, filesystem_bytes: u64) -> Json {
    let mut next = receipt.clone();
    next.set("size", Json::from(filesystem_bytes + trailer_bytes()));
    next.set("filesystemBytes", Json::from(filesystem_bytes));
    next.set("maximumPhysicalBytes", Json::from(filesystem_bytes + unit_bytes()));
    next
}

/// 🔌️ The effects of one grow cycle of an image: the kernel inventory, detach, attach at the canonical mount point, the stretch of the backing and its size.
pub trait GrowPort {
    fn attached_device(&self, cleanup: bool) -> Result<Option<String>, String>;
    fn detach(&self, device: &str, cleanup: bool) -> Result<(), String>;
    fn attach(&self, cleanup: bool) -> Result<(), String>;
    fn resize(&self, filesystem_bytes: u64) -> Result<(), String>;
    fn backing_bytes(&self) -> u64;
    fn mounts_canonically(&self) -> bool;
    fn dispose(&self);
}

/// 📊️ The backing size before and after one grow cycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outcome { pub before_bytes: u64, pub after_bytes: u64 }

/// 📈️ Grows an idle image in place: detaches it when attached (a busy image refuses and nothing changes), stretches the backing to `filesystem_bytes` without writing a byte, attaches it again (the volume takes the whole size at attach) and leaves it as it found it; the image is attached again after a failure or a cancellation. Progress is reported in four steps, cancellation is honored between them.
pub fn grow(port: &dyn GrowPort, control: &Control, filesystem_bytes: u64, label: &str) -> Result<Outcome, String> {
    let total = number(at(&PROTOCOL, &["progressSteps"])).max(1);
    let step = |done: u64| (control.progress)(&format!("storage-grow:{label}:{done}/{total}"));
    control.check()?;
    step(0);
    let before_bytes = port.backing_bytes();
    let prior = port.attached_device(false)?;
    if let Some(device) = &prior { port.detach(device, false)?; }
    let mut failures: Vec<String> = Vec::new();
    let stretched = (|| { step(1); control.check()?; port.resize(filesystem_bytes)?; step(2); Ok::<(), String>(()) })();
    if let Err(error) = stretched { failures.push(error); }
    let cleaned = (|| {
        let device = port.attached_device(true)?;
        if port.mounts_canonically() && prior.is_some() { if device.is_none() { port.attach(true)?; } } else if let Some(device) = device { port.detach(&device, true)?; }
        port.dispose();
        Ok::<(), String>(())
    })();
    if let Err(error) = cleaned { failures.push(error); }
    if !failures.is_empty() { return Err(failures.join("; ")); }
    step(3);
    control.check()?;
    step(total);
    Ok(Outcome { before_bytes, after_bytes: port.backing_bytes() })
}

/// 🔁️ Runs a command again (0.5 s, 1 s, 2 s, 4 s apart) while it answers status 35 (another image operation holds the backing for a moment) and fails with the last error otherwise.
pub fn retry_busy(mut run: impl FnMut() -> Result<(), String>, pause: impl Fn(u64)) -> Result<(), String> {
    for attempt in 0..=4u32 {
        match run() {
            Ok(()) => return Ok(()),
            Err(error) if attempt < 4 && error.contains(" exited with 35") => pause(500 * 2u64.pow(attempt)),
            Err(error) => return Err(error),
        }
    }
    Err("unreachable".to_owned())
}

/// 🕰️ Waits until the backing of an image has no attachment and no open handle (polled every `backingPollMilliseconds`, bounded by `backingDeadlineMilliseconds` on the injected clock), so a resize never meets a held backing (status 35). See https://ss64.com/mac/hdiutil.html
pub fn wait_backing_free(held: &dyn Fn() -> bool, now: &dyn Fn() -> u64, sleep: &dyn Fn(u64), cancelled: &dyn Fn() -> bool) -> Result<(), String> {
    let (poll, deadline) = (number(at(&DETACH, &["backingPollMilliseconds"])), number(at(&DETACH, &["backingDeadlineMilliseconds"])));
    let start = now();
    loop {
        if cancelled() { return Err("cancelled".to_owned()); }
        if !held() { return Ok(()); }
        let spent = now() - start;
        if spent >= deadline { return Err(format!("Image is still attached or held by another process after {} s; it was not resized / Abbild ist nach {} s noch angehängt oder gehalten; es wurde nicht vergrößert", spent / 1000, spent / 1000)); }
        if cancelled() { return Err("cancelled".to_owned()); }
        sleep(poll);
    }
}
