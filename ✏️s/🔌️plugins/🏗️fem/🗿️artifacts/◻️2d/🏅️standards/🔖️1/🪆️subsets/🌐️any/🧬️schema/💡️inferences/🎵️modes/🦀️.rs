//! 🎵️ The natural vibration and linear buckling modes of a fem2d document, solved by the engine the results window uses.

use semio_framework_value::{FromValue, ToValue, ValueError, ValueRefusalKind};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_fem_2d_engine::fem2d_engine::modal_buckling::{fem2d_buckling_modes, fem2d_modal_modes};
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot;
use semio_s_fem_model::{BucklingCaseModes, BucklingMode, NodeDisplacement, VibrationMode};

/// 🪪️ The inference id.
pub const FEM2D_MODES_INFERENCE_ID: &str = "s.fem.fem2d.modes";

/// 🎵️ The lowest vibration modes of the structure and the lowest buckling modes of every load case.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct Fem2dModesInference {
    pub modal: Vec<VibrationMode>,
    pub buckling: Vec<BucklingCaseModes>,
}

impl protocol::Inference<Fem2dSnapshot> for Fem2dModesInference {
    fn infer(snapshot: &Fem2dSnapshot) -> Result<Self, ValueError> {
        Self::infer_checkpointed(snapshot, &mut || Ok(()))
    }

    fn infer_checkpointed(snapshot: &Fem2dSnapshot, checkpoint: &mut dyn FnMut() -> Result<(), ValueError>) -> Result<Self, ValueError> {
        checkpoint()?;
        let modal = if snapshot.analysis.modal_count == 0 {
            Vec::new()
        } else {
            fem2d_modal_modes(snapshot).map_err(|error| ValueError::new(ValueRefusalKind::InvalidValue, error.to_string()))?.into_iter().map(|(frequency_hz, values)| VibrationMode { frequency_hz, displacements: NodeDisplacement::ordered(values) }).collect()
        };
        let mut buckling = Vec::new();
        for case in snapshot.load_cases.iter().filter(|_| snapshot.analysis.buckling_count > 0) {
            checkpoint()?;
            let (modes, error) = match fem2d_buckling_modes(snapshot, &case.id) {
                Ok(modes) => (modes.into_iter().map(|(factor, values)| BucklingMode { factor, displacements: NodeDisplacement::ordered(values) }).collect(), None),
                Err(error) => (Vec::new(), Some(error.to_string())),
            };
            buckling.push(BucklingCaseModes { source_id: case.id.clone(), modes, error });
        }
        Ok(Self { modal, buckling })
    }
}

impl protocol::InferenceSpec<Fem2dSnapshot> for Fem2dModesInference {
    fn inference_schema_id() -> &'static str {
        FEM2D_MODES_INFERENCE_ID
    }

    fn schema_version() -> u32 {
        1
    }

    fn fields() -> &'static [protocol::InferenceFieldSpec] {
        &[]
    }
}

/// 💡️ The catalog row over the shared modes leaves.
pub fn fem2d_modes_inference_descriptor() -> ::semio_framework_schema_registry::ArtifactInferenceDescriptor {
    ::semio_framework_schema_registry::ArtifactInferenceDescriptor {
        id: FEM2D_MODES_INFERENCE_ID,
        inference: ::semio_framework_schema_registry::FacetLeaves {
            rust: include_str!("🦀️.rs"),
            typescript: include_str!("../../../../../../../../../../../🔨️modules/🏗️fem/⚙️engine/🏗️model/💡️inferences/🎵️modes/🟦️.ts"),
            graphql: include_str!("../../../../../../../../../../../🔨️modules/🏗️fem/⚙️engine/🏗️model/💡️inferences/🎵️modes/🔗️.graphql"),
            json_schema: include_str!("../../../../../../../../../../../🔨️modules/🏗️fem/⚙️engine/🏗️model/💡️inferences/🎵️modes/🔣️.json"),
            proto: include_str!("../../../../../../../../../../../🔨️modules/🏗️fem/⚙️engine/🏗️model/💡️inferences/🎵️modes/🛰️.proto"),
        },
    }
}
