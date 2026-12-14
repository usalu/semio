//! 🔗️ The one attach primitive of a disk image in Rust, the mirror of `attachNativeImageV1`: a bounded probe of StorageKit, `diskutil image attach`, and `hdiutil attach` while StorageKit is wedged (ASIF images are refused then, they cannot attach through `hdiutil`).
//! @see ./🟦️.ts
//! @see ../🩺️storagekit/🧬️schema/🔣️.json

use semio_framework_io_ordered_json::Json;
use std::{fs, io, path::Path, sync::{LazyLock, Mutex}, time::{Duration, Instant}};

static IMAGE: LazyLock<Json> = LazyLock::new(|| at(&Json::parse(include_str!("../../🧬️schema/🔣️.json")).expect("authored image schema"), &["definitions", "ImageProtocol", "const"]).clone());
static KIT: LazyLock<Json> = LazyLock::new(|| at(&Json::parse(include_str!("../🩺️storagekit/🧬️schema/🔣️.json")).expect("authored storagekit schema"), &["definitions", "Protocol", "const"]).clone());
static SILENCE: LazyLock<Json> = LazyLock::new(|| at(&Json::parse(include_str!("../🤫️silence/🧬️schema/🔣️.json")).expect("authored silence schema"), &["definitions", "Protocol", "const"]).clone());
static VERDICT: Mutex<Option<(Instant, bool)>> = Mutex::new(None);

/// 🏁️ How one bounded run ended.
pub enum Attempt { Done(String), Failed(String), TimedOut }

/// 🏃️ A bounded runner: a program, its arguments and the deadline after which the child is killed and the attempt is `TimedOut`.
pub type Runner<'a> = &'a dyn Fn(&str, &[String], Duration) -> Attempt;

/// 🧭️ The text of an error of a runner that gave up at its deadline, for runners that only answer text.
pub const TIMED_OUT_TEXT: &str = "did not finish";

/// 🔁️ Lifts a text runner (`Err` with `TIMED_OUT_TEXT` at the deadline) to an `Attempt`.
pub fn attempt_of(result: Result<String, String>) -> Attempt { match result { Ok(text) => Attempt::Done(text), Err(error) if error.contains(TIMED_OUT_TEXT) => Attempt::TimedOut, Err(error) => Attempt::Failed(error) } }

fn at<'a>(value: &'a Json, path: &[&str]) -> &'a Json { static NULL: Json = Json::Null; path.iter().fold(value, |value, key| value.get(key).unwrap_or(&NULL)) }
fn text<'a>(json: &'a Json, key: &str) -> &'a str { at(json, &[key]).as_str().unwrap_or("") }
fn texts(json: &Json, key: &str) -> Vec<String> { at(json, &[key]).as_array().iter().filter_map(Json::as_str).map(str::to_owned).collect() }

/// 📌️ Resolves the program id an authored schema names (`disk-image-utility`) to its absolute path, the twin of `nativeImageProgramV1`; an unknown id is a defect of the schema. See <https://ss64.com/mac/hdiutil.html>
pub fn program(id: &str) -> String { match id { "disk-image-utility" => "/usr/bin/hdiutil".to_owned(), _ => panic!("unknown disk image program id {id}") } }
fn millis(json: &Json, key: &str) -> Duration { Duration::from_millis(at(json, &[key]).as_f64().unwrap_or(0.0) as u64) }

/// 🩺️ Whether StorageKit answers: the remembered verdict while it is fresh, else one probe bounded by `probeMilliseconds`; `true` is wedged.
pub fn wedged(run: Runner) -> bool {
    let mut known = VERDICT.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some((at, wedged)) = *known { if at.elapsed() < millis(&KIT, if wedged { "wedgedTtlMilliseconds" } else { "healthyTtlMilliseconds" }) { return wedged; } }
    let wedged = matches!(run(text(&KIT, "program"), &texts(&KIT, "probeArguments"), millis(&KIT, "probeMilliseconds")), Attempt::TimedOut);
    *known = Some((Instant::now(), wedged));
    wedged
}

/// 🧹️ Forgets the remembered verdict (tests).
pub fn forget() { *VERDICT.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = None; }

/// 🚫️ The typed refusal of an ASIF image while StorageKit is wedged, with its remedy.
pub fn refusal(image: &str) -> String { format!("nativeBuild.storagekit-wedged: {image} cannot attach while the StorageKit daemon does not answer; run `{}` or reboot", text(&KIT, "remedy")) }

/// 🔗️ The attach command: `diskutil image attach` or, as `fallback`, `hdiutil attach` with the same mount point, hiding and owners.
pub fn command(mount: &str, image: &str, fallback: bool) -> (String, Vec<String>) {
    if fallback { let mut args = texts(&IMAGE, "attachFallbackArguments"); args.extend([text(&IMAGE, "attachFallbackMountPointFlag").to_owned(), mount.to_owned(), image.to_owned()]); (program(text(&IMAGE, "attachFallbackProgram")), args) }
    else { let mut args = texts(&IMAGE, "attachArguments"); args.extend([text(&IMAGE, "attachMountPointFlag").to_owned(), mount.to_owned(), image.to_owned()]); (text(&IMAGE, "attachProgram").to_owned(), args) }
}

fn is_asif(image: &str) -> bool { texts(&KIT, "asifExtensions").iter().any(|extension| image.ends_with(extension.as_str())) }

/// 🔗️ Attaches `image` at `mount` (every success ensures the declared volume markers, see `ensure_markers`) and answers the first line of the failure otherwise: probe first, wedged means `hdiutil` (ASIF refused), a failed or timed-out `diskutil` attach falls back to `hdiutil` once for UDRW images.
pub fn attach(run: Runner, mount: &str, image: &str, deadline: Duration) -> Result<(), String> {
    let attached = attach_unmarked(run, mount, image, deadline);
    if attached.is_ok() { ensure_markers(Path::new(mount)); }
    attached
}

fn attach_unmarked(run: Runner, mount: &str, image: &str, deadline: Duration) -> Result<(), String> {
    let mut fallback = false;
    if wedged(run) { if is_asif(image) { return Err(refusal(image)); } fallback = true; }
    let once = |fallback: bool| { let (program, args) = command(mount, image, fallback); run(&program, &args, deadline) };
    match once(fallback) {
        Attempt::Done(_) => Ok(()),
        Attempt::TimedOut | Attempt::Failed(_) if fallback || is_asif(image) => Err(format!("{image} did not attach")),
        Attempt::TimedOut => once(true).into_result(),
        Attempt::Failed(error) => match once(true) { Attempt::Done(_) => Ok(()), _ => Err(error) },
    }
}

impl Attempt { fn into_result(self) -> Result<(), String> { match self { Attempt::Done(_) => Ok(()), Attempt::Failed(error) => Err(error), Attempt::TimedOut => Err(TIMED_OUT_TEXT.to_owned()) } } }

/// 🏷️ What one ensure of the declared marker files did at a volume root: created, already there, or failed with the system code (never an error, so an attach is never failed by a marker).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Markers { pub created: Vec<String>, pub present: Vec<String>, pub failed: Vec<(String, String)> }

fn code(error: &io::Error) -> String { match error.kind() { io::ErrorKind::NotFound => "ENOENT", io::ErrorKind::PermissionDenied => "EACCES", io::ErrorKind::AlreadyExists => "EEXIST", _ => "EIO" }.to_owned() }

fn entry(path: &Path) -> Result<&'static str, io::Error> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_symlink() => Ok("other"),
        Ok(meta) if meta.is_dir() => Ok("directory"),
        Ok(meta) if meta.is_file() && links(&meta) == 1 => Ok("file"),
        Ok(_) => Ok("other"),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok("absent"),
        Err(error) => Err(error),
    }
}

#[cfg(unix)]
fn links(meta: &fs::Metadata) -> u64 { std::os::unix::fs::MetadataExt::nlink(meta) }
#[cfg(not(unix))]
fn links(_: &fs::Metadata) -> u64 { 1 }

fn mode(key: &str) -> u32 { at(&SILENCE, &[key]).as_f64().unwrap_or(0.0) as u32 }

fn create_directory(path: &Path) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)] std::os::unix::fs::DirBuilderExt::mode(&mut builder, mode("serviceDirectoryMode"));
    builder.create(path)?;
    #[cfg(unix)] fs::set_permissions(path, std::os::unix::fs::PermissionsExt::from_mode(mode("serviceDirectoryMode")))?;
    Ok(())
}

fn create_file(path: &Path) -> io::Result<()> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)] std::os::unix::fs::OpenOptionsExt::mode(&mut options, mode("markerMode"));
    options.open(path).map(drop)
}

/// 🔕️ Ensures every marker file the silence schema declares (`markers`: `.fseventsd/no_log` keeps the event daemon from journaling the volume, `.metadata_never_index` keeps Spotlight from indexing it) below a volume root, creating the service directory when absent; idempotent, never follows a link, never creates the root, twin of `ensureNativeImageVolumeMarkersV1`.
/// @see ../🤫️silence/🟦️.ts
pub fn ensure_markers(root: &Path) -> Markers {
    let mut result = Markers::default();
    match entry(root) { Ok("directory") => {} Ok("absent") => { result.failed.push((root.display().to_string(), "ENOENT".to_owned())); return result; } Ok(_) => { result.failed.push((root.display().to_string(), "ENOTDIR".to_owned())); return result; } Err(error) => { result.failed.push((root.display().to_string(), code(&error))); return result; } }
    for marker in texts(&SILENCE, "markers") {
        let mut parts: Vec<&str> = marker.split('/').collect();
        let file = parts.pop().unwrap_or_default();
        let directory = parts.iter().fold(root.to_path_buf(), |path, part| path.join(part));
        let step = || -> io::Result<&'static str> {
            if !parts.is_empty() {
                if entry(&directory)? == "absent" { create_directory(&directory)?; }
                if entry(&directory)? != "directory" { return Ok("blocked"); }
            }
            let path = directory.join(file);
            match entry(&path)? { "file" => Ok("present"), "absent" => { create_file(&path)?; Ok("created") } _ => Ok("blocked") }
        };
        match step() {
            Ok("created") => result.created.push(marker),
            Ok("present") => result.present.push(marker),
            Ok(_) => result.failed.push((marker, "EEXIST".to_owned())),
            Err(error) => result.failed.push((marker, code(&error))),
        }
    }
    result
}
