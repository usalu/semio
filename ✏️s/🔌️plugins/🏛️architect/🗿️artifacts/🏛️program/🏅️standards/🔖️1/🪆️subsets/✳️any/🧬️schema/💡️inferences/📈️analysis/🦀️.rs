//! 📈️ Every analysis the analysis command of the editor can run, over one program.

use super::{run_analysis, AnalysisResult};
use crate::standards::v1::subsets::any::schema::registers::AnalysisKind;
use crate::standards::v1::subsets::any::schema::snapshot::ProgramSnapshot;
use semio_framework_value::ValueError;

/// 🪪️ The inference id.
pub const PROGRAM_ANALYSIS_INFERENCE_ID: &str = "s.architect.program.analysis";

const KINDS: [AnalysisKind; 20] = [
    AnalysisKind::Gap,
    AnalysisKind::Conflict,
    AnalysisKind::Dependency,
    AnalysisKind::Capacity,
    AnalysisKind::Demand,
    AnalysisKind::Utilization,
    AnalysisKind::Workflow,
    AnalysisKind::Risk,
    AnalysisKind::Cost,
    AnalysisKind::Scenario,
    AnalysisKind::Sensitivity,
    AnalysisKind::Impact,
    AnalysisKind::Trend,
    AnalysisKind::RequirementComparison,
    AnalysisKind::RequirementClustering,
    AnalysisKind::RequirementFiltering,
    AnalysisKind::RequirementSorting,
    AnalysisKind::RequirementScoring,
    AnalysisKind::RequirementWeighting,
    AnalysisKind::RelationshipAnalysis,
];

/// 📈️ One result per analysis kind, in declaration order.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue)]
#[value(rename_all = "camelCase")]
pub struct ProgramAnalysisInference {
    pub analyses: Vec<AnalysisResult>,
}

impl protocol::Inference<ProgramSnapshot> for ProgramAnalysisInference {
    fn infer(snapshot: &ProgramSnapshot) -> Result<Self, ValueError> {
        Self::infer_checkpointed(snapshot, &mut || Ok(()))
    }

    fn infer_checkpointed(snapshot: &ProgramSnapshot, checkpoint: &mut dyn FnMut() -> Result<(), ValueError>) -> Result<Self, ValueError> {
        let analyses = KINDS
            .iter()
            .map(|kind| {
                checkpoint()?;
                Ok(run_analysis(snapshot, *kind))
            })
            .collect::<Result<Vec<_>, ValueError>>()?;
        Ok(Self { analyses })
    }
}

impl protocol::InferenceSpec<ProgramSnapshot> for ProgramAnalysisInference {
    fn inference_schema_id() -> &'static str {
        PROGRAM_ANALYSIS_INFERENCE_ID
    }

    fn schema_version() -> u32 {
        1
    }

    fn fields() -> &'static [protocol::InferenceFieldSpec] {
        &[]
    }
}

/// 💡️ The catalog row of the analysis inference.
pub fn program_analysis_inference_descriptor() -> semio_framework_schema_registry::ArtifactInferenceDescriptor {
    semio_framework_schema_registry::ArtifactInferenceDescriptor {
        id: PROGRAM_ANALYSIS_INFERENCE_ID,
        inference: semio_framework_schema_registry::FacetLeaves { rust: include_str!("🦀️.rs"), typescript: include_str!("🟦️.ts"), graphql: include_str!("🔗️.graphql"), json_schema: include_str!("🔣️.json"), proto: include_str!("🛰️.proto") },
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
