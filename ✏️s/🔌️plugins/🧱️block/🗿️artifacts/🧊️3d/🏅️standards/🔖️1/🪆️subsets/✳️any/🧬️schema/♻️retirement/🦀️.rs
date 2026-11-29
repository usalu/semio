//! ♻️ Block3d document retirement: every semantic field derives its owner; only the materialized kit catalog behind the child handle needs this snapshot to lift it into a leased shared owner.

use crate::Block3dSnapshot;
use semio_framework_value::retirement::{RetireOwned, arc_custody::ArcLease};
use semio_s_artifact_stdio_semio_kit::schema::snapshot::SemioKitSnapshot;

/// 📚️ Every field of a document paired with its leased materialized kit catalog, so the last alias pays the catalog release and every other alias only drops its count.
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
#[doc(hidden)]
pub struct Block3dSnapshotSources {
    schema: String,
    object_kind: semio_s_plugin_block::BlockKindIdentity,
    representations: Vec<semio_s_plugin_block::BlockRepresentation>,
    catalog: store::os_store::artifact_child::ArtifactChild<SemioKitSnapshot>,
    vortex_kind_extra: Vec<crate::Block3dVortexKindExtra>,
    vortices: Vec<crate::Block3dVortexTemplate>,
    compatibility: Vec<semio_s_plugin_block::BlockCompatibilityRule>,
    attributes: Vec<semio_s_plugin_block::BlockAttribute>,
    authors: Vec<semio_s_plugin_block::BlockAuthor>,
    camera3d: semio_s_plugin_block::BlockCamera3d,
    meta: semio_s_plugin_block::BlockMeta,
    catalog_owner: Option<ArcLease<SemioKitSnapshot>>,
}

/// 📚️ A document retires every field as a paid child and lifts its materialized kit catalog into a leased shared owner.
impl RetireOwned for Block3dSnapshot {
    type RetirementCursor = <Block3dSnapshotSources as RetireOwned>::RetirementCursor;
    fn retirement_seed(mut self) -> Self::RetirementCursor {
        let catalog_owner = self.catalog.take_local_owner::<SemioKitSnapshot>().ok().flatten().map(ArcLease::new);
        let Self { schema, object_kind, representations, catalog, vortex_kind_extra, vortices, compatibility, attributes, authors, camera3d, meta } = self;
        Block3dSnapshotSources { schema, object_kind, representations, catalog, vortex_kind_extra, vortices, compatibility, attributes, authors, camera3d, meta, catalog_owner }.retirement_seed()
    }
    fn controlled_retirement_supported() -> bool {
        true
    }
}
