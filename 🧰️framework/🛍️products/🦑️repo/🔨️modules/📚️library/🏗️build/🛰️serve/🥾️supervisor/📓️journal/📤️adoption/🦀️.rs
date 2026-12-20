//! 🧷️ Binds public start and replacement to the observed native generation.

use super::{custody_file, directory, Directory};
use super::super::super::{journal::Record, stop::Receipt};
use super::intent::{read_record, snapshot};
use semio_framework_hash::sha256_hex;
use std::{io, path::Path};

/// 🪪️ A public launch projection whose native receipt agrees with its physically opened generation.
pub(in super::super::super) struct Generation {
    pub record: Record,
    pub identity: String,
    pub retireable: bool,
}

fn refused() -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, "The native serve generation could not be verified")
}

fn observe(directory: &Directory) -> io::Result<Generation> {
    let record = read_record(directory)?;
    let bytes = directory.read_bounded(custody_file(), super::intent::maximum())?;
    let receipt: Receipt = serde_json::from_slice(&bytes).map_err(|_| refused())?;
    let snapshot = snapshot(&record);
    if !receipt.binds(&snapshot) { return Err(refused()); }
    if !snapshot.terminal && !receipt.live_for(&snapshot) { return Err(io::ErrorKind::WouldBlock.into()); }
    let retireable = receipt.gone_for(&snapshot);
    Ok(Generation { record, identity: sha256_hex(&bytes), retireable })
}

/// 🏠️ Provisions the canonical private native serve root through its platform owner.
pub(in super::super::super) fn prepare_root(path: &Path) -> io::Result<()> {
    directory::ensure_private_root(path)
}

/// 🔎️ Observes exactly the named generation through a held physical directory.
pub(in super::super::super) fn observe_generation(path: &Path) -> io::Result<Generation> {
    observe(&Directory::open(path)?)
}

/// 📦️ Archives only the exact terminal generation selected by this launch.
pub(in super::super::super) fn retire_generation(path: &Path, destination: &str, identity: &str) -> io::Result<()> {
    directory::retire_generation(path, destination, |held| {
        let current = observe(held)?;
        if current.retireable && current.identity == identity { Ok(()) } else { Err(refused()) }
    })
}
