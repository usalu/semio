//! 🧪️ The fixture law of [`super::snapshot_inference_service`] over a minimal artifact of counted rows; a row `0` cancels the running operation.

use super::*;
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress};
use semio_framework_value::{DslValue, FromValue, ToValue};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_os_kernel::os_store::{PackDecodeOptions, PackEncodeOptions, PackError};
use std::cell::{Cell, RefCell};

thread_local! {
    static CANCEL: RefCell<Option<semio_framework_job::CancelToken>> = const { RefCell::new(None) };
    static VISITED: Cell<u64> = const { Cell::new(0) };
}

#[derive(Clone, Default, ToValue, FromValue)]
struct Sheet {
    rows: Vec<u64>,
    parts: Vec<String>,
}

impl ArtifactCompositionFields for Sheet {
    fn visit_child_refs<'a, V: ChildRefVisitor<'a>>(&'a self, visitor: &mut V) -> Result<(), V::Error> {
        for part in &self.parts {
            visitor.child("part", ChildRefFields { child_id: part, artifact_id: part, artifact_kind: "s.tally.sheet", standard: "1", subset: "any" })?;
        }
        Ok(())
    }
    fn child_slots() -> &'static [semio_framework_schema_composition::ChildSlotSpec] {
        &[]
    }
    fn link_slots() -> &'static [semio_framework_schema_composition::LinkSlotSpec] {
        &[]
    }
}

impl ArtifactPack for Sheet {
    fn encode_pack_with(&self, options: &PackEncodeOptions) -> Result<Vec<u8>, PackError> {
        <DslValue as ArtifactPack>::encode_pack_with(&self.to_value(), options)
    }
    fn decode_pack_with(bytes: &[u8], options: &PackDecodeOptions) -> Result<Self, PackError> {
        Self::from_value(<DslValue as ArtifactPack>::decode_pack_with(bytes, options)?).map_err(PackError::from)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &PackDecodeOptions) -> Result<Self, PackError> {
        Self::from_value(<DslValue as ArtifactPack>::decode_pack_from_source(source, options)?).map_err(PackError::from)
    }
}

#[derive(Clone, Default, ToValue, FromValue)]
struct Totals {
    count: u64,
    sum: u64,
}

impl protocol::Inference<Sheet> for Totals {
    fn infer(snapshot: &Sheet) -> Result<Self, ValueError> {
        Self::infer_checkpointed(snapshot, &mut || Ok(()))
    }
    fn infer_checkpointed(snapshot: &Sheet, checkpoint: &mut dyn FnMut() -> Result<(), ValueError>) -> Result<Self, ValueError> {
        let mut totals = Self::default();
        for row in &snapshot.rows {
            checkpoint()?;
            VISITED.set(VISITED.get() + 1);
            if *row == 0 {
                CANCEL.with_borrow(|token| token.as_ref().expect("armed cancel token").cancel_now());
            }
            totals.count += 1;
            totals.sum += row;
        }
        Ok(totals)
    }
}

impl protocol::InferenceSpec<Sheet> for Totals {
    fn inference_schema_id() -> &'static str {
        "s.tally.sheet.inference"
    }
    fn schema_version() -> u32 {
        3
    }
    fn fields() -> &'static [protocol::InferenceFieldSpec] {
        &[]
    }
    fn infer_composed(snapshot: &Sheet, children: &dyn protocol::InferenceChildren, checkpoint: &mut dyn FnMut() -> Result<(), ValueError>) -> Result<Self, ValueError> {
        let mut totals = <Self as protocol::Inference<Sheet>>::infer_checkpointed(snapshot, checkpoint)?;
        for part in &snapshot.parts {
            let child: Sheet = protocol::inference_child(children, "part", part)?;
            for nested in &child.parts {
                protocol::inference_child::<Sheet>(children, "part", nested)?;
            }
            let part = <Self as protocol::Inference<Sheet>>::infer_checkpointed(&child, checkpoint)?;
            totals.count += part.count;
            totals.sum += part.sum;
        }
        Ok(totals)
    }
}

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../🧫️fixtures/🔣️.json")).expect("fixture")
}

fn service() -> ArtifactInferenceService {
    let descriptor = ArtifactInferenceDescriptor {
        id: "s.tally.sheet.inference",
        inference: semio_framework_schema_registry::FacetLeaves { rust: "", typescript: "", graphql: "", json_schema: "{}", proto: "" },
    };
    snapshot_inference_service::<Totals, Sheet>("s.tally.sheet", &descriptor)
}

#[test]
fn metadata_comes_from_the_declaration() {
    let metadata = service().metadata();
    assert_eq!((metadata.owner, metadata.artifact_kind, metadata.artifact_schema, metadata.inference_schema), ("tally", "s.tally.sheet", "s.tally.sheet", "s.tally.sheet.inference"));
    assert_eq!((metadata.inference_schema_version, metadata.algorithm_version), (3, 3));
    assert_eq!(metadata.payload.expect("pack-bound payload").output_schema, "{}");
}

#[test]
fn every_fixture_case_executes_as_declared() {
    for case in fixture()["cases"].as_array().expect("cases") {
        let name = case["name"].as_str().expect("name");
        let pack = Sheet { rows: numbers(&case["rows"]), parts: names(&case["parts"]) }.encode_pack();
        let dependencies: Vec<(String, Vec<u8>)> = case["children"].as_object().into_iter().flatten().map(|(child, rows)| (super::super::inference_child_dependency("part", child), Sheet { rows: numbers(rows), parts: names(&case["nestedParts"]) }.encode_pack())).collect();
        let budgets = budgets_with(case["workUnits"].as_u64().expect("work units"));
        let grant = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 24, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 24, maximum_depth: 64 };
        let request = ArtifactInferenceExecutionRequest {
            operation: 1,
            generation: 1,
            cancelled: case["cancelled"].as_bool().unwrap_or(false),
            policy: &[],
            budgets: &budgets,
            retained: grant,
            cancellation_id: "fixture",
            previous_state: None,
            requested_cache_mode: WireArtifactInferenceCacheMode::Cold,
            canonical_payload: &pack,
            dependencies: &dependencies,
        };
        let token = semio_framework_job::root_cancel_token();
        CANCEL.set(Some(token.clone()));
        VISITED.set(0);
        let mut sequence = 0;
        let mut progress = RetainedCloneProgress::default();
        let mut cx = semio_framework_job::StepContext::new(semio_framework_job::OperationId(1), semio_framework_job::Generation(1), semio_framework_job::StepBudget::new(1_000_000, u64::MAX, grant), token, || Some(0), &mut sequence, &mut progress);
        match (service().infer(&request, &mut cx), case["refusal"].as_str()) {
            (Ok(step), None) => {
                let execution = step.execution.expect("execution");
                assert!(execution.complete && step.terminal, "{name}");
                let value = semio_os_kernel::pack_rt::decode_wire_value(&execution.canonical_payload.expect("payload")).expect("wire value");
                let totals = Totals::from_value(value).expect("totals");
                assert_eq!((totals.count, totals.sum), (case["expected"]["count"].as_u64().unwrap(), case["expected"]["sum"].as_u64().unwrap()), "{name}");
            }
            (Err(error), Some(code)) => {
                assert_eq!(error.code, code, "{name}");
                assert_eq!(VISITED.get(), case["visitedRows"].as_u64().unwrap(), "{name}");
            }
            (outcome, expected) => panic!("{name}: {:?} instead of {expected:?}", outcome.map(|_| "a result").map_err(|error| error.code)),
        }
    }
}

fn numbers(value: &serde_json::Value) -> Vec<u64> {
    value.as_array().expect("rows").iter().map(|row| row.as_u64().expect("row")).collect()
}

fn names(value: &serde_json::Value) -> Vec<String> {
    value.as_array().into_iter().flatten().map(|name| name.as_str().expect("name").to_string()).collect()
}

fn budgets_with(work_units: u64) -> super::super::WireArtifactInferenceBudget {
    super::super::WireArtifactInferenceBudget { allocation_bytes: 1 << 20, work_units, recursion_depth: 16 }
}
