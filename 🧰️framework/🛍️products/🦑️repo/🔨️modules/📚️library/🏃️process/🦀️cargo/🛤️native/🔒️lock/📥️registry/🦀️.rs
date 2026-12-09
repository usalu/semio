//! 📥️ Keeps the shared registry holding every package of the locked graph before an offline Cargo reads it: a lock that is current says nothing about the registry, so the archives and the index entries of the locked registry packages are checked, and what is missing is fetched online with `cargo fetch --locked`, which never writes the lockfile.
//! @see ../🦀️.rs
//! @see https://doc.rust-lang.org/cargo/commands/cargo-fetch.html

use super::{bounded, field, joined, limit, missing_crate, package_starts, policy, posix_native, resolve, say, Diagnostic, Failure, Port, Refused, Run};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// 🔐️ The `(name, version)` of every registry package a lockfile text pins, sorted and unique; path and git packages are not the registry's.
pub fn locked_archives(content: &str) -> Vec<(String, String)> {
    let mut cuts = package_starts(content);
    cuts.push(content.len());
    let mut rows: Vec<(String, String)> = cuts.windows(2).map(|pair| &content[pair[0]..pair[1]]).filter(|part| {
        let source = field(part, "source");
        source.starts_with("registry+") || source.starts_with("sparse+")
    }).map(|part| (field(part, "name"), field(part, "version"))).collect();
    rows.sort();
    rows.dedup();
    rows
}

fn index_entry(name: &str) -> PathBuf {
    let lower = name.to_lowercase();
    let letters: Vec<char> = lower.chars().collect();
    let part = |from: usize, to: usize| letters[from..to].iter().collect::<String>();
    match letters.len() {
        1 => PathBuf::from("1").join(&lower),
        2 => PathBuf::from("2").join(&lower),
        3 => PathBuf::from("3").join(part(0, 1)).join(&lower),
        _ => PathBuf::from(part(0, 2)).join(part(2, 4)).join(&lower),
    }
}

fn directories(parent: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(parent).map(|entries| entries.filter_map(Result::ok).map(|entry| entry.path()).filter(|path| path.is_dir()).collect()).unwrap_or_default()
}

/// 🕳️ The `name-version` of every locked package whose archive or whose index entry the Cargo home does not hold, in lock order.
pub fn registry_missing(home: &Path, locked: &[(String, String)]) -> Vec<String> {
    let archives = directories(&home.join(policy()["registryCache"].as_str().expect("cache")));
    let indexes: Vec<PathBuf> = directories(&home.join(policy()["registryIndex"].as_str().expect("index"))).into_iter().map(|path| path.join(".cache")).collect();
    let suffix = policy()["archiveSuffix"].as_str().expect("suffix");
    locked.iter().filter(|(name, version)| {
        let file = format!("{name}-{version}{suffix}");
        !archives.iter().any(|directory| directory.join(&file).is_file()) || !indexes.iter().any(|directory| directory.join(index_entry(name)).is_file())
    }).map(|(name, version)| format!("{name}-{version}")).collect()
}

/// 🧾️ What one registry ensure is asked: the selected manifest, the Cargo home the offline Cargo reads and whether a network grant is absent.
pub struct Registry<'a> { pub manifest: &'a Path, pub home: &'a Path, pub offline: bool }

fn refusal(key: &str, missing: &[String], workspace: &str, run: &Run) -> Failure {
    let (characters, lines) = (limit("diagnosticCharacters"), limit("diagnosticLines"));
    let output = format!("{}\n{}", run.stderr, run.stdout);
    let detail = bounded(output.split('\n').find(|row| row.starts_with("error")).unwrap_or(""), limit("detailCharacters"), 1).to_owned();
    let (stderr, stdout) = (bounded(&run.stderr, characters, lines).to_owned(), bounded(&run.stdout, characters, lines).to_owned());
    let truncated = stderr != run.stderr || stdout != run.stdout;
    let first = missing.first().cloned().unwrap_or_default();
    let (en, de) = say(key, &[("workspace", workspace.to_owned()), ("count", missing.len().to_string()), ("crate", first.clone()), ("detail", detail)]);
    Failure::Refused(Box::new(Refused { crate_name: missing_crate(&output).or(Some(first).filter(|name| !name.is_empty())), diagnostic: Diagnostic { version: 1, status: run.status, stderr, stdout, truncated }, en, de }))
}

/// 📥️ Makes the Cargo home hold every archive and index entry of the locked graph of the workspace owning the manifest, once per gap, under a per-home try-lease and with a report before and after the fetch; answers how many packages were missing and are now held.
pub fn ensure_registry(request: &Registry<'_>, port: &dyn Port) -> Result<usize, Failure> {
    let manifest = resolve(request.manifest);
    let manifest_text = posix_native(&manifest);
    let located = port.run(&["locate-project", "--workspace", "--message-format", "plain", "--manifest-path", manifest_text.as_str()].map(str::to_owned));
    if located.status.is_none() { return Err(Failure::Cancelled); }
    let owner = if located.status == Some(0) && !located.stdout.trim().is_empty() { PathBuf::from(located.stdout.trim().split('\n').next().unwrap_or("")) } else { manifest.clone() };
    let workspace = owner.parent().map(Path::to_owned).unwrap_or_default();
    let workspace_text = posix_native(&workspace);
    let Ok(content) = std::fs::read_to_string(workspace.join("Cargo.lock")) else { return Ok(0) };
    let locked = locked_archives(&content);
    let missing = || registry_missing(request.home, &locked);
    let gap = missing();
    if gap.is_empty() { return Ok(0); }
    if request.offline { return Err(refusal("unfetchableOffline", &gap, &workspace_text, &Run::default())); }
    let resource = format!("{}registry:{}", policy()["resourcePrefix"].as_str().expect("prefix"), posix_native(request.home));
    let (started, mut reported) = (Instant::now(), Instant::now());
    loop {
        if let Some(hold) = port.try_hold(&resource) {
            let gap = missing();
            if gap.is_empty() { return Ok(0); }
            port.report(&joined(&say("fetching", &[("workspace", workspace_text.clone()), ("count", gap.len().to_string()), ("crate", gap[0].clone())])));
            let fetched = port.run(&["fetch", "--locked", "--manifest-path", manifest_text.as_str()].map(str::to_owned));
            drop(hold);
            if fetched.status.is_none() { return Err(Failure::Cancelled); }
            let after = missing();
            if fetched.status != Some(0) || !after.is_empty() { return Err(refusal("unfetchable", if after.is_empty() { &gap } else { &after }, &workspace_text, &fetched)); }
            port.report(&joined(&say("fetched", &[("workspace", workspace_text.clone()), ("count", locked.len().to_string())])));
            return Ok(gap.len());
        }
        if missing().is_empty() { return Ok(0); }
        if reported.elapsed() >= Duration::from_millis(limit("waitingReportMilliseconds") as u64) {
            reported = Instant::now();
            port.report(&joined(&say("waitingRegistry", &[("workspace", workspace_text.clone()), ("seconds", started.elapsed().as_secs_f64().round().to_string())])));
        }
        if !port.pause(limit("pollMilliseconds") as u64) { return Err(Failure::Cancelled); }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
