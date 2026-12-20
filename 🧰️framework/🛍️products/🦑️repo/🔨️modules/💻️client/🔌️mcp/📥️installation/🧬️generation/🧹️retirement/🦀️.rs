//! 🧹 Retires installed generations nothing needs: one that a record of the installation names (`current.json`, `dispatch.json`, `dispatch-pending.json`, `dispatch-native.json`), one a live process runs from and a young one are kept, the rest is removed.
//! @see 🧬️schema/🔣️.json
//! @see ../../🧫️fixtures/🧹️retirement.json

use super::*;
use std::time::SystemTime;

static RULES: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("retirement schema"));

/// 🛡️ Why a generation was not removed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Reason { Referenced(String), InUse, Recent, Busy }

impl Reason {
    /// 🏷️ The neutral name of the reason, as the fixtures spell it.
    pub fn name(&self) -> String {
        match self { Self::Referenced(key) => format!("referenced:{key}"), Self::InUse => "in-use".into(), Self::Recent => "recent".into(), Self::Busy => "busy".into() }
    }
}

/// 🧾 What one retirement removed and what it kept with its reason.
#[derive(Debug, Default, Eq, PartialEq)]
pub struct Retirement { pub removed: Vec<String>, pub kept: Vec<(String, Reason)> }

pub(super) fn references(store: &Store) -> io::Result<Vec<(String, String)>> {
    let mut found = Vec::new();
    for key in RULES["references"].as_array().unwrap().iter().filter_map(Value::as_str) {
        match read_record(&store.root.join(name(key))) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
            Ok(record) => {
                let id = record["generation"].as_str().filter(|value| digest(value)).ok_or_else(|| refused("Managed installation record required"))?;
                found.push((key.to_owned(), id.to_owned()));
            }
        }
    }
    Ok(found)
}

fn age(directory: &Path, now: SystemTime) -> Duration {
    let modified = fs::metadata(directory.join(name("receipt"))).or_else(|_| fs::metadata(directory)).and_then(|metadata| metadata.modified());
    modified.ok().and_then(|then| now.duration_since(then).ok()).unwrap_or_default()
}

fn running_from(directory: &Path, running: &[PathBuf]) -> bool {
    let directory = directory.canonicalize().unwrap_or_else(|_| directory.to_path_buf());
    running.iter().any(|path| path.starts_with(&directory) || path.canonicalize().is_ok_and(|resolved| resolved.starts_with(&directory)))
}

/// 🔐️ Retains a shared generation lock for the lifetime of an installed process.
pub struct Hold {
    _lock: File,
}

fn hold_directory(generation: &Path) -> PathBuf {
    generation.join(RULES["holdDirectory"].as_str().expect("retirement hold directory"))
}

pub(super) fn held(generation: &Path) -> bool {
    let locks = hold_directory(generation);
    match directory(&locks) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => return false,
        Err(_) => return true,
    }
    let Ok(mut entries) = fs::read_dir(locks) else { return true };
    entries.any(|entry| {
        let Ok(file) = entry.and_then(|entry| open_path(&entry.path(), true)) else { return true };
        file.try_lock().is_err()
    })
}

impl Store {
    /// 📌️ Protects an existing generation from retirement while the returned hold lives.
    pub fn hold(&self, id: &str) -> io::Result<Hold> {
        if !digest(id) { return Err(refused("Invalid installation generation identifier")); }
        let generations = self.root.join(name("directory"));
        let generation = generations.join(id);
        let locks = hold_directory(&generation);
        let marker = locks.join(RULES["holdFile"].as_str().expect("retirement hold filename"));
        if !path_bound(&marker) { return Err(refused("Installation generation hold exceeds path bound")); }
        let _publication = self.lock_publication(File::try_lock_shared, &mut |_| Ok(()))?;
        directory(&generations)?;
        directory(&generation)?;
        match directory(&locks) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                match fs::create_dir(&locks) {
                    Ok(()) => {}
                    Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                    Err(error) => return Err(error),
                }
                directory(&locks)?;
            }
            Err(error) => return Err(error),
        }
        let lock = match open_path(&marker, true) {
            Ok(lock) => lock,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                match create_file(&marker, false) {
                    Ok(_) => {}
                    Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                    Err(error) => return Err(error),
                }
                open_path(&marker, true)?
            }
            Err(error) => return Err(error),
        };
        lock.lock_shared()?;
        Ok(Hold { _lock: lock })
    }

    /// 🧽️ Removes the staging leftovers of installers that died before publishing; staging happens only under the installer lock, so whoever holds it finds no live staging.
    pub(super) fn sweep_staging(&self) {
        let prefix = format!("{}-", name("stage"));
        for parent in [self.root.clone(), self.root.join(name("directory"))] {
            let Ok(entries) = fs::read_dir(&parent) else { continue };
            for entry in entries.flatten().filter(|entry| entry.file_name().to_string_lossy().starts_with(&prefix)) {
                let _ = if entry.file_type().is_ok_and(|kind| kind.is_dir()) { fs::remove_dir_all(entry.path()) } else { fs::remove_file(entry.path()) };
            }
        }
    }

    fn retire_held(&self, now: SystemTime, running: &[PathBuf]) -> io::Result<Retirement> {
        let named = references(self)?;
        let grace = Duration::from_secs(RULES["graceSeconds"].as_u64().unwrap());
        let generations = self.root.join(name("directory"));
        let mut outcome = Retirement::default();
        let entries = match fs::read_dir(&generations) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(outcome),
            other => other?,
        };
        let mut ids: Vec<String> = entries.flatten().filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir())).filter_map(|entry| entry.file_name().into_string().ok()).filter(|id| digest(id)).collect();
        ids.sort();
        for id in ids {
            let path = generations.join(&id);
            let reason = if let Some((key, _)) = named.iter().find(|(_, named)| *named == id) { Some(Reason::Referenced(key.clone())) }
                else if running_from(&path, running) || held(&path) { Some(Reason::InUse) }
                else if age(&path, now) < grace { Some(Reason::Recent) }
                else if fs::remove_dir_all(&path).is_err() { Some(Reason::Busy) }
                else { None };
            match reason { Some(reason) => outcome.kept.push((id, reason)), None => outcome.removed.push(id) }
        }
        sync_dir(&generations)?;
        Ok(outcome)
    }

    /// 🧹 Retires the generations no record names, no process in `running` runs from and the grace period has released, under the installer lock; a record that cannot be read retires nothing.
    pub fn retire(&self, now: SystemTime, running: &[PathBuf], mut check: impl FnMut(Progress) -> io::Result<()>) -> io::Result<Retirement> {
        let _lock = self.lock(&mut check)?;
        self.retire_held(now, running)
    }
}

/// 🔭 The executables of the live processes of this machine; an error means the list is unknown, so nothing may be retired.
#[cfg(target_os = "linux")]
pub fn running_executables() -> io::Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    for entry in fs::read_dir("/proc")?.flatten() {
        if !entry.file_name().to_string_lossy().bytes().all(|byte| byte.is_ascii_digit()) { continue; }
        if let Ok(target) = fs::read_link(entry.path().join("exe")) { found.push(PathBuf::from(target.to_string_lossy().trim_end_matches(" (deleted)"))); }
    }
    Ok(found)
}

/// 🔭 The executables of the live processes of this machine; an error means the list is unknown, so nothing may be retired.
#[cfg(target_os = "macos")]
#[link(name = "proc")]
unsafe extern "C" {
    fn proc_listpids(kind: u32, info: u32, buffer: *mut std::ffi::c_void, size: i32) -> i32;
    fn proc_pidpath(pid: i32, buffer: *mut std::ffi::c_void, size: u32) -> i32;
}

#[cfg(target_os = "macos")]
fn process_executable(pid: i32) -> io::Result<PathBuf> {
    use std::os::unix::ffi::OsStrExt;
    let mut path = [0u8; 4096];
    if unsafe { proc_pidpath(pid, path.as_mut_ptr().cast(), path.len() as u32) } <= 0 {
        return Err(io::Error::last_os_error());
    }
    let text = std::ffi::CStr::from_bytes_until_nul(&path).map_err(|_| io::Error::other("Invalid process path"))?;
    Ok(PathBuf::from(std::ffi::OsStr::from_bytes(text.to_bytes())))
}

#[cfg(target_os = "macos")]
pub fn running_executables() -> io::Result<Vec<PathBuf>> {
    let needed = unsafe { proc_listpids(1, 0, std::ptr::null_mut(), 0) };
    if needed <= 0 { return Err(io::Error::last_os_error()); }
    let mut pids = vec![0i32; needed as usize / std::mem::size_of::<i32>() + 1024];
    let capacity = pids.len() * std::mem::size_of::<i32>();
    let count = unsafe { proc_listpids(1, 0, pids.as_mut_ptr().cast(), capacity as i32) };
    if count <= 0 || count as usize >= capacity { return Err(io::Error::other("Incomplete process list")); }
    let mut found = Vec::new();
    for pid in pids.into_iter().take(count as usize / std::mem::size_of::<i32>()).filter(|pid| *pid > 0) {
        match process_executable(pid) {
            Ok(path) => found.push(path),
            Err(error) if error.raw_os_error() == Some(3) => {},
            Err(error) => return Err(error),
        }
    }
    Ok(found)
}

#[cfg(all(unix, not(any(target_os = "linux", target_os = "macos"))))]
pub fn running_executables() -> io::Result<Vec<PathBuf>> { listed("ps", &["-axo", "comm="]) }

/// 🔭 The executables of the live processes of this machine; an error means the list is unknown, so nothing may be retired.
#[cfg(windows)]
pub fn running_executables() -> io::Result<Vec<PathBuf>> { listed("powershell", &["-NoProfile", "-NonInteractive", "-Command", "Get-Process | ForEach-Object { $_.Path }"]) }

#[cfg(not(target_os = "linux"))]
fn listed(program: &str, arguments: &[&str]) -> io::Result<Vec<PathBuf>> {
    let output = std::process::Command::new(program).args(arguments).stdin(std::process::Stdio::null()).output()?;
    if !output.status.success() { return Err(refused("Process list required")); }
    Ok(String::from_utf8_lossy(&output.stdout).lines().map(str::trim).filter(|line| !line.is_empty()).map(PathBuf::from).collect())
}

/// 🩹 The install step: retires what nothing needs after a successful install; it never fails the install, and an unknown process list retires nothing.
pub(super) fn after_install(store: &Store) {
    store.remove_obsolete();
    store.sweep_staging();
    if let Ok(running) = running_executables() { let _ = store.retire_held(SystemTime::now(), &running); }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

/// 🔒️ Claims the generation this process executes from, when it runs from an installed generation.
pub fn hold_running_generation(executable: &Path) -> io::Result<Option<Hold>> {
    let executable = executable.canonicalize()?;
    let Some(generation) = executable.parent() else { return Ok(None) };
    let Some(id) = generation.file_name().and_then(std::ffi::OsStr::to_str).filter(|id| digest(id)) else { return Ok(None) };
    let Some(directory) = generation.parent().filter(|directory| directory.file_name().and_then(std::ffi::OsStr::to_str) == Some(name("directory"))) else { return Ok(None) };
    let root = directory.parent().ok_or_else(|| refused("Managed installation parent required"))?;
    Store::open(root, Platform::host())?.hold(id).map(Some)
}
