//! ✏️ Schema-erased, typed snapshot editing shared by every stdio artifact editor.

#[cfg(test)]
use semio_framework_value_testing_allocator as _;

use semio_os_kernel as kernel;
use semio_framework_value_derive as value_derive;
use semio_s_artifact_stdio_contract_window_kit::load_example_effect;
use pack::snapshot::ArtifactDsl;
use kernel::{Mutation, MutationDiff, OpBinary};
use semio_framework_value::{DslValue, FromValue, ToValue};
use semio_plugin::retained_command::{ArtifactCommandWork, ArtifactRetainedCommandInputs, ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload, ArtifactRetainedWorkCapacity, BoundedArtifactCommandWork};
use semio_plugin::ActionArgDef;
use semio_plugin::ActionDefinition;
use semio_plugin::ActionKind;
use semio_plugin::Fault;
use semio_plugin::FaultCode;
use semio_plugin::FaultOrigin;
use {semio_plugin::AppOperationContext,semio_plugin::ArtifactBoundedFirstStepProof,semio_plugin::ArtifactEditor,semio_plugin::ArtifactOwnedToolJobFactory,semio_plugin::ArtifactOwnedToolJobRequest,semio_plugin::ArtifactToolFactoryRegistry,semio_plugin::ArtifactToolPublicationContract,semio_plugin::ArtifactToolPublicationLane,semio_framework_artifact_reference::Dialect,semio_plugin::EditorApp,semio_plugin::Emit,semio_plugin::InteractiveJobClassification,semio_plugin::ToolExecutionContract,semio_plugin::ToolFactoryKey,semio_plugin::ToolJobFactory,semio_plugin::ToolJobFactoryError,semio_plugin::ToolOperationSpec};
use semio_ui_locale::LocalizedLabel;
use std::collections::{BTreeMap, BTreeSet};

#[path = "🧵️bytes/🦀️.rs"]
pub mod bytes;
#[path = "🖼️raster/🦀️.rs"]
pub mod raster;
#[path = "🧭️rules/🦀️.rs"]
pub mod rules;
#[path = "📐️transform/🦀️.rs"]
pub mod transform;
pub use transform::{Transform, TRANSFORM_PATH};
pub use rules::{edited_subtree, Carried, EditPlan, EditRules, EntityRule, InsertRule, ItemField, RemoveRule, RowKey, Selector};

#[path = "📜️edit-contract/🦀️.rs"]
mod edit_contract;
pub use edit_contract::*;

#[macro_export]
macro_rules! snapshot_editing_command_roster {
    ($native:ty, [$($native_tool:expr),* $(,)?]) => {
        impl $crate::SnapshotEditingNativeCommand for $native {
            const ALL_TOOL_JOB_IDS: &'static [&'static str] = &[
                $($native_tool,)*
                $crate::SET_SNAPSHOT_VALUE_ACTION_ID,
                $crate::INSERT_SNAPSHOT_VALUE_ACTION_ID,
                $crate::REMOVE_SNAPSHOT_VALUE_ACTION_ID,
                $crate::MOVE_SNAPSHOT_VALUE_ACTION_ID,
                $crate::RENAME_SNAPSHOT_KEY_ACTION_ID,
                $crate::REPLACE_SNAPSHOT_SOURCE_ACTION_ID,
            ];
        }
    };
}

#[path = "🪡️value-operations/🦀️.rs"]
mod value_operations;
pub use value_operations::*;

#[path = "🌳️artifact-tree/🦀️.rs"]
mod artifact_tree;
pub use artifact_tree::*;

#[path = "📨️action-bridge/🦀️.rs"]
mod action_bridge;
pub use action_bridge::*;

#[path = "🚨️fault-notices/🦀️.rs"]
mod fault_notices;
pub use fault_notices::*;

#[path = "🧰️editor-traits-and-retained-copies/🦀️.rs"]
mod editor_traits_and_retained_copies;
pub use editor_traits_and_retained_copies::*;

#[macro_export]
macro_rules! bounded_native_editing_editor {
    (
        editor: $editor:ty,
        tools: [$($tool:literal),+ $(,)?],
        payload_schema: $payload_schema:literal,
        reduce: |$command:ident, $snapshot:ident| $reduce:block
        $(, encoded_size: $encoded_size:path)?
        $(, work_items: $work_items:path)?
        $(, artifact_interaction_tools: [$($artifact_interaction_tool:literal),+ $(,)?])?
        $(, host_tools: [$($host_tool:literal),+ $(,)?])?
        $(, transient_tools: [$($transient_tool:literal),+ $(,)?])?
        $(, work: $work:path)?
        $(, preparation_route: $preparation_route:path)?
        $(, checkpoint_resume: $checkpoint_resume:expr)?
        $(, contract: $contract:expr)?
        $(,)?) => {
        impl $crate::BoundedNativeEditingEditor for $editor {
            const NATIVE_TOOL_IDS: &'static [&'static str] = &[$($tool),+ $(,$($artifact_interaction_tool),+)? $(,$($host_tool),+)? $(,$($transient_tool),+)?];
            const NATIVE_PUBLICATION_CONTRACTS: &'static [semio_plugin::ArtifactToolPublicationContract] = &[
                $(semio_plugin::ArtifactToolPublicationContract {
                    tool_id: $tool,
                    lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact],
                }),+
                $(,$(semio_plugin::ArtifactToolPublicationContract { tool_id: $artifact_interaction_tool, lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Interaction] }),+)?
                $(,$(semio_plugin::ArtifactToolPublicationContract { tool_id: $host_tool, lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] }),+)?
                $(,$(semio_plugin::ArtifactToolPublicationContract { tool_id: $transient_tool, lanes: &[semio_plugin::ArtifactToolPublicationLane::Transient, semio_plugin::ArtifactToolPublicationLane::Presence] }),+)?
            ];
            const NATIVE_PAYLOAD_SCHEMA: &'static str = $payload_schema;
            $(const NATIVE_CHECKPOINT_RESUME: bool = $checkpoint_resume;)?
            $(fn native_edit_encoded_size(command: &Self::Command) -> Option<usize> { $encoded_size(command) })?
            $(fn native_edit_maximum_work_items(tool_id: &str) -> usize { $work_items(tool_id) })?
            $(fn native_edit_execution_contract() -> semio_plugin::ToolExecutionContract { $contract })?

            fn native_edit_mutations(
                $command: &Self::Command,
                $snapshot: &Self::Snapshot,
            ) -> Result<
                semio_plugin::Emit<Self::Mutation, Self::ConfigMutation, Self::DraftMutation>,
                semio_plugin::Fault,
            > $reduce

            $(
                fn native_edit_work(
                    tool_id: &'static str,
                ) -> Box<dyn semio_plugin::retained_command::ArtifactCommandWork<semio_plugin::EditorApp<Self>>> {
                    $work(tool_id)
                }
            )?

            $(
                fn native_edit_preparation_route(
                    prefix: &'static str,
                ) -> Option<$crate::NativeEditPreparationRoute<Self::Snapshot, Self::Mutation>> {
                    $preparation_route(prefix)
                }
            )?
        }
    };
}

#[path = "🛠️tool-job-factories/🦀️.rs"]
mod tool_job_factories;
pub use tool_job_factories::*;

/// 🧩 Declares native retained-tool proofs and appends the shared snapshot-edit proofs.
#[macro_export]
macro_rules! snapshot_editing_bounded_first_step_tool_proofs {
    (
        owner: $owner:ty,
        owner_file: $owner_file:literal,
        controller: $controller:literal,
        artifact_schema: $artifact_schema:literal,
        factory: $factory:literal,
        $(factory_type: $factory_type:ty,)?
        contract: $contract:expr,
        tools: [$($tool:literal),+ $(,)?]
    ) => {
        fn bounded_first_step_tool_proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
            let qualify = |proof: semio_plugin::ArtifactBoundedFirstStepProof| {
                $(let proof = proof.with_factory_type::<$owner, $factory_type>();)?
                proof
            };
            let mut proofs = vec![$(
                qualify(semio_plugin::ArtifactBoundedFirstStepProof::new::<$owner>(
                    $owner_file,
                    $controller,
                    $factory,
                    $tool,
                    $artifact_schema,
                    $contract,
                ))
            ),+];
            proofs.extend($crate::snapshot_edit_bounded_first_step_proofs::<Self>($owner_file, $controller, $artifact_schema));
            proofs
        }
    };
    (
        owner: $owner:ty,
        owner_file: $owner_file:literal,
        controller: $controller:literal,
        artifact_schema: $artifact_schema:literal,
        factory: $factory:literal,
        $(factory_type: $factory_type:ty,)?
        tools: { $($tool:literal => $contract:expr),+ $(,)? }
    ) => {
        fn bounded_first_step_tool_proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
            let qualify = |proof: semio_plugin::ArtifactBoundedFirstStepProof| {
                $(let proof = proof.with_factory_type::<$owner, $factory_type>();)?
                proof
            };
            let mut proofs = vec![$(
                qualify(semio_plugin::ArtifactBoundedFirstStepProof::new::<$owner>(
                    $owner_file,
                    $controller,
                    $factory,
                    $tool,
                    $artifact_schema,
                    $contract,
                ))
            ),+];
            proofs.extend($crate::snapshot_edit_bounded_first_step_proofs::<Self>($owner_file, $controller, $artifact_schema));
            proofs
        }
    };
}

/// 📤️ Declares the document lane's one-item publication authority of a snapshot editor: the generic mutation-apply factory every snapshot edit publishes through, without which each such route fails closed with `interactive-job.publication-authority-missing`.
#[macro_export]
macro_rules! snapshot_editing_publication_authority {
    () => {
        fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn semio_plugin::plugin_app_close_prelude::store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
            Some(semio_plugin::plugin_app_close_prelude::store::cold_mutation_apply_preparation_factory::<Self::Snapshot, Self::Mutation>())
        }
    };
}

#[macro_export]
macro_rules! snapshot_details_editor_support {
    (
        owner_file: $owner_file:literal,
        controller: $controller:literal,
        artifact_schema: $artifact_schema:literal,
        preparation: $preparation:literal
        $(, document_store_owners: $document_store_owners:path)?
        $(, bounded_native: $bounded_native:tt)?
        $(, native_snapshot_pack: $native_snapshot_pack:tt)?
        $(, native_media_export: { factory: $native_media_export_factory:ty, io: $native_media_export_io:path, build: $native_media_export_build:path })?
        $(, native: {
            factory_name: $native_factory_name:literal,
            factory_type: $native_factory_type:ty,
            contract: $native_contract:expr,
            build: $native_build:path,
            tools: [$($native_tool:literal),+ $(,)?]
        })*
        $(,)?
    ) => {
        fn bounded_first_step_tool_proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
            let mut proofs = $crate::snapshot_edit_bounded_first_step_proofs::<Self>($owner_file, $controller, $artifact_schema);
            $(
                let _ = stringify!($bounded_native);
                proofs.extend($crate::bounded_native_edit_bounded_first_step_proofs::<Self>($owner_file, $controller, $artifact_schema));
            )?
            $($(
                proofs.push(
                    semio_plugin::ArtifactBoundedFirstStepProof::new::<semio_plugin::EditorApp<Self>>(
                        $owner_file,
                        $controller,
                        $native_factory_name,
                        $native_tool,
                        $artifact_schema,
                        $native_contract,
                    )
                    .with_factory_type::<semio_plugin::EditorApp<Self>, $native_factory_type>(),
                );
            )+)*
            proofs
        }

        fn register_tool_job_factories(
            registry: &mut semio_plugin::ArtifactToolFactoryRegistry<'_, semio_plugin::EditorApp<Self>>,
        ) -> Result<(), semio_plugin::Fault> {
            $(
                let _ = stringify!($bounded_native);
                $crate::register_bounded_native_edit_tool_factory::<Self>(registry)?;
            )?
            $(
                let controller = registry.controller_id().to_string();
                registry.register(<$native_factory_type>::new(&controller))?;
            )*
            $(
                let _ = stringify!($native_snapshot_pack);
                let controller = registry.controller_id().to_string();
                registry.register(semio_plugin::native_snapshot_export::NativeSnapshotPackExportFactory::<semio_plugin::EditorApp<Self>>::new(&controller))?;
            )?
            $(
                let controller = registry.controller_id().to_string();
                registry.register(<$native_media_export_factory>::new(&controller))?;
            )?
            $crate::register_snapshot_edit_tool_factory::<Self>(registry)
        }

        $(
            fn build_media_export_job(request:&mut Option<semio_plugin::ArtifactMediaExportJobRequest<semio_plugin::EditorApp<Self>>>,body:&mut Option<Box<dyn semio_plugin::ArtifactReservedJob+Send>>,construction:&mut semio_plugin::MediaConstruction,cx:&mut semio_plugin::__job::StepContext<'_>)->Result<bool,semio_plugin::__job::OriginalTurnFailure>{
                let _=stringify!($native_snapshot_pack);
                semio_plugin::native_snapshot_export::NativeSnapshotPackExportJob::<semio_plugin::EditorApp<Self>>::admit_original(request,body,construction,cx)
            }
        )?

        $(
            fn io() -> Option<semio_plugin::AppIo> { Some($native_media_export_io()) }

            fn build_media_export_job(
                request: &mut Option<semio_plugin::ArtifactMediaExportJobRequest<semio_plugin::EditorApp<Self>>>,
                body: &mut Option<Box<dyn semio_plugin::ArtifactReservedJob + Send>>,
                construction: &mut semio_plugin::MediaConstruction, cx: &mut semio_plugin::__job::StepContext<'_>,
            ) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
                $native_media_export_build(request, body, construction, cx)
            }
        )?

        fn build_tool_job(
            request: &mut Option<semio_plugin::ArtifactOwnedToolJobRequest<semio_plugin::EditorApp<Self>>>,
            output: &mut Option<semio_plugin::ErasedToolJob>,
            _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>,
        ) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
            let (is_snapshot_edit, is_bounded_native) = {
                let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
                (
                    $crate::is_snapshot_edit_action(&original.tool_id),
                    false $(|| {
                        let _ = stringify!($bounded_native);
                        <$crate::BoundedNativeEditToolJobFactory<Self> as semio_plugin::ArtifactOwnedToolJobFactory>::TOOL_IDS.contains(&original.tool_id.as_str())
                    })?,
                )
            };
            if is_snapshot_edit {
                return $crate::build_snapshot_edit_tool_job::<Self>(request, output, cx);
            }
            if is_bounded_native {
                $(let _ = stringify!($bounded_native);
                return $crate::build_bounded_native_edit_tool_job::<Self>(request, output, cx);)?
            }
            $(
                if request.as_ref().is_some_and(|original|
                    <$native_factory_type as semio_plugin::ArtifactOwnedToolJobFactory>::TOOL_IDS.contains(&original.tool_id.as_str())
                ) {
                    return $native_build(request, output, cx);
                }
            )*
            Ok(false)
        }

        $(
            fn build_document_store_owners(grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Option<Result<(semio_plugin::plugin_app_close_prelude::store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_framework_value::retained_clone::RetainedCloneProgress), semio_plugin::plugin_app_close_prelude::store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>>> {
                Some($document_store_owners(grant))
            }
        )?

        fn build_artifact_store_one_item_preparation_factory(
        ) -> Option<std::sync::Arc<dyn semio_plugin::plugin_app_close_prelude::store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
            let factory = semio_plugin::plugin_app_close_prelude::store::cold_mutation_apply_preparation_factory::<Self::Snapshot, Self::Mutation>();
            $(
                let _ = stringify!($bounded_native);
                let factory = $crate::routed_native_edit_preparation_factory(
                    <Self as $crate::BoundedNativeEditingEditor>::native_edit_preparation_route($preparation),
                    factory,
                );
            )?
            Some(semio_plugin::plugin_app_close_prelude::store::operation_wire_preparation_factory(factory, <Self as $crate::SnapshotEditingEditor>::snapshot_operation_wire_source, |operation| { let semantics = semio_plugin::plugin_app_close_prelude::protocol::SemanticMutation::semantics(operation); Some((semantics.entity, semantics.kind)) }))
        }

    };
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
