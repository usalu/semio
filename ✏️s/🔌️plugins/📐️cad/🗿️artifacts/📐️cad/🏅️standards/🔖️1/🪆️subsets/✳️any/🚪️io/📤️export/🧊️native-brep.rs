//! 🧊️ Access to one exact CAD-owned BRep child for native export.

use semio_plugin::{ChildContentView, Fault};
use semio_s_artifact_cad_cad_model::snapshot::CadSnapshot;
use semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot;

fn unique_owned<'a>(target: &str, roster: impl Iterator<Item = &'a str>) -> bool {
    !target.trim().is_empty() && roster.filter(|id| *id == target).take(2).count() == 1
}

/// 🪪️ Borrows exactly the named BRep child from the captured CAD owner and typed child view.
/// The snapshot is in local model coordinates; the caller must explicitly handle placement.
pub fn owned_brep<'a>(snapshot: &CadSnapshot, children: &'a ChildContentView, child_id: &str) -> Result<semio_os_kernel::os_store::snapshot_read::SnapshotReadRef<'a, SemioBrepSnapshot>, Fault> {
    if snapshot.breps.len() > 1024 || !unique_owned(child_id, snapshot.breps.iter().map(|child| child.child_id.as_str())) {
        return Err(Fault::from("cad.export.brep-child-not-owned"));
    }
    children.typed_read::<SemioBrepSnapshot>("breps", child_id)
}

/// 🔗️ Executes against the same roster-qualified original child without cloning it.
pub fn with_owned_brep<T>(snapshot: &CadSnapshot, children: &ChildContentView, child_id: &str, read: impl FnOnce(&SemioBrepSnapshot) -> Result<T, Fault>) -> Result<T, Fault> {
    let source = owned_brep(snapshot, children, child_id)?;
    read(&source)
}
