//! 📑️ The compliance report of a norm artifact as an inference: the same ordered fold of check units the editor shows, cancellable between units.

use crate::{incremental_evaluation::evaluate_units_checkpointed, CheckReport, IncrementalNormFamily, NormFamily};
use semio_framework_schema_registry::{ArtifactInferenceDescriptor, FacetLeaves};
use semio_framework_value::{DslValue, FromValue, ToValue, ValueError};
use std::marker::PhantomData;

/// 🪪️ A norm family whose report is readable by its inference id.
pub trait NormReportFamily: IncrementalNormFamily {
    const REPORT_INFERENCE_ID: &'static str;
}

/// 📑️ The inferred report of family `F`, encoded as the report itself.
pub struct NormReport<F> {
    pub report: CheckReport,
    family: PhantomData<fn() -> F>,
}

impl<F> NormReport<F> {
    pub fn new(report: CheckReport) -> Self {
        Self { report, family: PhantomData }
    }
}

impl<F> Clone for NormReport<F> {
    fn clone(&self) -> Self {
        Self::new(self.report.clone())
    }
}

impl<F> Default for NormReport<F> {
    fn default() -> Self {
        Self::new(CheckReport::default())
    }
}

impl<F> ToValue for NormReport<F> {
    fn to_value(&self) -> DslValue {
        self.report.to_value()
    }
}

impl<F> FromValue for NormReport<F> {
    fn from_value(value: DslValue) -> Result<Self, ValueError> {
        CheckReport::from_value(value).map(Self::new)
    }
}

impl<F: NormReportFamily> protocol::Inference<<F as NormFamily>::Document> for NormReport<F> {
    fn infer(document: &<F as NormFamily>::Document) -> Result<Self, ValueError> {
        Self::infer_checkpointed(document, &mut || Ok(()))
    }

    fn infer_checkpointed(document: &<F as NormFamily>::Document, checkpoint: &mut dyn FnMut() -> Result<(), ValueError>) -> Result<Self, ValueError> {
        evaluate_units_checkpointed::<F, ValueError>(document, checkpoint).map(Self::new)
    }
}

impl<F: NormReportFamily> protocol::InferenceSpec<<F as NormFamily>::Document> for NormReport<F> {
    fn inference_schema_id() -> &'static str {
        F::REPORT_INFERENCE_ID
    }

    fn schema_version() -> u32 {
        1
    }

    fn fields() -> &'static [protocol::InferenceFieldSpec] {
        &[]
    }
}

/// 💡️ The catalog row of the report of family `F`; its schema is the shared check report schema.
pub fn norm_report_descriptor<F: NormReportFamily>() -> ArtifactInferenceDescriptor {
    ArtifactInferenceDescriptor {
        id: F::REPORT_INFERENCE_ID,
        inference: FacetLeaves {
            rust: include_str!("../../✅️check-results/🦀️.rs"),
            typescript: include_str!("../../🧬️schema/🟦️.ts"),
            graphql: include_str!("../../🧬️schema/🔗️.graphql"),
            json_schema: include_str!("../../🧬️schema/🔣️.json"),
            proto: include_str!("../../🧬️schema/🛰️.proto"),
        },
    }
}
