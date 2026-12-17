//! 🧷️ Re-receipts an image directory whose backing file was moved into it by rename: the backing keeps its inode, size and single name, the mount point is detached and empty; only the ancestry chain and the identity of the underlying mount directory in `image.json` are replaced.
//! @see https://man7.org/linux/man-pages/man2/rename.2.html

use semio_framework_repo_doctor::{Json, Q};
use std::{fs, path::Path};

#[cfg(unix)]
fn facts(meta: &fs::Metadata) -> (u64, u64, u64, u32, u64) { use std::os::unix::fs::MetadataExt; (meta.dev(), meta.ino(), meta.nlink(), meta.mode(), meta.len()) }
#[cfg(not(unix))]
fn facts(meta: &fs::Metadata) -> (u64, u64, u64, u32, u64) { (0, 0, 1, 0, meta.len()) }

/// 🔗️ The inode of every directory above the canonical image directory, nearest first, as decimal strings.
pub fn ancestry(directory: &Path) -> Result<Vec<String>, String> {
    let real = fs::canonicalize(directory).map_err(|error| error.to_string())?;
    real.ancestors().skip(1).map(|path| fs::symlink_metadata(path).map(|meta| facts(&meta).1.to_string()).map_err(|error| error.to_string())).collect()
}

/// 🧾️ What the receipt of a directory must say once the backing file is the published image: `Ok(None)` while it already does, else the receipt with the moved identities.
pub fn plan(directory: &Path) -> Result<Option<Json>, String> {
    let text = fs::read_to_string(directory.join("image.json")).map_err(|error| error.to_string())?;
    let mut receipt = Json::parse(&text).filter(|row| row.g("version").n() == 1.0).ok_or("The receipt is damaged / Die Quittung ist beschädigt")?;
    let backing = fs::symlink_metadata(directory.join("fixed.dmg")).map_err(|error| error.to_string())?;
    let (_, inode, links, _, size) = facts(&backing);
    if !backing.is_file() || inode != receipt.g("ino").n() as u64 || size != receipt.g("size").n() as u64 || links != 1 { return Err("The backing file is not the published image / Die Trägerdatei ist nicht das veröffentlichte Image".into()); }
    let chain = Json::arr(ancestry(directory)?.into_iter().map(Json::str));
    let mount = fs::symlink_metadata(directory.join("m")).map_err(|error| error.to_string())?;
    let (device, mount_inode, _, mode, _) = facts(&mount);
    let held = receipt.g("mountDirectory").clone();
    let bare = mount.is_dir() && device == facts(&fs::symlink_metadata(directory).map_err(|error| error.to_string())?).0 && fs::read_dir(directory.join("m")).map_err(|error| error.to_string())?.next().is_none();
    let mut changed = receipt.g("ancestry") != &chain;
    receipt.set("ancestry", chain);
    if bare {
        let current = Json::obj().with("dev", Json::str(receipt.g("dev").n().to_string())).with("ino", Json::str(mount_inode.to_string())).with("mode", Json::Int(i64::from(mode)));
        changed |= held != current;
        receipt.set("mountDirectory", current);
    }
    Ok(changed.then_some(receipt))
}

/// 🧷️ Replaces the receipt atomically when {@link plan} found moved identities; answers what happened (`current`, `done`). The device of the mount directory stays in the namespace of the published backing device, which the runtime maps to the current one.
pub fn rebind(directory: &Path) -> Result<&'static str, String> {
    let Some(receipt) = plan(directory)? else { return Ok("current") };
    let staged = directory.join("image.json.rebind");
    fs::write(&staged, format!("{}\n", receipt.compact())).map_err(|error| error.to_string())?;
    fs::rename(&staged, directory.join("image.json")).map_err(|error| error.to_string())?;
    Ok("done")
}
