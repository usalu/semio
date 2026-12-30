fn viewer_mesh<'a>(children: &'a ChildContentView, slot: &str, child: &ArtifactChild<SemioMeshSnapshot>) -> Option<(store::os_store::snapshot_read::SnapshotReadRef<'a, SemioMeshSnapshot>, [u8; 32])> {
    if !matches!(slot, "parts" | "containers") { return None; }
    let fields = children.reference_fields(slot, &child.child_id)?;
    let dialect = &child.target.dialect;
    if fields.child_id != child.child_id || fields.artifact_id != child.target.artifact_id || fields.artifact_kind != dialect.artifact_kind || fields.standard != dialect.standard || fields.subset != dialect.subset || dialect.artifact_kind != "s.stdio.semio" || dialect.standard != "v1" || dialect.subset != "mesh" { return None; }
    let revision = children.revision(slot, &child.child_id).ok()?;
    let snapshot = children.typed_read::<SemioMeshSnapshot>(slot, &child.child_id).ok()?;
    if snapshot.schema != STDIO_SEMIOMESH_DOCUMENT_SCHEMA { return None; }
    Some((snapshot, revision))
}
