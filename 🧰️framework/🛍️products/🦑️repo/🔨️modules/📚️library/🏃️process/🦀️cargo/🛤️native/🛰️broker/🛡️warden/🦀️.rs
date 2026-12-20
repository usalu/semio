//! 🛡️ Distinguishes a cold compiler broker from a broker that lost its observed Warden feed.

use serde::{Deserialize, Deserializer, de::IgnoredAny};
use std::{fs::{File, Metadata, OpenOptions, symlink_metadata}, io::Read, path::Path};

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Level { Calm, Guard, Danger }

impl Level {
    fn name(self) -> &'static str { match self { Self::Calm => "calm", Self::Guard => "guard", Self::Danger => "danger" } }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Host {
    #[serde(deserialize_with = "present_rate")]
    swap_out_megabytes_per_second: Option<f64>,
    pressure: Option<serde_json::Value>,
}

fn present_rate<'de, D: Deserializer<'de>>(input: D) -> Result<Option<f64>, D::Error> {
    Option::<f64>::deserialize(input)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Publication {
    version: u64,
    at_ms: u64,
    level: Level,
    trigger: Option<String>,
    host: Host,
    suspended: Vec<IgnoredAny>,
}

#[derive(Clone, Copy)]
pub(super) struct Pressure {
    pub(super) at_ms: u64,
    pub(super) level: &'static str,
    pub(super) trigger: Option<&'static str>,
    pub(super) shedding: bool,
    pub(super) swap_out_bytes_per_second: Option<u64>,
    pub(super) host_pressure: Option<&'static str>,
}

fn project(bytes: &[u8], version: u64) -> Option<Pressure> {
    let publication: Publication = serde_json::from_slice(bytes).ok()?;
    if publication.version != version { return None; }
    let rate = match publication.host.swap_out_megabytes_per_second {
        None => None,
        Some(rate) if rate >= 0.0 => Some((rate * (1 << 20) as f64).ceil() as u64),
        Some(_) => return None,
    };
    let host_pressure = match publication.host.pressure.as_ref().and_then(serde_json::Value::as_str) {
        Some("normal") => Some("normal"),
        Some("warn" | "critical") => Some("pressure"),
        _ => None,
    };
    Some(Pressure { at_ms: publication.at_ms, level: publication.level.name(), trigger: publication.trigger.as_deref().filter(|&value| value == "grant").map(|_| "grant"),
        shedding: !publication.suspended.is_empty(), swap_out_bytes_per_second: rate, host_pressure })
}

fn same_file(left: &Metadata, right: &Metadata) -> bool {
    if !left.is_file() || !right.is_file() || left.len() != right.len() { return false; }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        (left.dev(), left.ino(), left.mtime(), left.mtime_nsec(), left.ctime(), left.ctime_nsec())
            == (right.dev(), right.ino(), right.mtime(), right.mtime_nsec(), right.ctime(), right.ctime_nsec())
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const REPARSE: u32 = 0x400;
        (left.file_attributes() | right.file_attributes()) & REPARSE == 0
            && left.creation_time() == right.creation_time() && left.last_write_time() == right.last_write_time()
    }
    #[cfg(not(any(unix, windows)))]
    { left.modified().ok() == right.modified().ok() && left.created().ok() == right.created().ok() }
}

fn open_regular(path: &Path) -> Option<File> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        use std::os::unix::fs::OpenOptionsExt;
        #[cfg(target_os = "macos")]
        const FLAGS: i32 = 0x0100 | 0x0004;
        #[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "arm")))]
        const FLAGS: i32 = 0x8000 | 0x0800;
        #[cfg(all(target_os = "linux", not(any(target_arch = "aarch64", target_arch = "arm"))))]
        const FLAGS: i32 = 0x20000 | 0x0800;
        options.custom_flags(FLAGS);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(0x0020_0000);
    }
    options.open(path).ok()
}

fn read_extent(mut input: impl Read, declared: u64, maximum: u64) -> Option<Vec<u8>> {
    if !(1..=maximum).contains(&declared) { return None; }
    let mut bytes = vec![0; usize::try_from(declared).ok()?];
    input.read_exact(&mut bytes).ok()?;
    (input.read(&mut [0]).ok()? == 0).then_some(bytes)
}

/// 📡️ Reads only a bounded physical publication and extracts the scheduler's pressure fields.
pub(super) fn read_pressure(path: &Path, maximum: u64, version: u64) -> Option<Pressure> {
    let before = symlink_metadata(path).ok()?;
    if !before.is_file() || !(1..=maximum).contains(&before.len()) { return None; }
    let file = open_regular(path)?;
    if !same_file(&before, &file.metadata().ok()?) { return None; }
    let bytes = read_extent(&file, before.len(), maximum)?;
    if !same_file(&before, &file.metadata().ok()?) || !same_file(&before, &symlink_metadata(path).ok()?) { return None; }
    project(&bytes, version)
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Signal { Bootstrap, Observed, Lost }

#[derive(Default)]
pub(super) struct Monitor { latest: Option<u64> }

impl Monitor {
    pub(super) fn observe(&mut self, now: u64, maximum_age: u64, publication: Option<u64>) -> Signal {
        let fresh = publication.filter(|&at| now.checked_sub(at).is_some_and(|age| age <= maximum_age) && self.latest.is_none_or(|latest| at >= latest));
        if let Some(at) = fresh {
            self.latest = Some(at);
            return Signal::Observed;
        }
        if self.latest.is_some() { Signal::Lost } else { Signal::Bootstrap }
    }
}

#[cfg(test)]
#[test]
fn cold_bootstrap_and_lost_telemetry_follow_the_publication_sequence() {
    let mut monitor = Monitor::default();
    for row in include_str!("../🧪️tests/🔣️warden.tsv").lines().skip(1) {
        let fields: Vec<_> = row.split('\t').collect();
        let [name, _broker_start, now, maximum_age, publication, expected] = fields.as_slice() else { panic!("{row}") };
        let observed = monitor.observe(now.parse().unwrap(), maximum_age.parse().unwrap(), publication.parse().ok());
        let name_of = |signal| match signal { Signal::Bootstrap => "bootstrap", Signal::Observed => "observed", Signal::Lost => "lost" };
        assert_eq!(name_of(observed), *expected, "{name}");
    }
}

#[cfg(test)]
#[test]
fn the_read_extent_and_pressure_projection_follow_the_shared_vectors() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🔣️warden-read.json")).unwrap();
    let maximum = fixture["maximumStateBytes"].as_u64().unwrap();
    for row in fixture["files"].as_array().unwrap().iter().filter(|row| row["kind"] == "file") {
        let declared = row["declaredBytes"].as_u64().unwrap();
        let actual = row["actualBytes"].as_u64().unwrap();
        let mut reader = std::io::Cursor::new(vec![b' '; actual as usize]);
        let observed = read_extent(&mut reader, declared, maximum);
        assert_eq!(reader.position(), row["readBytes"].as_u64().unwrap(), "{}", row["name"]);
        assert_eq!(observed.is_some(), declared == actual && (1..=maximum).contains(&declared), "{}", row["name"]);
    }
    for row in fixture["content"].as_array().unwrap() {
        let bytes = serde_json::to_vec(&row["sample"]).unwrap();
        let pressure = project(&bytes, 1);
        assert_eq!(pressure.is_some(), row["accepted"].as_bool().unwrap(), "{}", row["name"]);
        if let Some(pressure) = pressure {
            assert_eq!(pressure.swap_out_bytes_per_second, row["swapBytes"].as_u64(), "{}", row["name"]);
        }
    }
}
