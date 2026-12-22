//! 📈 Resolves authored compiler peaks and persisted package memory hints.
use super::schema::POLICY;
use serde_json::Value;

/// 📏 The authored peak class of a compiled unit in megabytes (`unitPeakClasses`): the measured size of a known library or binary, which a cold forecast must not exceed with a generic final-link budget; `None` for an unlisted unit and for a crate type of no class.
/// @see ../../🧪️tests/🦀️cargo-grant/🧫️fixtures/🔣️.json (`recordedPeaks`)
pub fn recorded_peak_megabytes(package:&str,crate_name:&str,crate_types:&[String])->Option<u64> {
    let kind=if crate_types.iter().any(|kind|kind=="bin"){"binary"}else if crate_types.iter().any(|kind|kind=="lib"||kind=="rlib"){"library"}else{return None};
    let name=crate_name.replace('-',"_");
    POLICY["unitPeakClasses"].as_array().expect("Cargo unit peaks").iter()
        .find(|unit|unit["packageName"]==package&&unit["name"]==name.as_str()&&unit["kind"]==kind)
        .map(|unit|unit["megabytes"].as_u64().expect("Cargo unit peak size"))
}

fn peak_hint_path(directory:&std::path::Path,package:&str)->Option<std::path::PathBuf> {
    let rule=&POLICY["peakHints"];
    let valid=!package.is_empty()&&package.len()<=120&&package.bytes().all(|byte|byte.is_ascii_alphanumeric()||byte==b'_'||byte==b'-');
    valid.then(||directory.join(rule["directory"].as_str().expect("Cargo peak hint directory")).join(format!("{package}.json")))
}

fn valid_hint_megabytes(megabytes: u64) -> bool {
    let maximum = POLICY["peakHints"]["maximumMegabytes"].as_u64().expect("Cargo peak hint maximum");
    (1..=maximum).contains(&megabytes)
}

/// 🔎 The largest peak a broker left for a package, `None` when none was remembered.
/// @see ../🧬️schema/🔣️.json (`Policy.peakHints`)
pub fn read_peak_hint(directory:&std::path::Path,package:&str)->Option<u64> {
    let value:Value=serde_json::from_slice(&std::fs::read(peak_hint_path(directory,package)?).ok()?).ok()?;
    (value["version"]==POLICY["peakHints"]["version"]).then_some(())?;
    value["megabytes"].as_u64().filter(|megabytes| valid_hint_megabytes(*megabytes))
}

/// 🏔 The largest peak any broker left in `directory`, `None` when none was remembered.
/// @see ../🧬️schema/🔣️.json (`Policy.peakHints`)
pub fn largest_peak_hint(directory:&std::path::Path)->Option<u64> {
    let entries=std::fs::read_dir(directory.join(POLICY["peakHints"]["directory"].as_str().expect("Cargo peak hint directory"))).ok()?;
    entries.filter_map(Result::ok)
        .filter_map(|entry|entry.file_name().to_str()?.strip_suffix(".json").map(str::to_owned))
        .filter_map(|package|read_peak_hint(directory,&package))
        .max()
}

/// 📝 Remembers the predicted peak of a unit a broker grew its grant for or refused, per package (the largest wins); best effort, never fails a build.
pub fn write_peak_hint(directory:&std::path::Path,package:&str,megabytes:u64) {
    let Some(path)=peak_hint_path(directory,package) else{return};
    if !valid_hint_megabytes(megabytes)||read_peak_hint(directory,package).is_some_and(|known|known>=megabytes){return;}
    let record=serde_json::json!({"version":POLICY["peakHints"]["version"],"megabytes":megabytes});
    let temporary=path.with_extension(format!("{}.tmp",std::process::id()));
    let _=path.parent().map(std::fs::create_dir_all).transpose()
        .and_then(|_|std::fs::write(&temporary,record.to_string()))
        .and_then(|()|std::fs::rename(&temporary,&path));
}

#[cfg(test)]
#[test]
fn persisted_peak_hints_follow_the_portable_integer_range() {
    use std::{fs, path::PathBuf, time::{SystemTime, UNIX_EPOCH}};

    struct Scratch(PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }

    let root = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let time = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let scratch = Scratch(root.join(format!("peak-hint-{}-{time}", std::process::id())));
    fs::create_dir(&scratch.0).unwrap();
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/🦀️cargo-grant/🧫️fixtures/peak-hint-record.json")).unwrap();
    for (number, row) in fixture.as_array().unwrap().iter().enumerate() {
        let directory = scratch.0.join(number.to_string());
        let target = peak_hint_path(&directory, "unit").unwrap();
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(&target, serde_json::to_vec(&row["stored"]).unwrap()).unwrap();
        assert_eq!(read_peak_hint(&directory, "unit"), row["read"].as_u64(), "{}", row["name"]);
        assert_eq!(largest_peak_hint(&directory), row["read"].as_u64(), "{}", row["name"]);
        write_peak_hint(&directory, "unit", row["candidate"].as_u64().unwrap());
        assert_eq!(read_peak_hint(&directory, "unit"), row["afterWrite"].as_u64(), "{}", row["name"]);
        assert_eq!(largest_peak_hint(&directory), row["afterWrite"].as_u64(), "{}", row["name"]);
    }
}
