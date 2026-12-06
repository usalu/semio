//! 💽️ Reads bounded CAS receipts and the caller's available space.

use super::{Partition, Request, Role, POLICY, reserve, render};
use semio_framework_repo_cache_status::{cancelled_status,now_ms,read_text,Outcome};
use semio_framework_repo_preflight::physical::{volume, Volume};
use serde_json::Value;
use std::{env, fs, io, path::{Component, Path, PathBuf}, sync::LazyLock};

static IMAGE_SUFFIX: LazyLock<String> = LazyLock::new(|| serde_json::from_str::<Value>(super::VOLUME).expect("authored CAS volume schema")["definitions"]["Protocol"]["const"]["imageSuffix"].as_str().expect("authored CAS image suffix").into());

fn normalized(path: &Path) -> Option<PathBuf> {
    let path = if path.is_absolute() { path.to_owned() } else { env::current_dir().ok()?.join(path) };
    let mut absolute = PathBuf::new();
    for component in path.components() {
        match component {
            Component::ParentDir => { absolute.pop(); }
            Component::CurDir => {}
            _ => absolute.push(component),
        }
    }
    absolute.is_absolute().then_some(absolute)
}

fn root() -> Option<PathBuf> {
    if let Some(explicit) = env::var_os("SEMIO_CAS_ROOT").filter(|value| !value.is_empty()) {
        return Some(explicit.into());
    }
    let home = env::var_os("HOME").filter(|value| !value.is_empty()).or_else(|| env::var_os("USERPROFILE").filter(|value| !value.is_empty())).map(PathBuf::from).or_else(env::home_dir);
    let base = if cfg!(windows) {
        env::var_os("LOCALAPPDATA").map(PathBuf::from).or_else(|| Some(home?.join("AppData").join("Local")))?
    } else {
        home?.join(".cache")
    };
    let mut root = PathBuf::new();
    for part in base.join("semio").join("cas").components() {
        match part {
            Component::ParentDir if root.file_name().is_some_and(|name| name != "..") => { root.pop(); }
            _ => root.push(part),
        }
    }
    Some(root)
}

fn receipt(path: &Path, bound: usize) -> Result<Value, ()> {
    match read_text(path, bound) {
        Ok(contents) => Ok(serde_json::from_str(&contents).unwrap_or_default()),
        Err(error) if matches!(error.kind(), io::ErrorKind::NotFound | io::ErrorKind::PermissionDenied | io::ErrorKind::NotADirectory | io::ErrorKind::IsADirectory) => Ok(Value::Null),
        Err(_) => Err(()),
    }
}

fn live_role(path: &Path, now: u64) -> Result<&'static Role, ()> {
    if let Ok(explicit) = env::var("SEMIO_CAS_ROLE") {
        if let Some(role) = POLICY.sizing.roles.iter().find(|row| row.id == explicit) {
            return Ok(role);
        }
    }
    for role in POLICY.sizing.roles.iter().rev() {
        let value = receipt(&path.join("v1").join("r").join(format!("{}.json", role.id)), 4096)?;
        if value["expiresAtMs"].as_f64().is_some_and(|time| time > now as f64) {
            return Ok(role);
        }
    }
    Ok(super::role(None))
}

fn nearest(path: &Path) -> Option<&Path> {
    path.ancestors().find(|path| fs::symlink_metadata(path).is_ok())
}

fn space(path: &Path) -> Option<Volume> {
    let facts = volume(nearest(path)?).ok()?;
    (facts.total_bytes > 0 && facts.total_bytes >= facts.available_bytes).then_some(facts)
}

#[cfg(unix)]
fn mount(path: &Path) -> Option<String> {
    use std::os::unix::fs::MetadataExt;
    let path = nearest(path)?;
    let device = fs::symlink_metadata(path).ok()?.dev();
    let boundary = path.ancestors().skip(1).take_while(|parent| {
        fs::symlink_metadata(parent).is_ok_and(|metadata| metadata.dev() == device)
    }).last().unwrap_or(path);
    Some(boundary.to_str()?.into())
}

#[cfg(not(unix))]
fn mount(path: &Path) -> Option<String> {
    Some(path.ancestors().last()?.to_str()?.into())
}

#[cfg(unix)]
fn is_owned(path: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    path.parent().and_then(|parent| fs::metadata(parent).ok()).zip(fs::metadata(path).ok())
        .is_some_and(|(parent, child)| parent.dev() != child.dev())
}

#[cfg(not(unix))]
fn is_owned(_path: &Path) -> bool { false }

fn partition(path: &Path, role: &Role) -> Result<Option<Partition>, ()> {
    let mut image = path.as_os_str().to_os_string();
    image.push(IMAGE_SUFFIX.as_str());
    let image = PathBuf::from(image);
    let backing = image.exists().then_some(image.as_path());
    if let Some(backing) = backing.filter(|_| is_owned(path)) {
        if let Some(inside) = space(path) {
            let outside = space(backing);
            let free = outside.map_or(inside.available_bytes, |host| {
                let inside_reserve = reserve(role, inside.total_bytes);
                let host_reserve = reserve(role, host.total_bytes);
                inside.available_bytes.min(host.available_bytes.saturating_sub(host_reserve).saturating_add(inside_reserve))
            });
            return Ok(Some(Partition {
                partition: mount(path).ok_or(())?,
                total_bytes: inside.total_bytes,
                free_bytes: free,
                role: Some(role.id.clone()),
                host_total_bytes: outside.map(|host| host.total_bytes),
            }));
        }
    }
    let anchor = backing.unwrap_or(path);
    space(anchor).map(|facts| Ok(Partition {
        partition: mount(anchor).ok_or(())?,
        total_bytes: facts.total_bytes,
        free_bytes: facts.available_bytes,
        role: Some(role.id.clone()),
        host_total_bytes: None,
    })).transpose()
}

pub(super) fn disk_admission_partition(path: &Path, now: u64) -> Result<Option<super::DiskAdmissionPartition>, ()> {
    let path = normalized(path).ok_or(())?;
    partition(&path, live_role(&path, now)?).map(|row| row.map(|row| super::DiskAdmissionPartition {
        mount: row.partition, total_bytes: row.total_bytes, free_bytes: row.free_bytes,
    }))
}

fn output(request: &Request, root: &Path, now: u64) -> Result<String, ()> {
    let absolute = normalized(root).ok_or(())?;
    let role = live_role(&absolute, now)?;
    let partition = partition(&absolute, role)?;
    let census = receipt(&absolute.join("v1").join("census.json"), 8 * 1024 * 1024)?;
    let hint = receipt(&absolute.join("v1").join("usage.json"), 4096)?;
    render::output(request, root.to_str().ok_or(())?, partition.as_ref(), &census, &hint, now).ok_or(())
}

pub(super) fn run(request: &Request, cancelled: &dyn Fn() -> bool) -> Outcome {
    let cancelled_output = || cancelled_status(request.language.as_deref().expect("public language"));
    if cancelled() { return cancelled_output(); }
    let result = root().ok_or(()).and_then(|root| output(request, &root, now_ms()));
    if cancelled() { return cancelled_output(); }
    result.map_or(Outcome::Unavailable, Outcome::Output)
}
