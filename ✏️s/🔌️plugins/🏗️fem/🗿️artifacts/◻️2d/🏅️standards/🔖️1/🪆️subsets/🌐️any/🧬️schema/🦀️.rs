//! 🧬️ Fem2d artifact schema — every field of the artifact with its state class.

use ::semio_framework_schema::ArtifactSchema;
use semio_framework_value_derive::FromValue;
use semio_framework_value_derive::ToValue;
//#region 🔖️StdioKinds
/// 📥️ The stdio artifacts a 2D model is read from.
pub const FEM2D_IMPORT_STDIO_KINDS: &[&str] = &["stdio.csv", "stdio.dxf", "stdio.json", "stdio.txt", "stdio.xlsx"];
/// 📤️ The stdio artifacts a 2D model is written to.
pub const FEM2D_EXPORT_STDIO_KINDS: &[&str] = &["stdio.csv", "stdio.dwg", "stdio.dxf", "stdio.json", "stdio.obj", "stdio.pdf", "stdio.png", "stdio.stl", "stdio.svg", "stdio.txt", "stdio.xlsx"];
//#endregion 🔖️StdioKinds

//#region 🔖️Artifact
/// 🧬️ fem2d document artifact state.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, ArtifactSchema, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[artifact_schema(id = "s.fem.fem2d")]
#[derive(Default)]
pub struct Fem2dArtifact {
    #[state(artifact)]
    pub nodes: Vec<FemNodeValue>,
    #[state(artifact)]
    #[dsl(statements, block)]
    pub elements: Vec<FemElement>,
    #[state(artifact)]
    pub regions: Vec<FemRegion>,
    #[state(artifact)]
    pub materials: Vec<FemMaterialValue>,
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
    #[dsl(block)]
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub mesh: Option<FemMeshSettings>,
}
//#endregion 🔖️Artifact

//#region 🔖️Conversions


impl Fem2dArtifact {
    /// 📸️ Persisted subset.
    pub fn to_reference_snapshot(&self) -> crate::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshotValue {
        crate::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshotValue {
            nodes: self.nodes.clone(),
            elements: self.elements.clone(),
            regions: self.regions.clone(),
            materials: self.materials.clone(),
            sections: self.sections.clone(),
            supports: self.supports.clone(),
            load_cases: self.load_cases.clone(),
            combinations: self.combinations.clone(),
            analysis: self.analysis.clone(),
            mesh: self.mesh.clone(),
        }
    }

    /// 🧬️ Builds a full artifact from a snapshot, preserving the authored document fields.
    pub fn from_reference_snapshot(snapshot: crate::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshotValue) -> Self {
        Self {
            nodes: snapshot.nodes,
            elements: snapshot.elements,
            regions: snapshot.regions,
            materials: snapshot.materials,
            sections: snapshot.sections,
            supports: snapshot.supports,
            load_cases: snapshot.load_cases,
            combinations: snapshot.combinations,
            analysis: snapshot.analysis,
            mesh: snapshot.mesh,

        }
    }

    /// 🔄 Writes persistent fields from a snapshot into this artifact.
    pub fn set_reference_snapshot(&mut self, snapshot: crate::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshotValue) {
        self.nodes = snapshot.nodes;
        self.elements = snapshot.elements;
        self.regions = snapshot.regions;
        self.materials = snapshot.materials;
        self.sections = snapshot.sections;
        self.supports = snapshot.supports;
        self.load_cases = snapshot.load_cases;
        self.combinations = snapshot.combinations;
        self.analysis = snapshot.analysis;
        self.mesh = snapshot.mesh;
    }
}
//#endregion 🔖️Conversions

//#region 🏗️DerivedConstruction

//#endregion 🏗️DerivedConstruction

//#region 🌱️DerivedEmpty



//#endregion 🌱️DerivedEmpty

//#region 🧐️DerivedAnalysis

//#endregion 🧐️DerivedAnalysis

//#region 🧬️DerivedArtifactFacets

//#endregion 🧬️DerivedArtifactFacets

//#region 🔁️Re-exports
pub use crate::standards::v1::subsets::any::schema::structure::FemAnalysisSettings;
/// 🔁️ Entities this module's schema exports and its crate declares elsewhere.
pub use crate::standards::v1::subsets::any::schema::structure::FemCombination;
pub use crate::standards::v1::subsets::any::schema::structure::FemElement;
pub use crate::standards::v1::subsets::any::schema::structure::FemLoadCase;
pub use crate::standards::v1::subsets::any::schema::structure::FemMeshSettings;
pub use semio_s_fem_material::planar::FemMaterialValue;
pub use semio_s_fem_node::planar::FemNodeValue;
pub use crate::standards::v1::subsets::any::schema::structure::FemRegion;
pub use crate::standards::v1::subsets::any::schema::structure::FemSection;
pub use crate::standards::v1::subsets::any::schema::structure::FemSupport;
//#endregion 🔁️Re-exports
