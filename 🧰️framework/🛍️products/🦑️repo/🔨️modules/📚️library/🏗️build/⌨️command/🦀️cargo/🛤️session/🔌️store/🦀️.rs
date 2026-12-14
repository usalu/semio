//! 🔌️ The one gate to the Rust image store `.cache/b/r/m`: every writer of the store obtains its root here, so nothing is ever written into the bare mount point of a detached or missing image.
//! @see ../../../../../../⚡️caching/💾️storage/🧾️ledger/🔣️policy.json
//! @see ../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts `requireMachineImageMountedBelowV1`

use semio_framework_repo_cargo_base::message;
use std::path::{Path, PathBuf};

/// 🧭️ The host effects of the gate: whether a mount point is a volume of its own and one attach of an image.
pub(in super::super) trait Host {
    fn mounted(&self, mount: &Path, partition: &Path) -> bool;
    fn attach(&self, image: &Path, mount: &Path) -> Result<(), String>;
}

/// 🍎️ The real host: a mount point is mounted when its device differs from its partition directory's device.
pub(in super::super) struct System;

impl Host for System {
    fn mounted(&self, mount: &Path, partition: &Path) -> bool { device(mount).zip(device(partition)).is_some_and(|(inner, outer)| inner != outer) }
    fn attach(&self, image: &Path, mount: &Path) -> Result<(), String> {
        use semio_framework_native_image_attach::{attach, attempt_of, Attempt};
        use std::time::Duration;
        let bounded = |program: &str, args: &[String], timeout: Duration| {
            let args: Vec<&str> = args.iter().map(String::as_str).collect();
            let mut command = std::process::Command::new(program);
            command.args(args);
            match crate::repo_cli::owned_child::capture_output_scoped(command, timeout, 64 << 20, None, || {}) {
                Ok(result) if result.timed_out => Attempt::TimedOut,
                Ok(result) if result.exit == Some(0) => Attempt::Done(String::from_utf8_lossy(&result.stdout).into_owned()),
                Ok(result) => Attempt::Failed(String::from_utf8_lossy(&result.stderr).lines().next().unwrap_or("").to_owned()),
                Err(error) => attempt_of(Err(error.to_string())),
            }
        };
        attach(&bounded, &mount.to_string_lossy(), &image.to_string_lossy(), Duration::from_secs(120))
    }
}

#[cfg(unix)]
fn device(path: &Path) -> Option<u64> { std::fs::metadata(path).ok().map(|meta| std::os::unix::fs::MetadataExt::dev(&meta)) }
#[cfg(not(unix))]
fn device(_: &Path) -> Option<u64> { None }

fn entries(directory: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(directory).map(|rows| rows.flatten().map(|row| row.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default();
    names.sort();
    names
}

/// 🔒️ Answers the mounted store root `<partition>/m` of the Rust image, attaching the image first when it is detached. It refuses before anything is written when the image is absent, or when its mount point is not empty (content a writer put there on the host disk). Platforms without fixed images (`fixed.dir`) pass the plain directory through.
pub(in super::super) fn require_at(partition: &Path, host: &dyn Host, images: bool) -> Result<PathBuf, String> {
    let (image, mount) = (partition.join("fixed.dmg"), partition.join("m"));
    if !images || partition.join("fixed.dir").exists() || host.mounted(&mount, partition) { return Ok(mount); }
    let values = |extra: &[(&'static str, String)]| -> Vec<(&'static str, String)> { let mut all = vec![("partition", partition.display().to_string()), ("image", image.display().to_string()), ("mount", mount.display().to_string())]; all.extend(extra.iter().map(|(key, value)| (*key, value.clone()))); all };
    if !image.is_file() { return Err(message("storeImageAbsent", &values(&[("entries", entries(&mount).join(", "))]))); }
    let stray = entries(&mount);
    if !stray.is_empty() { return Err(message("storeMountNotEmpty", &values(&[("entries", stray.join(", "))]))); }
    if !mount.is_dir() { std::fs::create_dir(&mount).map_err(|error| message("storeAttachFailed", &values(&[("reason", error.to_string())])))?; }
    eprintln!("{}", message("storeAttaching", &values(&[])));
    host.attach(&image, &mount).map_err(|reason| message("storeAttachFailed", &values(&[("reason", reason)])))?;
    if host.mounted(&mount, partition) { Ok(mount) } else { Err(message("storeAttachFailed", &values(&[("reason", "the volume is not mounted after the attach".to_owned())]))) }
}

/// 🔒️ The gate of a checkout: `<root>/.cache/b/r/m`, attached or refused (see {@link require_at}).
pub(in super::super) fn require(root: &Path) -> Result<PathBuf, String> { require_at(&root.join(super::STORE).parent().map(Path::to_path_buf).unwrap_or_default(), &System, cfg!(target_os = "macos")) }

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    struct Fake { mounted: Cell<bool>, attaches: RefCell<usize>, works: bool }

    impl Host for Fake {
        fn mounted(&self, _: &Path, _: &Path) -> bool { self.mounted.get() }
        fn attach(&self, _: &Path, _: &Path) -> Result<(), String> { *self.attaches.borrow_mut() += 1; self.mounted.set(self.works); Ok(()) }
    }

    fn fake(mounted: bool, works: bool) -> Fake { Fake { mounted: Cell::new(mounted), attaches: RefCell::new(0), works } }

    fn partition(name: &str) -> PathBuf {
        let directory = std::env::temp_dir().join(format!("semio-store-gate-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(&directory).unwrap();
        directory
    }

    #[test]
    fn a_mounted_store_and_a_plain_directory_pass_without_an_attach() {
        let directory = partition("pass");
        let host = fake(true, true);
        assert_eq!(require_at(&directory, &host, true).unwrap(), directory.join("m"));
        std::fs::write(directory.join("fixed.dir"), "").unwrap();
        let host = fake(false, true);
        assert!(require_at(&directory, &host, true).is_ok() && require_at(&directory, &host, false).is_ok());
        assert_eq!(*host.attaches.borrow(), 0);
    }

    #[test]
    fn an_absent_image_is_refused_before_anything_is_written_even_when_a_bare_mount_point_exists() {
        let directory = partition("absent");
        let host = fake(false, true);
        assert!(require_at(&directory, &host, true).unwrap_err().contains("fixed.dmg"));
        std::fs::create_dir_all(directory.join("m").join("u")).unwrap();
        let error = require_at(&directory, &host, true).unwrap_err();
        assert!(error.contains("u") && error.contains(" / ") && *host.attaches.borrow() == 0);
        assert_eq!(entries(&directory.join("m")), ["u"]);
    }

    #[test]
    fn a_detached_image_is_attached_once_at_an_empty_mount_point_and_a_stray_mount_point_is_refused() {
        let directory = partition("detached");
        std::fs::write(directory.join("fixed.dmg"), "").unwrap();
        let host = fake(false, true);
        assert_eq!(require_at(&directory, &host, true).unwrap(), directory.join("m"));
        assert_eq!(*host.attaches.borrow(), 1);
        let failing = fake(false, false);
        assert!(require_at(&directory, &failing, true).unwrap_err().contains("not mounted"));
        std::fs::create_dir_all(directory.join("m").join("cargo")).unwrap();
        let stray = fake(false, true);
        assert!(require_at(&directory, &stray, true).unwrap_err().contains("cargo") && *stray.attaches.borrow() == 0);
    }
}
