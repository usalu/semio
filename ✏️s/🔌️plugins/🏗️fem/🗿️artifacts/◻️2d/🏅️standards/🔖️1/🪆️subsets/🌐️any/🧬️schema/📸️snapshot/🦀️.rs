//! 🧬️ Fem2d snapshot schema — artifact-lane fields only.

use crate::standards::v1::subsets::any::schema::structure::{FemCombination, FemElement, FemLoadCase, FemMeshSettings, FemRegion, FemSection, FemSupport};
use ::semio_framework_schema::ArtifactSchema;
use semio_framework_value_derive::ToValue;

#[path="❄️reference/🦀️.rs"]mod reference;
pub use reference::Fem2dSnapshotValue;
#[path="native.rs"]mod native;
#[path="cold.rs"]pub mod cold;
pub use native::Fem2dReceiving;
#[path="record.rs"]mod record;
#[path="receive-record.rs"]mod receive_record;
#[path="projection.rs"]mod projection;
semio_s_fem_receiving::write_pack!(Fem2dSnapshot,Fem2dSnapshotValue,"fem.fem2d");
#[path="identity-index.rs"]mod identity_index;
#[cfg(feature = "testkit")]
#[path="retiring.rs"]mod retiring;
#[cfg(feature = "testkit")]
pub use retiring::Fem2dSnapshotRetiring;
pub use identity_index::{FemIdentityIndex,FemIdentityKind,FemIdentitySource};
//#region 🔖️Snapshot
/// 📸️ Persisted fem2d document snapshot (persistent fields of the artifact).
#[derive(Clone, Debug, PartialEq, ToValue, ArtifactSchema, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[artifact_schema(id = "s.fem.fem2d")]
pub struct Fem2dSnapshot {
    #[state(artifact)]
    pub nodes: semio_framework_value::shared_issuance::SealedShared<semio_framework_value_persistent::list::persistent::PersistentList<semio_s_fem_node::planar::FemNode>>,
    #[state(artifact)]
    pub elements: Vec<FemElement>,
    #[state(artifact)]
    pub regions: Vec<FemRegion>,
    #[state(artifact)]
    pub materials: semio_framework_value::shared_issuance::SealedShared<semio_framework_value_persistent::list::persistent::PersistentList<semio_s_fem_material::planar::FemMaterial>>,
    #[state(artifact)]
    pub sections: Vec<FemSection>,
    #[state(artifact)]
    pub supports: Vec<FemSupport>,
    #[state(artifact)]
    pub load_cases: Vec<FemLoadCase>,
    #[state(artifact)]
    pub combinations: Vec<FemCombination>,
    #[state(artifact)]
    pub analysis: FemAnalysisSettings,
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub mesh: Option<FemMeshSettings>,
}

/// 🔏️ Digest of everything a solve depends on: every entity and the physics analysis settings; display-only settings such as the deformation scale are left out, so an equal digest means the current results still hold.
impl Fem2dSnapshot {
    pub fn physics_fingerprint(&self) -> u64 {
        let Self { nodes, elements, regions, materials, sections, supports, load_cases, combinations, analysis, mesh } = self;
        let mut hasher = crate::standards::v1::subsets::any::schema::structure::PhysicsHasher::default();
        nodes.iter().for_each(|row| { hasher.debug(row); });
        materials.iter().for_each(|row| { hasher.debug(row); });
        hasher.debug(elements).debug(regions).debug(sections).debug(supports).debug(load_cases).debug(combinations).analysis(analysis);
        hasher.debug(&mesh.clone().unwrap_or_default());
        hasher.finish()
    }

    /// 🚫️ Whether the document holds what only the cold analysis solves: line or spring supports, edge, point, thermal or prescribed loads, mesh controls or solver settings. The live session refuses such a document.
    pub fn requires_cold_analysis(&self) -> bool {
        use crate::standards::v1::subsets::any::schema::structure::{FemLoad, FemMeshSettings};
        let analysis = &self.analysis;
        self.mesh.as_ref().is_some_and(|mesh| *mesh != FemMeshSettings::default())
            || *analysis != FemAnalysisSettings { modal_count: analysis.modal_count, buckling_count: analysis.buckling_count, deformation_scale: analysis.deformation_scale, ..Default::default() }
            || self.supports.iter().any(|support| !support.spring.is_zero() || !support.edge.is_none())
            || self.load_cases.iter().flat_map(|case| case.loads.iter()).any(|load| !matches!(load, FemLoad::Nodal { .. } | FemLoad::MemberUdl { .. } | FemLoad::Area { .. }))
    }
}

#[path = "🪪️identity/🦀️.rs"]
mod interaction_identity;

impl Fem2dSnapshot {
    /// 🛂️ Checks borrowed native record identities before any typed snapshot owner is constructed.
    pub fn validate_interaction_record(record: &semio_framework_dsl_record::RecordValue, control: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>) -> Result<(), semio_framework_value::ValueError> {
        interaction_identity::validate(record, control)
    }

    /// 🪪️ Admits bounded entity addresses and uniqueness inside each semantic owner namespace.
    pub fn validate_interaction_identities(&self) -> Result<(), semio_framework_value::ValueError> {
        let invalid = || semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "FEM2d identity is empty, repeated in its namespace, or exceeds shared scoped identity bounds");
        let rows = self.nodes.iter().map(|row| ("node", row.id.as_str()))
            .chain(self.elements.iter().map(|row| ("element", crate::standards::v1::subsets::any::schema::structure::element_id(row))))
            .chain(self.regions.iter().map(|row| ("region", row.id.as_str())))
            .chain(self.materials.iter().map(|row| ("material", row.id.as_str())))
            .chain(self.sections.iter().map(|row| ("section", row.id.as_str())))
            .chain(self.supports.iter().map(|row| ("support", row.id.as_str())))
            .chain(self.load_cases.iter().map(|row| ("loadCase", row.id.as_str())))
            .chain(self.combinations.iter().map(|row| ("combination", row.id.as_str())));
        let mut seen = std::collections::HashSet::new();
        for (kind, id) in rows {
            protocol::wire::validate_scoped_identity_segments(&[kind, id]).map_err(|_| invalid())?;
            if !seen.insert((kind, id)) { return Err(invalid()); }
        }
        let mut loads = std::collections::HashSet::new();
        for case in &self.load_cases {
            for load in &case.loads {
                let id = crate::standards::v1::subsets::any::schema::structure::load_id(load);
                protocol::wire::validate_scoped_identity_segments(&["load", &case.id, id]).map_err(|_| invalid())?;
                if !loads.insert((case.id.as_str(), id)) { return Err(invalid()); }
            }
        }
        Ok(())
    }
}
//#region 🔖️HandcraftedArtifactCodecs



//#endregion 🔖️HandcraftedArtifactCodecs
//#endregion 🔖️Snapshot

//#region 🌉️IdentityBridge

//#endregion 🌉️IdentityBridge

//#region 🔁️Re-exports
/// 🔁️ Entities this module's schema exports and its crate declares elsewhere.
pub use crate::standards::v1::subsets::any::schema::structure::FemAnalysisSettings;
//#endregion 🔁️Re-exports
