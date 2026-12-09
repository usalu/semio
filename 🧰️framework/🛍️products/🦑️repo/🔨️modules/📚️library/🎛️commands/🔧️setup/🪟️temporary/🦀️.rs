//! 🪟️ A Windows temporary root the native bootstrap can use: an existing ASCII path, an owned directory junction to the physical target, or an owned drive alias, so installers never see a non-ASCII or over-long temporary path (256-character limit). The physical target is never copied or deleted.
//! @see ../../../../🔩️native/🥾️bootstrap/📁️temporary/🟦️.ts
//! @see ../../../../🔩️native/🥾️bootstrap/🧪️tests/🧰️toolchain/🔣️.json

use std::path::{Path, PathBuf};

/// 📏️ The longest temporary root, leaving room within 256-character paths.
pub const MAXIMUM_ROOT_LENGTH: usize = 128;
/// 🔗️ The room a junction owner and its alias add below a root.
pub const JUNCTION_SUFFIX_LENGTH: usize = 12;

/// 🧭️ How a temporary target becomes an ASCII root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Plan { Direct(String), Junction(Vec<String>), Drive }

/// 🧵️ A retained ASCII alias; closing it releases the alias and nothing else.
pub struct Lease { pub path: String, close: Option<Box<dyn FnOnce() -> Result<(), String>>> }

impl Lease {
    /// 🧷️ A lease that releases nothing.
    pub fn direct(path: String) -> Self { Self { path, close: None } }
    /// 🧷️ A lease with a release step.
    pub fn owned(path: String, close: impl FnOnce() -> Result<(), String> + 'static) -> Self { Self { path, close: Some(Box::new(close)) } }
    /// 🔓️ Releases the alias.
    pub fn close(mut self) -> Result<(), String> { self.close.take().map_or(Ok(()), |close| close()) }
}

/// 🌿️ The outside world of the alias: physical paths, directory identity, junctions and drives.
pub trait Port {
    /// 📍️ The physical path of a directory.
    fn realpath(&self, path: &str) -> Result<String, String>;
    /// 🪪️ Whether two paths name the same directory.
    fn same_directory(&self, first: &str, second: &str) -> bool;
    /// 🔗️ An owned junction below `root` to `target`, `None` when it cannot be made.
    fn junction(&self, root: &str, target: &str) -> Option<Lease>;
    /// 💽️ An owned drive alias of `target`, `None` when none is free.
    fn drive(&self, target: &str) -> Option<Lease>;
}

fn inside(root: &str, path: &str) -> bool { Path::new(path).starts_with(root) }

/// 🪄️ Chooses an existing ASCII path, owned junctions, or an owned drive alias; `Err` for an empty or over-long target.
pub fn plan(target: &str, candidates: &[String]) -> Result<Plan, String> {
    if target.is_empty() || target.encode_utf16().count() > MAXIMUM_ROOT_LENGTH { return Err(target.to_owned()); }
    if target.is_ascii() { return Ok(Plan::Direct(target.to_owned())); }
    let roots: Vec<String> = candidates.iter().filter(|root| root.is_ascii() && root.len() + JUNCTION_SUFFIX_LENGTH <= MAXIMUM_ROOT_LENGTH).cloned().collect();
    Ok(if roots.is_empty() { Plan::Drive } else { Plan::Junction(roots) })
}

/// 🧵️ Retains an ASCII alias of the exact ticket-owned physical directory; the error is the reason it cannot.
pub fn acquire(target: &str, candidates: &[String], ticket: Option<&str>, port: &dyn Port) -> Result<Lease, String> {
    let mut physical = port.realpath(target)?;
    if let Some(ticket) = ticket {
        let ticket = port.realpath(ticket)?;
        let generated = port.realpath(&Path::new(&ticket).join("🗑️generated").to_string_lossy())?;
        if !inside(&ticket, &generated) { return Err("Native temporary files must remain physically inside the ticket generated directory".into()); }
        if port.same_directory(target, &generated) { physical = generated; } else if !inside(&generated, &physical) { return Err("Native temporary files must remain physically inside the ticket generated directory".into()); }
    }
    if physical.encode_utf16().count() > MAXIMUM_ROOT_LENGTH { return Err("Native physical temporary targets must reserve 128 characters within the 256-character path limit".into()); }
    let lease = match plan(target, candidates)? {
        Plan::Direct(root) => Lease::direct(root),
        Plan::Junction(roots) => roots.iter().find_map(|root| port.junction(root, &physical)).or_else(|| port.drive(&physical)).ok_or("No owned ASCII Windows temporary alias is available")?,
        Plan::Drive => port.drive(&physical).ok_or("No owned ASCII Windows temporary alias is available")?,
    };
    if !lease.path.is_ascii() || lease.path.encode_utf16().count() > MAXIMUM_ROOT_LENGTH || !port.same_directory(&lease.path, &physical) {
        let _ = lease.close();
        return Err("Native temporary alias must name the exact bounded physical target".into());
    }
    Ok(lease)
}

/// 🧵️ Retains an ASCII alias through `body` and always releases it.
pub fn with<T>(target: &str, candidates: &[String], ticket: Option<&str>, port: &dyn Port, body: impl FnOnce(&str) -> T) -> Result<T, String> {
    let lease = acquire(target, candidates, ticket, port)?;
    let result = body(&lease.path);
    lease.close()?;
    Ok(result)
}

/// 🖥️ The operating system: junctions through `mklink /J` and drive aliases through `subst`, both system tools.
pub struct System;

fn quiet(program: &str, arguments: &[&str]) -> bool {
    semio_framework_repo_workspace::spawn_command(program).args(arguments).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status().is_ok_and(|status| status.success())
}

fn identity(path: &Path) -> Option<std::fs::Metadata> { std::fs::metadata(path).ok().filter(std::fs::Metadata::is_dir) }

impl Port for System {
    fn realpath(&self, path: &str) -> Result<String, String> {
        let resolved = std::fs::canonicalize(path).map_err(|error| error.to_string())?.to_string_lossy().into_owned();
        Ok(resolved.strip_prefix(r"\\?\").unwrap_or(&resolved).to_owned())
    }

    fn same_directory(&self, first: &str, second: &str) -> bool {
        match (identity(Path::new(first)), identity(Path::new(second))) {
            (Some(_), Some(_)) => matches!((std::fs::canonicalize(first), std::fs::canonicalize(second)), (Ok(left), Ok(right)) if left == right),
            _ => false,
        }
    }

    fn junction(&self, root: &str, target: &str) -> Option<Lease> {
        std::fs::create_dir_all(root).ok()?;
        let owner: PathBuf = (0..64).map(|attempt| Path::new(root).join(format!("nt-{}-{attempt}", std::process::id()))).find(|path| std::fs::create_dir(path).is_ok())?;
        let alias = owner.join("t");
        if !quiet("cmd.exe", &["/d", "/c", "mklink", "/J", &alias.to_string_lossy(), target]) { let _ = std::fs::remove_dir(&owner); return None; }
        let (alias_text, target_text) = (alias.to_string_lossy().into_owned(), target.to_owned());
        Some(Lease::owned(alias_text, move || {
            if !System.same_directory(&alias.to_string_lossy(), &target_text) { return Err("Native temporary junction ownership changed".into()); }
            std::fs::remove_dir(&alias).and_then(|()| std::fs::remove_dir(&owner)).map_err(|error| error.to_string())
        }))
    }

    fn drive(&self, target: &str) -> Option<Lease> {
        ('D'..='Z').rev().find_map(|letter| {
            let device = format!("{letter}:");
            if Path::new(&format!("{device}\\")).exists() || !quiet("subst", &[&device, target]) { return None; }
            let alias = format!("{device}\\");
            Some(Lease::owned(alias, move || if quiet("subst", &[&device, "/d"]) { Ok(()) } else { Err("Native temporary drive cleanup failed".into()) }))
        })
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
