//! 📊️ The linear statics of a fem2d document: the displacements, reactions and element forces the results window of the editor shows, solved by the same engine.

use semio_framework_value::{FromValue, ToValue, ValueError, ValueRefusalKind};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot;
use semio_s_fem_model::StaticCaseReport;

/// 🪪️ The inference id.
pub const FEM2D_STATICS_INFERENCE_ID: &str = "s.fem.fem2d.statics";

/// 📊️ Every load case and combination of the document, solved.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct Fem2dStaticsInference {
    pub cases: Vec<StaticCaseReport>,
}

impl protocol::Inference<Fem2dSnapshot> for Fem2dStaticsInference {
    fn infer(snapshot: &Fem2dSnapshot) -> Result<Self, ValueError> {
        Self::infer_checkpointed(snapshot, &mut || Ok(()))
    }

    fn infer_checkpointed(snapshot: &Fem2dSnapshot, checkpoint: &mut dyn FnMut() -> Result<(), ValueError>) -> Result<Self, ValueError> {
        checkpoint()?;
        if snapshot.load_cases.is_empty() && snapshot.combinations.is_empty() {
            return Ok(Self::default());
        }
        let results = semio_s_artifact_fem_2d_engine::fem2d_engine::fem2d_solve_all(snapshot).map_err(|error| ValueError::new(ValueRefusalKind::InvalidValue, error.to_string()))?;
        checkpoint()?;
        Ok(Self { cases: StaticCaseReport::ordered(results) })
    }
}

impl protocol::InferenceSpec<Fem2dSnapshot> for Fem2dStaticsInference {
    fn inference_schema_id() -> &'static str {
        FEM2D_STATICS_INFERENCE_ID
    }

    fn schema_version() -> u32 {
        1
    }

    fn fields() -> &'static [protocol::InferenceFieldSpec] {
        &[]
    }
}

/// 💡️ The catalog row over the shared statics leaves.
pub fn fem2d_statics_inference_descriptor() -> ::semio_framework_schema_registry::ArtifactInferenceDescriptor {
    ::semio_framework_schema_registry::ArtifactInferenceDescriptor {
        id: FEM2D_STATICS_INFERENCE_ID,
        inference: ::semio_framework_schema_registry::FacetLeaves {
            rust: include_str!("../../../../../../../../../../../🔨️modules/🏗️fem/⚙️engine/🏗️model/💡️inferences/📊️statics/../../🦀️.rs"),
            typescript: include_str!("../../../../../../../../../../../🔨️modules/🏗️fem/⚙️engine/🏗️model/💡️inferences/📊️statics/🟦️.ts"),
            graphql: include_str!("../../../../../../../../../../../🔨️modules/🏗️fem/⚙️engine/🏗️model/💡️inferences/📊️statics/🔗️.graphql"),
            json_schema: include_str!("../../../../../../../../../../../🔨️modules/🏗️fem/⚙️engine/🏗️model/💡️inferences/📊️statics/🔣️.json"),
            proto: include_str!("../../../../../../../../../../../🔨️modules/🏗️fem/⚙️engine/🏗️model/💡️inferences/📊️statics/🛰️.proto"),
        },
    }
}
