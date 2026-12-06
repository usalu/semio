//! 🧷 Rechecks the stage and publishes a verified standalone workspace lock.

use super::document::{Document, observe};
use semio_framework_filesystem_workspace::{self as fs, EntryFacts, Workspace};
use semio_framework_hash::sha256_hex;

const LOCK: &str = "Cargo.lock";

pub struct Publication<'a> {
    pub stage: &'a Workspace,
    pub tree: &'a Workspace,
    pub path: &'a str,
    pub document: Document,
    pub document_prior: &'a EntryFacts,
    pub lock_prior: Option<&'a (EntryFacts, Vec<u8>)>,
    pub live_lock: Option<&'a [u8]>,
}

fn same(name: &str, workspace: &Workspace, expected: Option<&EntryFacts>) -> Result<(), fs::Error> {
    let actual = workspace.entry_facts(name, &|| false)?;
    if actual.as_ref() == expected { return Ok(()); }
    Err(fs::Error { kind: fs::ErrorKind::Conflict, path: name.into(), detail: "Stage changed before lock publication".into(), recovery_path: None })
}

/// 🗝 Writes the immutable base first and publishes the Stage document only after the lock succeeds.
pub fn write(
    mut request: Publication<'_>,
    bytes: &[u8],
    checked: &dyn Fn() -> Result<(), fs::Error>,
) -> Result<bool, String> {
    if request.lock_prior.is_none() && request.live_lock == Some(bytes) {
        same(LOCK, request.tree, None).and_then(|()| checked()).map_err(|error| error.detail)?;
        return Ok(false);
    }
    if let Some(live) = request.live_lock {
        let hash = sha256_hex(live);
        request.stage.ensure_owned_directory("base").map_err(|error| error.detail)?;
        let base = request.stage.anchored_directory("base", &|| false).map_err(|error| error.detail)?;
        match observe(&base, &hash, super::source::bound("maximumFileBytes"), &|| false).map_err(|error| error.detail)? {
            Some((_, held)) if held == live => (),
            Some(_) => return Err("Stage base does not match its digest".into()),
            None => {
                let transient = format!(".stage-base-{}", std::process::id());
                base.publish_owned_file(&hash, &transient, live, None, &|| false, checked).map_err(|error| error.error.detail)?;
            }
        }
    }
    request.document.record_write(request.path, request.live_lock);
    let mut next = Vec::new();
    let format = serde_json::ser::PrettyFormatter::with_indent(b" ");
    serde::Serialize::serialize(&request.document, &mut serde_json::Serializer::with_formatter(&mut next, format))
        .map_err(|error| error.to_string())?;
    let transient = format!(".stage-lock-{}", std::process::id());
    let document_current = || same("stage.json", request.stage, Some(request.document_prior));
    let admissible = || { document_current()?; checked() };
    let written = request.tree.publish_owned_file(LOCK, &transient, bytes, request.lock_prior.map(|pair| &pair.0), &|| false, &admissible)
        .map_err(|error| error.error.detail)?;
    let (created, held) = observe(request.tree, LOCK, super::source::bound("maximumFileBytes"), &|| false)
        .map_err(|error| error.detail)?.ok_or("Published lock disappeared")?;
    if written.physical_identity() != created.physical_identity() || held != bytes {
        return Err("Published lock lost physical custody".into());
    }
    let after_lock = || { same(LOCK, request.tree, Some(&created))?; checked() };
    match request.stage.publish_owned_file("stage.json", &transient, &next, Some(request.document_prior), &|| false, &after_lock) {
        Ok(_) => Ok(true),
        Err(error) if error.committed => Err(error.error.detail),
        Err(error) => {
            let rollback = match request.lock_prior {
                Some((_, prior)) => request.tree.publish_owned_file(LOCK, &transient, prior, Some(&created), &|| false, &|| Ok(()))
                    .map(|_| ()).map_err(|error| error.error.detail),
                None => request.tree.retire_owned_file(LOCK, &created).map_err(|error| error.detail),
            };
            rollback.map_err(|detail| format!("{} ({detail})", error.error.detail))?;
            Err(error.error.detail)
        }
    }
}
