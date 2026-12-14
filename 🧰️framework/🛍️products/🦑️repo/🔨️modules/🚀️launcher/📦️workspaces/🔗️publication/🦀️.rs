//! 🔗️ Prepares local resolver links from the exact authored workspace roster.
use super::{ENDPOINT, MAX_MANIFEST, MAX_WORKSPACES, allowed_path, bounded_file, relative_name, same_file};
use serde_json::Value;
use std::collections::BTreeSet;
use std::fs::{self, Metadata};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

#[cfg(windows)]
#[path = "🪟️windows/🦀️.rs"]
mod windows;

const REOBSERVATIONS: usize = 8;

struct Plan {
    source: PathBuf,
    destination: PathBuf,
    owner: Metadata,
}

fn refuse(message: impl Into<String>) -> io::Error {
    io::Error::other(message.into())
}

fn check(cancelled: &mut impl FnMut() -> bool) -> io::Result<()> {
    if cancelled() { Err(ErrorKind::Interrupted.into()) } else { Ok(()) }
}

fn reserved(text: &str) -> bool {
    text.split('/').any(|component| component.match_indices('@').map(|(index, _)| &component[index + 1..])
        .chain([component]).any(|tail| {
            let device = tail.split('.').next().unwrap_or_default().to_ascii_uppercase();
            matches!(device.as_str(), "CON" | "PRN" | "AUX" | "NUL")
                || ["COM", "LPT"].iter().any(|prefix| device.strip_prefix(prefix)
                    .is_some_and(|number| matches!(number.as_bytes(), [b'1'..=b'9'])))
        }))
}

fn package_atom(text: &str) -> bool {
    let Some(first) = text.as_bytes().first() else { return false; };
    let last = text.as_bytes().last() == Some(&b'.');
    first.is_ascii_alphanumeric() && !last
        && text.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
}

fn package_name(name: &str) -> bool {
    !reserved(name) && match name.strip_prefix('@') {
        Some(scoped) => scoped.split_once('/').is_some_and(|(scope, name)| package_atom(scope) && package_atom(name)),
        None => package_atom(name),
    }
}

fn workspace_path(workspace: &str) -> bool {
    relative_name(workspace) && !reserved(workspace) && !workspace.contains(['*', '?', '<', '>', '"', '|'])
        && !workspace.chars().any(|character| character < ' ')
        && workspace.split('/').all(|segment| !segment.ends_with([' ', '.']))
}

fn paths(root: &Path, workspace: &str, name: &str) -> io::Result<(PathBuf, PathBuf)> {
    if !package_name(name) { return Err(refuse(format!("portable workspace package name required: {name}"))); }
    if !workspace_path(workspace) { return Err(refuse(format!("relative literal workspace path required: {workspace}"))); }
    let source = root.join(workspace);
    let destination = root.join(ENDPOINT).join(name);
    let parent = destination.parent().ok_or(ErrorKind::InvalidInput)?;
    for path in [&source.join("package.json"), &destination, &parent.join(".repo-link-000000000000")] {
        if !allowed_path(path) { return Err(refuse(format!("workspace link exceeds the host path contract: {}", path.display()))); }
    }
    Ok((source, destination))
}

fn within(real_root: &Path, directory: &Path) -> io::Result<()> {
    for candidate in directory.ancestors() {
        match candidate.canonicalize() {
            Ok(real) if real.is_dir() && real.starts_with(real_root) => return Ok(()),
            Ok(_) => return Err(refuse(format!("workspace directory escapes its root: {}", directory.display()))),
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    Err(ErrorKind::NotFound.into())
}

/// 🔁️ Accepts a link whose resolved path is the planned source although a peer lane sync replaced the source directory identity meanwhile.
fn names_source(plan: &Plan) -> bool {
    matches!((plan.destination.canonicalize(), plan.source.canonicalize()), (Ok(left), Ok(right)) if left == right)
}

fn matched(plan: &Plan) -> io::Result<bool> {
    match fs::symlink_metadata(&plan.destination) {
        Ok(_) => {}
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error),
    }
    if plan.destination.read_link().is_err() {
        return Err(refuse(format!("workspace package destination is occupied: {}", plan.destination.display())));
    }
    let actual = fs::metadata(&plan.destination)
        .map_err(|_| refuse(format!("workspace package destination is dangling: {}", plan.destination.display())))?;
    if !actual.is_dir() { return Err(refuse(format!("workspace package destination names another source: {}", plan.destination.display()))); }
    if !same_file(&actual, &plan.owner) && !names_source(plan) {
        return Err(refuse(format!("workspace package destination names another source: {}", plan.destination.display())));
    }
    Ok(true)
}

fn manifest(path: &Path) -> io::Result<Value> {
    let bytes = bounded_file(path, MAX_MANIFEST)
        .ok_or_else(|| refuse(format!("bounded physical workspace manifest required: {}", path.display())))?;
    serde_json::from_slice(&bytes).map_err(io::Error::from)
}

fn roster(root: &Path, real_root: &Path, cancelled: &mut impl FnMut() -> bool) -> io::Result<Vec<Plan>> {
    let document = manifest(&root.join("package.json"))?;
    let workspaces = document["workspaces"].as_array().ok_or_else(|| refuse("declared root workspace array required"))?;
    if workspaces.len() > MAX_WORKSPACES { return Err(refuse("workspace roster exceeds its entry budget")); }
    let mut plans = Vec::with_capacity(workspaces.len());
    let mut workspaces_seen = BTreeSet::new();
    let mut names = BTreeSet::new();
    for workspace in workspaces {
        check(cancelled)?;
        let workspace = workspace.as_str().ok_or_else(|| refuse("relative literal workspace path required"))?;
        let (source, _) = paths(root, workspace, "workspace")?;
        if !workspaces_seen.insert(workspace.to_lowercase()) { return Err(refuse(format!("duplicate workspace path: {workspace}"))); }
        within(real_root, &source)?;
        let owner = fs::metadata(&source)?;
        if !owner.is_dir() { return Err(refuse(format!("workspace directory required: {}", source.display()))); }
        let document = manifest(&source.join("package.json"))?;
        let name = document["name"].as_str().unwrap_or_default();
        let (_, destination) = paths(root, workspace, name)?;
        if !names.insert(name.to_lowercase()) { return Err(refuse(format!("duplicate portable workspace package name: {name}"))); }
        within(real_root, destination.parent().ok_or(ErrorKind::InvalidInput)?)?;
        let plan = Plan { source, destination, owner };
        matched(&plan)?;
        plans.push(plan);
    }
    Ok(plans)
}

#[cfg(unix)]
fn prepare_parent(endpoint: &Path, parent: &Path) -> io::Result<()> {
    use std::ffi::{CString, c_char};
    use std::os::{fd::AsRawFd, unix::ffi::OsStrExt};
    #[cfg(target_os = "macos")]
    type Mode = std::ffi::c_ushort;
    #[cfg(not(target_os = "macos"))]
    type Mode = std::ffi::c_uint;
    unsafe extern "C" { fn mkdirat(parent: i32, name: *const c_char, mode: Mode) -> i32; }
    let create = |directory: &fs::File, path: &Path| -> io::Result<()> {
        let name = CString::new(path.file_name().ok_or(ErrorKind::InvalidInput)?.as_bytes())?;
        if unsafe { mkdirat(directory.as_raw_fd(), name.as_ptr(), 0o755) } != 0 {
            let error = io::Error::last_os_error();
            if error.kind() != ErrorKind::AlreadyExists { return Err(error); }
        }
        Ok(())
    };
    let root = fs::File::open(endpoint.parent().ok_or(ErrorKind::InvalidInput)?)?;
    create(&root, endpoint)?;
    local_endpoint(endpoint)?;
    let owner = endpoint.symlink_metadata()?;
    let directory = fs::File::open(endpoint)?;
    if !owner.is_dir() || !same_file(&owner, &directory.metadata()?) {
        return Err(refuse("workspace namespace changed before publication"));
    }
    if parent != endpoint { create(&directory, parent)?; }
    Ok(())
}

#[cfg(windows)]
fn prepare_parent(endpoint: &Path, parent: &Path) -> io::Result<()> {
    use std::os::windows::fs::OpenOptionsExt;
    let create = |path| match fs::create_dir(path) {
        Err(error) if error.kind() == ErrorKind::AlreadyExists => Ok(()),
        result => result,
    };
    create(endpoint)?;
    local_endpoint(endpoint)?;
    let owner = endpoint.symlink_metadata()?;
    let directory = fs::OpenOptions::new().read(true).share_mode(3).custom_flags(0x0200_0000).open(endpoint)?;
    if !owner.is_dir() || !same_file(&owner, &directory.metadata()?) {
        return Err(refuse("workspace namespace changed before publication"));
    }
    if parent != endpoint { create(parent)?; }
    Ok(())
}

fn local_endpoint(endpoint: &Path) -> io::Result<()> {
    match endpoint.symlink_metadata() {
        Ok(facts) if facts.is_dir() && endpoint.read_link().is_err() => Ok(()),
        Ok(_) => Err(refuse(format!("workspace namespace changed before publication: {}", endpoint.display()))),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

fn resolver_root(parent: &Path) -> io::Result<&Path> {
    if parent.file_name().is_some_and(|name| name == ENDPOINT) { Ok(parent) }
    else { parent.parent().ok_or_else(|| ErrorKind::InvalidInput.into()) }
}

fn recheck(real_root: &Path, parent: &Path, parent_facts: &Metadata, plan: &Plan) -> io::Result<()> {
    local_endpoint(resolver_root(parent)?)?;
    within(real_root, parent)?;
    within(real_root, &plan.source)?;
    if !same_file(parent_facts, &parent.metadata()?) || !same_file(&plan.owner, &plan.source.metadata()?) {
        return Err(io::Error::new(ErrorKind::ResourceBusy, format!("workspace package owner changed before publication: {}", plan.destination.display())));
    }
    Ok(())
}

#[cfg(unix)]
fn create_link(real_root: &Path, parent: &Path, parent_facts: &Metadata, plan: &Plan,
    cancelled: &mut impl FnMut() -> bool) -> io::Result<()> {
    use std::ffi::{CString, c_char};
    use std::os::{fd::AsRawFd, unix::ffi::OsStrExt};
    unsafe extern "C" { fn symlinkat(source: *const c_char, parent: i32, name: *const c_char) -> i32; }
    let directory = fs::File::open(parent)?;
    let source = CString::new(plan.source.as_os_str().as_bytes())?;
    let name = CString::new(plan.destination.file_name().ok_or(ErrorKind::InvalidInput)?.as_bytes())?;
    check(cancelled)?;
    recheck(real_root, parent, parent_facts, plan)?;
    if !same_file(parent_facts, &directory.metadata()?) { return Err(refuse("workspace package parent changed before publication")); }
    if unsafe { symlinkat(source.as_ptr(), directory.as_raw_fd(), name.as_ptr()) } != 0 { Err(io::Error::last_os_error()) }
    else { Ok(()) }
}

#[cfg(not(any(unix, windows)))]
fn prepare_parent(_endpoint: &Path, _parent: &Path) -> io::Result<()> { Err(ErrorKind::Unsupported.into()) }

#[cfg(not(any(unix, windows)))]
fn create_link(_real_root: &Path, _parent: &Path, _parent_facts: &Metadata, _plan: &Plan,
    _cancelled: &mut impl FnMut() -> bool) -> io::Result<()> { Err(ErrorKind::Unsupported.into()) }

/// 🔁️ Publishes one link and re-observes the source identity when a peer lane sync replaced it mid-publication.
fn publish(real_root: &Path, plan: &Plan, cancelled: &mut impl FnMut() -> bool) -> io::Result<()> {
    let mut plan = Plan { source: plan.source.clone(), destination: plan.destination.clone(), owner: plan.owner.clone() };
    for attempt in 0..REOBSERVATIONS {
        match publish_once(real_root, &plan, cancelled) {
            Err(error) if error.kind() == ErrorKind::ResourceBusy && attempt + 1 < REOBSERVATIONS => {
                within(real_root, &plan.source)?;
                let owner = fs::metadata(&plan.source)?;
                if !owner.is_dir() { return Err(refuse(format!("workspace directory required: {}", plan.source.display()))); }
                plan.owner = owner;
            }
            result => return result,
        }
    }
    Err(ErrorKind::ResourceBusy.into())
}

fn publish_once(real_root: &Path, plan: &Plan, cancelled: &mut impl FnMut() -> bool) -> io::Result<()> {
    check(cancelled)?;
    if matched(plan)? { return Ok(()); }
    let parent = plan.destination.parent().ok_or(ErrorKind::InvalidInput)?;
    let endpoint = resolver_root(parent)?;
    local_endpoint(endpoint)?;
    within(real_root, parent)?;
    prepare_parent(endpoint, parent)?;
    local_endpoint(endpoint)?;
    within(real_root, parent)?;
    let facts = parent.metadata()?;
    #[cfg(windows)]
    use windows::create_link;
    match create_link(real_root, parent, &facts, plan, cancelled) {
        Err(error) if error.kind() != ErrorKind::Interrupted => if matched(plan)? { Ok(()) } else { Err(error) },
        result => result,
    }
}

pub(super) struct Prepared {
    real_root: PathBuf,
    plans: Vec<Plan>,
}

impl Prepared {
    pub(super) fn inspect(root: &Path, mut cancelled: impl FnMut() -> bool) -> io::Result<Self> {
        check(&mut cancelled)?;
        let real_root = root.canonicalize()?;
        local_endpoint(&root.join(ENDPOINT))?;
        let plans = roster(root, &real_root, &mut cancelled)?;
        Ok(Self { real_root, plans })
    }

    pub(super) fn publish(self, mut cancelled: impl FnMut() -> bool) -> io::Result<()> {
        for plan in &self.plans { publish(&self.real_root, plan, &mut cancelled)?; }
        check(&mut cancelled)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
