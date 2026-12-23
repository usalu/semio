//! 🏭️ Factory and inferred fields of the WFC 3D inference: the job factory, the descriptor, the solve entry points and the inferred solve, contradiction and entropy fields. See [`super`].

use super::*;

pub struct Wfc3dInferenceJobFactory {
    keys: [semio_framework::ToolFactoryKey; 1],
}

impl Default for Wfc3dInferenceJobFactory {
    fn default() -> Self {
        Self { keys: [semio_framework::ToolFactoryKey::new(WFC3D_INFERENCE_JOB_KIND, WFC3D_INFERENCE_TOOL_ID)] }
    }
}

impl semio_framework::ToolJobFactory for Wfc3dInferenceJobFactory {
    type Payload = Wfc3dInferenceRequest;
    type Job = Wfc3dInferenceJob;

    fn keys(&self) -> &[semio_framework::ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        WFC3D_INFERENCE_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> semio_framework::InteractiveJobClassification {
        semio_framework::InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> semio_framework::ToolExecutionContract {
        semio_framework::ToolExecutionContract::resumable(16 << 20, MAX_WFC3D_TILES + MAX_WFC3D_SLOTS + MAX_WFC3D_RULES + MAX_WFC3D_EDGES, 4_096, MAX_WFC3D_OUTPUT_BYTES, 7_500, 1, 1)
    }

    semio_plugin::retained_command::typed_tool_job_factory_admission!(|operation, payload| Wfc3dInferenceJob::new(operation, payload));
}

/// 💡️ Descriptor for the `s.wfc.wfc3d.solve` inference — five handcrafted facet leaves.
pub fn wfc3d_artifact_inference_descriptor() -> ::semio_framework_schema_registry::ArtifactInferenceDescriptor {
    ::semio_framework_schema_registry::ArtifactInferenceDescriptor {
        id: "s.wfc.wfc3d.solve",
        inference: ::semio_framework_schema_registry::FacetLeaves {
            rust: include_str!("../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🦀️.rs"),
            typescript: include_str!("../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🟦️.ts"),
            graphql: include_str!("../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🔗️.graphql"),
            json_schema: include_str!("../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🔣️.json"),
            proto: include_str!("../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🛰️.proto"),
        },
    }
}

pub fn register_wfc3d_inference_factory(bus: &semio_framework::ActionBus) -> Result<(), semio_framework::ToolRegistrationError> {
    bus.register_once(Wfc3dInferenceJobFactory::default())
}

/// 🏁 Explicit headless adapter over the same complete parent job used by the public factory.
#[cfg(any(test, feature = "testkit"))]
pub fn solve_with_job(snapshot: &Wfc3dSnapshot) -> Result<Wfc3dInferenceCommit, semio_s_plugin_wfc_engine::job::HeadlessFailure<Wfc3dInferenceJob, Wfc3dInferenceCommit>> {
    solve_with_clock(snapshot, semio_framework_job::default_now_us)
}

/// 🧮️ The same headless adapter driven by an injected clock, so correctness laws run on
/// [`semio_framework_job::logical_now_us`] and never on a descheduled thread's wall clock.
#[cfg(any(test, feature = "testkit"))]
pub fn solve_with_clock(snapshot: &Wfc3dSnapshot, now_us: fn() -> Option<u64>) -> Result<Wfc3dInferenceCommit, semio_s_plugin_wfc_engine::job::HeadlessFailure<Wfc3dInferenceJob, Wfc3dInferenceCommit>> {
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(1), snapshot.seed);
    let budget = Wfc3dHeadlessBudget::of(snapshot.slots.len(), snapshot.tiles.len());
    let mut job = Wfc3dInferenceJob::new(operation, Wfc3dInferenceRequest { snapshot: Some(snapshot.clone()), checkpoint: None }).map_err(semio_s_plugin_wfc_engine::job::HeadlessFailure::rejected)?;
    job.without_intermediate_results();
    engine::job::run_headless_supervised(
        job,
        operation,
        now_us,
        engine::job::HeadlessSite { site: "wfc3d.inference.headless", label: "wfc3d-inference-headless", stage: semio_framework_job::InteractiveStage::UserVisibleSimStep, fuel_per_step: HEADLESS_FUEL_PER_STEP, step_budget_us: HEADLESS_STEP_BUDGET_US,
            retained_stock: semio_framework_job::RetainedCloneGrant { maximum_items: budget.items, maximum_copy_bytes: budget.bytes, maximum_capacity_bytes: budget.bytes, maximum_release_bytes: budget.bytes, maximum_depth: 256 },
            lifetime_fuel: budget.fuel, lifetime_budget_us: budget.microseconds,
        },
        |_job| None,
        |_job, outcome| {
            let output = match outcome {
                semio_s_plugin_wfc_engine::job::HeadlessOutcome::Complete(bytes) => bytes,
                semio_s_plugin_wfc_engine::job::HeadlessOutcome::Fault(bytes) => return Err(String::from_utf8_lossy(bytes).into_owned()),
                semio_s_plugin_wfc_engine::job::HeadlessOutcome::Cancelled => return Err("wfc3d-inference-cancelled".into()),
            };
            std::str::from_utf8(output)
                .map_err(|error| format!("wfc3d-invalid-commit:{error}"))
                .and_then(|text| crate::standards::v1::subsets::any::io::text::inferences::decode_inference_value::<Wfc3dInferenceCommit>(text).map_err(|error| format!("wfc3d-invalid-commit:{error}")))
        },
    )
}





impl store::InferredField<Wfc3dSnapshot> for Wfc3dEntropy {
    type Dependency = Vec<u8>;
    type Key = String;
    type Value = f64;

    const FIELD_ID: &'static str = "s.wfc.wfc3d.inference.entropy";
    const SCHEMA_VERSION: u32 = 1;

    fn reads() -> &'static [&'static str] {
        &["slots", "tiles"]
    }
    fn plan(snapshot: &Wfc3dSnapshot) -> Vec<store::InferenceStep<Self::Key>> {
        snapshot.slots.iter().map(|slot| store::InferenceStep { key: slot.id.clone(), parents: Vec::new() }).collect()
    }
    fn dep_input(snapshot: &Wfc3dSnapshot, key: &Self::Key, _parents: &[Self::Key]) -> Vec<u8> {
        let mut bytes = Vec::new();
        let slot = snapshot.slots.iter().find(|slot| &slot.id == key);
        bytes.extend_from_slice(slot.and_then(|slot| slot.pinned_tile_id.as_deref()).unwrap_or_default().as_bytes());
        bytes.push(0);
        for restricted in slot.into_iter().flat_map(|slot| &slot.restricted_tile_ids) {
            bytes.extend_from_slice(restricted.as_bytes());
            bytes.push(1);
        }
        bytes.push(0);
        for tile in &snapshot.tiles {
            bytes.extend_from_slice(tile.id.as_bytes());
            bytes.push(0);
            bytes.extend_from_slice(&tile.weight.to_le_bytes());
        }
        bytes
    }
    fn compute(snapshot: &Wfc3dSnapshot, key: &Self::Key, _parents: &[Self::Value]) -> Self::Value {
        let slot = snapshot.slots.iter().find(|slot| &slot.id == key);
        if slot.is_some_and(|slot| slot.pinned_tile_id.is_some()) {
            return 0.0;
        }
        shannon_entropy_over_tiles(snapshot, slot.map(|slot| slot.restricted_tile_ids.as_slice()).unwrap_or_default())
    }
}
