//! ⚛️ Facade-owned exported macros cut out of the WP4 trees: `__semio_actor_exports!`, `__semio_owned_core_exports!`, `plugin_exports!`, `__semio_plugin_actor_exports!`, `extension_exports!` (`⚛️reactor/🏃️runtime`).
//!
//! 🧭️ WP4 pre-created this empty module (PLAN-PLUGIN-CRATES.md, section 12.5.6): when the runtime file is cut into its crates, WP4 moves the five `#[macro_export]` definitions here verbatim, so `$crate::` keeps naming the facade.
/// 🧩️ One actor-world export implementation shared by plugin and extension component owners.
#[doc(hidden)]
#[macro_export]
macro_rules! __semio_actor_exports {
    ($guest:ident, $runtime:ident, $ensure:ident, $describe:ident) => {
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        $crate::component_persistent_local! {
            static __SEMIO_REACTOR_TURN_STATE: $crate::ReactorTurnState = const { $crate::ReactorTurnState::new() };
        }
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        struct $guest;
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        impl $crate::component::wasip2::exports::semio::framework::reactor::Guest for $guest {
            async fn stage_command_page(cursor: $crate::component::wasip2::exports::semio::framework::reactor::CommandPageCursor, bytes: Vec<u8>) -> Result<(), $crate::component::wasip2::semio::framework::types::PluginError> {let _call=$crate::guest_fault::enter("reactor.stage-command-page");
                $ensure();
                $crate::__async::poll::resolve_ready($crate::reactor::stage_command_page(cursor, bytes)).map_err(|fault| $crate::component::wasip2::plugin_error(&fault))
            }
            fn stage_cold_pair_page(page: $crate::component::wasip2::exports::semio::framework::reactor::ColdDocumentPairPage) -> Result<(), $crate::component::wasip2::semio::framework::types::PluginError> {let _call=$crate::guest_fault::enter("reactor.stage-cold-pair-page");
                $ensure();
                $crate::__async::poll::resolve_ready($crate::reactor::stage_cold_pair_page(page)).map_err(|fault| $crate::component::wasip2::plugin_error(&fault))
            }
            fn stage_actor_context_budget(budget: $crate::component::wasip2::exports::semio::framework::reactor::ActorContextBudget) {let _call=$crate::guest_fault::enter("reactor.stage-actor-context-budget");
                $crate::reactor::original_actor_context::exports::stage_actor_context_budget(budget)
            }
            async fn admit_actor_context() -> $crate::component::wasip2::exports::semio::framework::reactor::ActorAdmissionCall {let _call=$crate::guest_fault::enter("reactor.admit-actor-context");
                let budget = $crate::reactor::original_actor_context::exports::staged_actor_context_budget();
                $crate::reactor::original_actor_context::exports::admit_wit(budget,|_|{$ensure();Ok(())})
            }
            async fn admit_actor_input(wire: Option<Vec<u8>>) -> $crate::component::wasip2::exports::semio::framework::reactor::ActorInputAdmissionCall {let _call=$crate::guest_fault::enter("reactor.admit-actor-input");
                let budget = $crate::reactor::original_actor_context::exports::staged_actor_context_budget();
                $crate::reactor::original_actor_context::exports::admit_input_wit(wire, budget)
            }
            async fn close_actor_context() -> $crate::component::wasip2::exports::semio::framework::reactor::ActorContextCloseCall {let _call=$crate::guest_fault::enter("reactor.close-actor-context");
                let budget = $crate::reactor::original_actor_context::exports::staged_actor_context_budget();
                __SEMIO_REACTOR_TURN_STATE.with(|state|$crate::reactor::original_actor_context::exports::close_wit(std::pin::Pin::static_ref(state),budget))
            }
            async fn close_actor_output() -> $crate::component::wasip2::exports::semio::framework::reactor::ActorContextCloseCall {let _call=$crate::guest_fault::enter("reactor.close-actor-output");
                let budget = $crate::reactor::original_actor_context::exports::staged_actor_context_budget();
                $crate::reactor::original_actor_context::exports::close_output_wit(budget)
            }
            async fn poll() -> Result<$crate::component::wasip2::exports::semio::framework::reactor::TurnResult, $crate::component::wasip2::exports::semio::framework::reactor::ActorCallRefusal> {let _call=$crate::guest_fault::enter("reactor.poll");
                let budget = $crate::reactor::original_actor_context::exports::staged_actor_context_budget();
                $ensure();
                __SEMIO_REACTOR_TURN_STATE.with(|state|$runtime.with(|runtime| $crate::reactor::original_actor_context::exports::poll_wit(runtime, std::pin::Pin::static_ref(state), budget)))
            }
            async fn channel_version() -> u32 {let _call=$crate::guest_fault::enter("reactor.channel-version");
                $crate::component::wasip2::channel_version()
            }
        }
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        impl $crate::component::wasip2::exports::semio::framework::jobs::Guest for $guest {
            fn stage_job_budget(budget: $crate::component::wasip2::exports::semio::framework::jobs::JobBudget) {let _call=$crate::guest_fault::enter("jobs.stage-job-budget");
                $crate::reactor::original_actor_context::exports::stage_job_budget(budget)
            }
            async fn start_job(job: u64) -> $crate::component::wasip2::exports::semio::framework::jobs::JobStartCall {let _call=$crate::guest_fault::enter("jobs.start-job");
                let budget = $crate::reactor::original_actor_context::exports::staged_job_budget();
                $ensure();
                $crate::reactor::original_actor_context::exports::start_job_wit(job, budget)
            }
            async fn step_job(job: u64) -> $crate::component::wasip2::exports::semio::framework::jobs::JobStepCall {let _call=$crate::guest_fault::enter("jobs.step-job");
                let budget = $crate::reactor::original_actor_context::exports::staged_job_budget();
                $ensure();
                $crate::reactor::original_actor_context::exports::step_job_wit(job, budget)
            }
            async fn read_job_output(job: u64) -> $crate::component::wasip2::exports::semio::framework::jobs::JobOutputCall {let _call=$crate::guest_fault::enter("jobs.read-job-output");
                let budget = $crate::reactor::original_actor_context::exports::staged_job_budget();
                $ensure();
                $crate::reactor::original_actor_context::exports::read_job_output_wit(job, budget)
            }
            async fn acknowledge_job_output(job: u64) -> $crate::component::wasip2::exports::semio::framework::jobs::JobOutputAckCall {let _call=$crate::guest_fault::enter("jobs.acknowledge-job-output");
                let budget = $crate::reactor::original_actor_context::exports::staged_job_budget();
                $ensure();
                $crate::reactor::original_actor_context::exports::acknowledge_job_output_wit(job, budget)
            }
            async fn cancel_job(job: u64) -> $crate::component::wasip2::exports::semio::framework::jobs::JobCancelCall {let _call=$crate::guest_fault::enter("jobs.cancel-job");
                let budget = $crate::reactor::original_actor_context::exports::staged_job_budget();
                $crate::reactor::original_actor_context::exports::cancel_job_wit(job, budget)
            }
            async fn publish_actor_failure(reference: $crate::component::wasip2::exports::semio::framework::reactor::ActorFailureCallReference) -> $crate::component::wasip2::exports::semio::framework::reactor::ActorFailurePublishCall {let _call=$crate::guest_fault::enter("jobs.publish-actor-failure");
                let budget = $crate::reactor::original_actor_context::exports::staged_job_budget();
                $crate::reactor::original_actor_context::exports::publish_actor_failure_wit(reference, budget)
            }
            async fn read_actor_failure(reference: $crate::component::wasip2::exports::semio::framework::reactor::ActorFailureCallReference) -> $crate::component::wasip2::exports::semio::framework::reactor::ActorFailureReadCall {let _call=$crate::guest_fault::enter("jobs.read-actor-failure");
                let budget = $crate::reactor::original_actor_context::exports::staged_job_budget();
                $crate::reactor::original_actor_context::exports::read_actor_failure_wit(reference, budget)
            }
            async fn acknowledge_actor_failure(reference: $crate::component::wasip2::exports::semio::framework::reactor::ActorFailureCallReference) -> $crate::component::wasip2::exports::semio::framework::reactor::ActorFailureAckCall {let _call=$crate::guest_fault::enter("jobs.acknowledge-actor-failure");
                let budget = $crate::reactor::original_actor_context::exports::staged_job_budget();
                $crate::reactor::original_actor_context::exports::acknowledge_actor_failure_wit(reference, budget)
            }
            async fn close_jobs() -> $crate::component::wasip2::exports::semio::framework::jobs::JobCancelCall {let _call=$crate::guest_fault::enter("jobs.close-jobs");
                let budget = $crate::reactor::original_actor_context::exports::staged_job_budget();
                $ensure();
                $crate::reactor::original_actor_context::exports::close_jobs_wit(budget)
            }

            async fn take_segmented_download_chunk(instance_id: u32, operation_id: u64) -> Result<Option<Vec<u8>>, $crate::component::wasip2::semio::framework::types::PluginError> {let _call=$crate::guest_fault::enter("jobs.take-segmented-download-chunk");
                $ensure();
                $runtime.with(|runtime| $crate::__async::poll::resolve_ready($crate::plugin_runtime::plugin_take_segmented_download_chunk(runtime, instance_id, operation_id))).map_err(|fault| $crate::component::wasip2::plugin_error(&fault))
            }

            async fn retire_segmented_download(instance_id: u32, operation_id: u64) -> Result<(), $crate::component::wasip2::semio::framework::types::PluginError> {let _call=$crate::guest_fault::enter("jobs.retire-segmented-download");
                $ensure();
                $runtime.with(|runtime| $crate::__async::poll::resolve_ready($crate::plugin_runtime::plugin_retire_segmented_download(runtime, instance_id, operation_id))).map_err(|fault| $crate::component::wasip2::plugin_error(&fault))
            }
        }
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        impl $crate::component::wasip2::exports::semio::framework::checkpoint::Guest for $guest {
            async fn checkpoint() -> Result<Vec<u8>, $crate::component::wasip2::semio::framework::types::PluginError> {let _call=$crate::guest_fault::enter("checkpoint.checkpoint");
                let budget = $crate::reactor::original_actor_context::exports::staged_actor_context_budget();
                $crate::reactor::original_actor_context::exports::codec_input_plugin_none(&budget)?;
                $ensure();
                $runtime.with(|runtime| $crate::__async::poll::resolve_ready($crate::reactor::checkpoint_now(runtime))).map_err(|fault| $crate::component::wasip2::plugin_error(&fault))
            }
            async fn restore() -> Result<(), $crate::component::wasip2::semio::framework::types::PluginError> {let _call=$crate::guest_fault::enter("checkpoint.restore");
                let budget = $crate::reactor::original_actor_context::exports::staged_actor_context_budget();
            use $crate::reactor::original_actor_context::exports as wire;
            use $crate::actor_input_wire::ActorInputWire;
            let ActorInputWire::Restore{state} = wire::codec_input_plugin(&budget)? else { return Err(wire::wrong_codec_operation()) };
                $ensure();
                $runtime.with(|runtime| $crate::__async::poll::resolve_ready($crate::reactor::restore_now(runtime, &state))).map_err(|fault| $crate::component::wasip2::plugin_error(&fault))
            }
        }
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        impl $crate::component::wasip2::exports::semio::framework::describe::Guest for $guest {
            async fn describe() -> Vec<u8> {let _call=$crate::guest_fault::enter("describe.describe");
                let _ = $crate::reactor::original_actor_context::exports::staged_actor_context_budget();
                $ensure();
                $describe()
            }
        }
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        impl $crate::component::wasip2::exports::semio::framework::codec::Guest for $guest {
            async fn sqlite_schema() -> Result<String, $crate::component::wasip2::semio::framework::types::PluginError> {let _call=$crate::guest_fault::enter("codec.sqlite-schema");
                let budget = $crate::reactor::original_actor_context::exports::staged_actor_context_budget();
                use $crate::reactor::original_actor_context::exports as wire;
                use $crate::actor_input_wire::ActorInputWire;
                let ActorInputWire::SqliteSchema{dialect} = wire::codec_input_plugin(&budget)? else { return Err(wire::wrong_codec_operation()) };
                $ensure();
                $crate::plugin_runtime::plugin_snapshot_sqlite_schema(&dialect).map_err(|fault| $crate::component::wasip2::plugin_error(&fault))
            }
            async fn sqlite_export() -> Result<$crate::component::wasip2::exports::semio::framework::codec::SnapshotFileResult, $crate::component::wasip2::semio::framework::types::PluginError> {let _call=$crate::guest_fault::enter("codec.sqlite-export");
                let budget = $crate::reactor::original_actor_context::exports::staged_actor_context_budget();
                use $crate::reactor::original_actor_context::exports as wire;
                use $crate::actor_input_wire::ActorInputWire;
                let ActorInputWire::SqliteExport{input} = wire::codec_input_plugin(&budget)? else { return Err(wire::wrong_codec_operation()) };
                $ensure();
                let mut input = Some(input);
                $crate::operation_authority::with_snapshot_authority(&mut input,$crate::io::io_mechanism::IoNativeDirection::Decode,true,|input,native,snapshot|$crate::__async::poll::resolve_ready($crate::plugin_runtime::plugin_snapshot_sqlite_export(input,native,snapshot)))
                    .map_err(|error| $crate::component::wasip2::semio::framework::types::PluginError::OperationRefusal($crate::operation_authority::refusal_code(error.kind)))?
                    .map(|output| match output {
                        $crate::sqlite_wire::SnapshotFileResult::Done(output) => {
                            $crate::component::wasip2::exports::semio::framework::codec::SnapshotFileResult::Done($crate::component::wasip2::exports::semio::framework::codec::SnapshotFile { bytes: output.bytes, diagnostics: output.diagnostics })
                        }
                        $crate::sqlite_wire::SnapshotFileResult::Rejected(output) => {
                            $crate::component::wasip2::exports::semio::framework::codec::SnapshotFileResult::Rejected($crate::component::wasip2::exports::semio::framework::codec::SnapshotRejection {
                                kind: $crate::component::wasip2::sqlite_refusal_kind(output.kind),
                                message: output.message,
                                diagnostics: output.diagnostics,
                            })
                        }
                        $crate::sqlite_wire::SnapshotFileResult::Pending(owner) => $crate::component::wasip2::exports::semio::framework::codec::SnapshotFileResult::Pending($crate::component::wasip2::sqlite_retirement(owner)),
                    })
                    .map_err(|fault| $crate::component::wasip2::plugin_error(&fault))
            }
            async fn sqlite_import() -> Result<$crate::component::wasip2::exports::semio::framework::codec::SnapshotPayloadResult, $crate::component::wasip2::semio::framework::types::PluginError> {let _call=$crate::guest_fault::enter("codec.sqlite-import");
                let budget = $crate::reactor::original_actor_context::exports::staged_actor_context_budget();
                use $crate::reactor::original_actor_context::exports as wire;
                use $crate::actor_input_wire::ActorInputWire;
                let ActorInputWire::SqliteImport{input} = wire::codec_input_plugin(&budget)? else { return Err(wire::wrong_codec_operation()) };
                $ensure();
                let mut input = Some(input);
                $crate::operation_authority::with_snapshot_authority(&mut input,$crate::io::io_mechanism::IoNativeDirection::Encode,true,|input,native,snapshot|$crate::__async::poll::resolve_ready($crate::plugin_runtime::plugin_snapshot_sqlite_import(input,native,snapshot)))
                    .map_err(|error| $crate::component::wasip2::semio::framework::types::PluginError::OperationRefusal($crate::operation_authority::refusal_code(error.kind)))?
                    .map(|output| match output {
                        $crate::sqlite_wire::SnapshotPayloadResult::Done(output) => {
                            let encoding = match output.encoding.as_str() {
                                "binary" => $crate::component::wasip2::exports::semio::framework::codec::SnapshotEncoding::Binary,
                                _ => $crate::component::wasip2::exports::semio::framework::codec::SnapshotEncoding::Text,
                            };
                            $crate::component::wasip2::exports::semio::framework::codec::SnapshotPayloadResult::Done($crate::component::wasip2::exports::semio::framework::codec::SnapshotPayload {
                                encoding,
                                bytes: output.bytes,
                                diagnostics: output.diagnostics,
                            })
                        }
                        $crate::sqlite_wire::SnapshotPayloadResult::Rejected(output) => {
                            $crate::component::wasip2::exports::semio::framework::codec::SnapshotPayloadResult::Rejected($crate::component::wasip2::exports::semio::framework::codec::SnapshotRejection {
                                kind: $crate::component::wasip2::sqlite_refusal_kind(output.kind),
                                message: output.message,
                                diagnostics: output.diagnostics,
                            })
                        }
                        $crate::sqlite_wire::SnapshotPayloadResult::Pending(owner) => $crate::component::wasip2::exports::semio::framework::codec::SnapshotPayloadResult::Pending($crate::component::wasip2::sqlite_retirement(owner)),
                    })
                    .map_err(|fault| $crate::component::wasip2::plugin_error(&fault))
            }
            async fn sqlite_take_file() ->Result<$crate::component::wasip2::exports::semio::framework::codec::SnapshotFileResult,$crate::component::wasip2::semio::framework::types::PluginError>{let _call=$crate::guest_fault::enter("codec.sqlite-take-file");
                let budget = $crate::reactor::original_actor_context::exports::staged_actor_context_budget();
                use $crate::reactor::original_actor_context::exports as wire;
                use $crate::actor_input_wire::ActorInputWire;
                let ActorInputWire::SqliteTakeFile{ticket} = wire::codec_input_plugin(&budget)? else { return Err(wire::wrong_codec_operation()) };
                $crate::operation_authority::snapshot_take::<$crate::sqlite_wire::SnapshotFileResult>(ticket,true).map_err(|error|$crate::component::wasip2::semio::framework::types::PluginError::OperationRefusal($crate::operation_authority::refusal_code(error.kind)))?.map($crate::component::wasip2::sqlite_file).map_err(|fault|$crate::component::wasip2::plugin_error(&fault))
            }
            async fn sqlite_take_payload() ->Result<$crate::component::wasip2::exports::semio::framework::codec::SnapshotPayloadResult,$crate::component::wasip2::semio::framework::types::PluginError>{let _call=$crate::guest_fault::enter("codec.sqlite-take-payload");
                let budget = $crate::reactor::original_actor_context::exports::staged_actor_context_budget();
                use $crate::reactor::original_actor_context::exports as wire;
                use $crate::actor_input_wire::ActorInputWire;
                let ActorInputWire::SqliteTakePayload{ticket} = wire::codec_input_plugin(&budget)? else { return Err(wire::wrong_codec_operation()) };
                $crate::operation_authority::snapshot_take::<$crate::sqlite_wire::SnapshotPayloadResult>(ticket,true).map_err(|error|$crate::component::wasip2::semio::framework::types::PluginError::OperationRefusal($crate::operation_authority::refusal_code(error.kind)))?.map($crate::component::wasip2::sqlite_payload).map_err(|fault|$crate::component::wasip2::plugin_error(&fault))
            }
            async fn sqlite_retirement() -> Result<$crate::component::wasip2::exports::semio::framework::codec::SnapshotRetirement,u32> {let _call=$crate::guest_fault::enter("codec.sqlite-retirement");
                let budget = $crate::reactor::original_actor_context::exports::staged_actor_context_budget();
                use $crate::reactor::original_actor_context::exports as wire;
                use $crate::actor_input_wire::ActorInputWire;
                let ActorInputWire::SqliteRetirement{copy_bytes} = wire::codec_input(&budget)? else { return Err(wire::wrong_codec_code()) };
                $crate::operation_authority::snapshot_retirement(usize::try_from(copy_bytes).map_err(|_|2u32)?).map($crate::component::wasip2::sqlite_retirement).map_err(|error| $crate::operation_authority::refusal_code(error.kind))
            }
            async fn sqlite_close() -> Result<$crate::component::wasip2::exports::semio::framework::codec::SnapshotCloseReceipt,u32> {let _call=$crate::guest_fault::enter("codec.sqlite-close");
                let budget = $crate::reactor::original_actor_context::exports::staged_actor_context_budget();
                use $crate::reactor::original_actor_context::exports as wire;
                use $crate::actor_input_wire::ActorInputWire;
                let ActorInputWire::SqliteClose{input} = wire::codec_input(&budget)? else { return Err(wire::wrong_codec_code()) };
                let ticket=input.ticket;
                let grant=input.native.native().map_err(|error| $crate::operation_authority::refusal_code(error.kind))?;
                $crate::operation_authority::snapshot_close(ticket,grant,$crate::sqlite_wire::SnapshotCloseBudget{fuel:budget.fuel,deadline_us:budget.deadline_us,clock_binding:budget.input.work.clock_binding}).map(|(retirement,progress,refusal)|$crate::component::wasip2::exports::semio::framework::codec::SnapshotCloseReceipt {
                    retirement:$crate::component::wasip2::sqlite_retirement(retirement),
                    progress:$crate::component::wasip2::semio::framework::types::RetainedCloneProgress{copied_items:progress.copied_items as u64,copied_bytes:progress.copied_bytes as u64,retained_capacity_bytes:progress.retained_capacity_bytes as u64,released_bytes:progress.released_bytes as u64},refusal,
                }).map_err(|error| $crate::operation_authority::refusal_code(error.kind))
            }
            async fn pack_schema_hash() -> Result<Vec<u8>, $crate::component::wasip2::semio::framework::types::PluginError> {let _call=$crate::guest_fault::enter("codec.pack-schema-hash");
                let budget = $crate::reactor::original_actor_context::exports::staged_actor_context_budget();
                use $crate::reactor::original_actor_context::exports as wire;
                use $crate::actor_input_wire::ActorInputWire;
                let ActorInputWire::PackSchemaHash{artifact_schema} = wire::codec_input_plugin(&budget)? else { return Err(wire::wrong_codec_operation()) };
                $ensure();
                $runtime
                    .with(|runtime| $crate::__async::poll::resolve_ready($crate::plugin_runtime::plugin_artifact_pack_schema_hash(runtime, &artifact_schema)))
                    .map(|hash| hash.to_vec())
                    .map_err(|fault| $crate::component::wasip2::plugin_error(&fault))
            }
            async fn genesis() -> Result<$crate::component::wasip2::exports::semio::framework::codec::DocumentPair, $crate::component::wasip2::semio::framework::types::PluginError> {let _call=$crate::guest_fault::enter("codec.genesis");
                let budget = $crate::reactor::original_actor_context::exports::staged_actor_context_budget();
                use $crate::reactor::original_actor_context::exports as wire;
                use $crate::actor_input_wire::ActorInputWire;
                let ActorInputWire::Genesis{artifact_schema, document_id} = wire::codec_input_plugin(&budget)? else { return Err(wire::wrong_codec_operation()) };
                $ensure();
                $runtime
                    .with(|runtime| $crate::__async::poll::resolve_ready($crate::plugin_runtime::plugin_artifact_genesis(runtime, &artifact_schema, &document_id)))
                    .map(|files| $crate::component::wasip2::exports::semio::framework::codec::DocumentPair { pack: files.pack, spr: files.spr })
                    .map_err(|fault| $crate::component::wasip2::plugin_error(&fault))
            }
            async fn print_mirror() -> Result<(String, String), $crate::component::wasip2::semio::framework::types::PluginError> {let _call=$crate::guest_fault::enter("codec.print-mirror");
                let budget = $crate::reactor::original_actor_context::exports::staged_actor_context_budget();
                use $crate::reactor::original_actor_context::exports as wire;
                use $crate::actor_input_wire::ActorInputWire;
                let ActorInputWire::PrintMirror{artifact_schema, pair} = wire::codec_input_plugin(&budget)? else { return Err(wire::wrong_codec_operation()) };
                $ensure();
                $runtime
                    .with(|runtime| $crate::__async::poll::resolve_ready($crate::plugin_runtime::plugin_artifact_print_mirror(runtime, &artifact_schema, &pair.pack, &pair.spr)))
                    .map(|files| (files.dsl, files.ops))
                    .map_err(|fault| $crate::component::wasip2::plugin_error(&fault))
            }
            async fn apply_ops() -> Result<$crate::component::wasip2::exports::semio::framework::codec::DocumentPair, $crate::component::wasip2::semio::framework::types::PluginError> {let _call=$crate::guest_fault::enter("codec.apply-ops");
                let budget = $crate::reactor::original_actor_context::exports::staged_actor_context_budget();
                use $crate::reactor::original_actor_context::exports as wire;
                use $crate::actor_input_wire::ActorInputWire;
                let ActorInputWire::ApplyOps{artifact_schema, pair, ops} = wire::codec_input_plugin(&budget)? else { return Err(wire::wrong_codec_operation()) };
                $ensure();
                $runtime
                    .with(|runtime| $crate::operation_authority::with_wit_operation_authority(|identity| $crate::__async::poll::resolve_ready($crate::plugin_runtime::plugin_artifact_apply_ops(runtime, &artifact_schema, &pair.pack, &pair.spr, &ops , identity)).map(|files| $crate::component::wasip2::exports::semio::framework::codec::DocumentPair { pack: files.pack, spr: files.spr }),$crate::operation_authority::return_walk::walk_document_pair))
            }
            async fn query_original() -> Result<$crate::component::wasip2::exports::semio::framework::codec::OriginalQueryResult, $crate::component::wasip2::semio::framework::types::PluginError> {let _call=$crate::guest_fault::enter("codec.query-original");
                let budget = $crate::reactor::original_actor_context::exports::staged_actor_context_budget();
                use $crate::reactor::original_actor_context::exports as wire;
                use $crate::actor_input_wire::ActorInputWire;
                let ActorInputWire::QueryOriginal { artifact_schema, pair, document_id, link_id } = wire::codec_input_plugin(&budget)? else { return Err(wire::wrong_codec_operation()) };
                $ensure();
                $runtime.with(|runtime| $crate::__async::poll::resolve_ready($crate::plugin_runtime::plugin_artifact_query_original(runtime, &artifact_schema, &pair.pack, &pair.spr, &document_id, &link_id)))
                    .map(|result| match result {
                        None => $crate::component::wasip2::exports::semio::framework::codec::OriginalQueryResult::Absent,
                        Some($crate::ArtifactOriginalQueryResult::Missing) => $crate::component::wasip2::exports::semio::framework::codec::OriginalQueryResult::Missing,
                        Some($crate::ArtifactOriginalQueryResult::Available(hash)) => $crate::component::wasip2::exports::semio::framework::codec::OriginalQueryResult::Available(hash.to_vec()),
                    }).map_err(|fault| $crate::component::wasip2::plugin_error(&fault))
            }
            async fn replay_envelopes() -> Result<$crate::component::wasip2::exports::semio::framework::codec::DocumentPair, $crate::component::wasip2::semio::framework::types::PluginError> {let _call=$crate::guest_fault::enter("codec.replay-envelopes");
                let budget = $crate::reactor::original_actor_context::exports::staged_actor_context_budget();
                use $crate::reactor::original_actor_context::exports as wire;
                use $crate::actor_input_wire::ActorInputWire;
                let ActorInputWire::ReplayEnvelopes{artifact_schema, pair, envelopes} = wire::codec_input_plugin(&budget)? else { return Err(wire::wrong_codec_operation()) };
                $ensure();
                $runtime
                    .with(|runtime| $crate::__async::poll::resolve_ready($crate::plugin_runtime::plugin_artifact_replay_envelopes(runtime, &artifact_schema, &pair.pack, &pair.spr, &envelopes)))
                    .map(|files| $crate::component::wasip2::exports::semio::framework::codec::DocumentPair { pack: files.pack, spr: files.spr })
                    .map_err(|fault| $crate::component::wasip2::plugin_error(&fault))
            }
        }
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        $crate::__semio_export_component_guest!($guest);
    };
}
/// 🧬️ Defines the single owned core ABI used by plugin and extension component owners.
/// Every export must match the interpreter's authored name and core type.
/// Each owner supplies its persistent runtime slot, install hook and descriptor encoder.
#[doc(hidden)]
#[macro_export]
macro_rules! __semio_owned_core_exports {
    ($runtime:ident, $ensure:ident, $describe_bytes:ident) => {
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        #[unsafe(no_mangle)]
        pub extern "C" fn semio_owned_alloc_v1(length: u32) -> u32 {
            $crate::owned_abi::allocate(length)
        }
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn semio_owned_dealloc_v1(pointer: u32, length: u32) {
            if $crate::reactor::original_actor_context::exports::release_resident_receipt(pointer,length){return}
            unsafe { $crate::owned_abi::deallocate(pointer, length) };
        }
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn semio_owned_admit_actor_input_v1(pointer:u32,length:u32,operation:u64,generation:u64,epoch:u64,clock_binding:u64,absolute_deadline_us:u64,total_fuel:u64,items:u64,copy:u64,capacity:u64,release:u64,depth:u64,policy_items:u64,policy_copy:u64,policy_capacity:u64,policy_release:u64,policy_depth:u64,fuel:u64,deadline_us:u64,cancelled:u64)->u64{let _call=$crate::guest_fault::enter("owned.admit-actor-input");
            match $crate::owned_abi::original_job_budget([operation,generation,epoch,clock_binding,absolute_deadline_us,total_fuel,items,copy,capacity,release,depth,policy_items,policy_copy,policy_capacity,policy_release,policy_depth,fuel,deadline_us,cancelled]){Ok(budget)=>unsafe{$crate::reactor::original_actor_context::exports::admit_input_owned(pointer,length,budget)},Err(kind)=>$crate::operation_authority::owned_result::encode_refusal(kind)}
        }
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        #[unsafe(no_mangle)]
        pub extern "C" fn semio_owned_admit_actor_context_v1(operation:u64,generation:u64,epoch:u64,clock_binding:u64,absolute_deadline_us:u64,total_fuel:u64,items:u64,copy:u64,capacity:u64,release:u64,depth:u64,policy_items:u64,policy_copy:u64,policy_capacity:u64,policy_release:u64,policy_depth:u64,fuel:u64,deadline_us:u64,cancelled:u64) -> u64 {let _call=$crate::guest_fault::enter("owned.admit-actor-context");
            match $crate::owned_abi::original_job_budget([operation,generation,epoch,clock_binding,absolute_deadline_us,total_fuel,items,copy,capacity,release,depth,policy_items,policy_copy,policy_capacity,policy_release,policy_depth,fuel,deadline_us,cancelled]){Ok(budget)=>$crate::reactor::original_actor_context::exports::admit_owned(budget,|_|{$ensure();Ok(())}),Err(kind)=>$crate::operation_authority::owned_result::encode_refusal(kind)}
        }
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        #[unsafe(no_mangle)]
        pub extern "C" fn semio_owned_close_actor_context_v1(operation:u64,generation:u64,epoch:u64,clock_binding:u64,absolute_deadline_us:u64,total_fuel:u64,items:u64,copy:u64,capacity:u64,release:u64,depth:u64,policy_items:u64,policy_copy:u64,policy_capacity:u64,policy_release:u64,policy_depth:u64,fuel:u64,deadline_us:u64,cancelled:u64) -> u64 {let _call=$crate::guest_fault::enter("owned.close-actor-context");
            match $crate::owned_abi::original_job_budget([operation,generation,epoch,clock_binding,absolute_deadline_us,total_fuel,items,copy,capacity,release,depth,policy_items,policy_copy,policy_capacity,policy_release,policy_depth,fuel,deadline_us,cancelled]){Ok(budget)=>__SEMIO_REACTOR_TURN_STATE.with(|state|$crate::reactor::original_actor_context::exports::close_owned(std::pin::Pin::static_ref(state),budget)),Err(kind)=>$crate::operation_authority::owned_result::encode_refusal(kind)}
        }
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        #[unsafe(no_mangle)]
        pub extern "C" fn semio_owned_poll_v1(operation:u64,generation:u64,epoch:u64,clock_binding:u64,absolute_deadline_us:u64,total_fuel:u64,items:u64,copy:u64,capacity:u64,release:u64,depth:u64,policy_items:u64,policy_copy:u64,policy_capacity:u64,policy_release:u64,policy_depth:u64,fuel:u64,deadline_us:u64,cancelled:u64) -> u64 {let _call=$crate::guest_fault::enter("owned.poll");
            match $crate::owned_abi::original_job_budget([operation,generation,epoch,clock_binding,absolute_deadline_us,total_fuel,items,copy,capacity,release,depth,policy_items,policy_copy,policy_capacity,policy_release,policy_depth,fuel,deadline_us,cancelled]){Ok(budget)=>__SEMIO_REACTOR_TURN_STATE.with(|state|$runtime.with(|runtime|$crate::reactor::original_actor_context::exports::poll_owned(runtime,std::pin::Pin::static_ref(state),budget))),Err(kind)=>$crate::operation_authority::owned_result::encode_refusal(kind)}
        }
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        #[unsafe(no_mangle)]
        pub extern "C" fn semio_owned_close_actor_output_v1(operation:u64,generation:u64,epoch:u64,clock_binding:u64,absolute_deadline_us:u64,total_fuel:u64,items:u64,copy:u64,capacity:u64,release:u64,depth:u64,policy_items:u64,policy_copy:u64,policy_capacity:u64,policy_release:u64,policy_depth:u64,fuel:u64,deadline_us:u64,cancelled:u64) -> u64 {let _call=$crate::guest_fault::enter("owned.close-actor-output");
            match $crate::owned_abi::original_job_budget([operation,generation,epoch,clock_binding,absolute_deadline_us,total_fuel,items,copy,capacity,release,depth,policy_items,policy_copy,policy_capacity,policy_release,policy_depth,fuel,deadline_us,cancelled]){Ok(budget)=>$crate::reactor::original_actor_context::exports::close_turn_output_owned(budget),Err(kind)=>$crate::operation_authority::owned_result::encode_refusal(kind)}
        }
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        #[unsafe(no_mangle)]
        pub extern "C" fn semio_owned_start_job_v1(job:u64,operation:u64,generation:u64,epoch:u64,clock_binding:u64,absolute_deadline_us:u64,total_fuel:u64,items:u64,copy:u64,capacity:u64,release:u64,depth:u64,policy_items:u64,policy_copy:u64,policy_capacity:u64,policy_release:u64,policy_depth:u64,fuel:u64,deadline_us:u64,cancelled:u64)->u64{let _call=$crate::guest_fault::enter("owned.start-job");
            match $crate::owned_abi::original_job_budget([operation,generation,epoch,clock_binding,absolute_deadline_us,total_fuel,items,copy,capacity,release,depth,policy_items,policy_copy,policy_capacity,policy_release,policy_depth,fuel,deadline_us,cancelled]){Ok(budget)=>$crate::reactor::original_actor_context::exports::start_job_owned(job,budget),Err(kind)=>$crate::operation_authority::owned_result::encode_refusal(kind)}
        }
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        #[unsafe(no_mangle)]
        pub extern "C" fn semio_owned_publish_actor_failure_v1(failed_epoch:u64,call_kind:u64,operation:u64,generation:u64,epoch:u64,clock_binding:u64,absolute_deadline_us:u64,total_fuel:u64,items:u64,copy:u64,capacity:u64,release:u64,depth:u64,policy_items:u64,policy_copy:u64,policy_capacity:u64,policy_release:u64,policy_depth:u64,fuel:u64,deadline_us:u64,cancelled:u64)->u64{let _call=$crate::guest_fault::enter("owned.publish-actor-failure");match $crate::owned_abi::original_job_budget([operation,generation,epoch,clock_binding,absolute_deadline_us,total_fuel,items,copy,capacity,release,depth,policy_items,policy_copy,policy_capacity,policy_release,policy_depth,fuel,deadline_us,cancelled]){Ok(budget)=>$crate::reactor::original_actor_context::exports::publish_actor_failure_owned(failed_epoch,call_kind,budget),Err(kind)=>$crate::operation_authority::owned_result::encode_refusal(kind)}}
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        #[unsafe(no_mangle)]
        pub extern "C" fn semio_owned_read_actor_failure_v1(failed_epoch:u64,call_kind:u64,operation:u64,generation:u64,epoch:u64,clock_binding:u64,absolute_deadline_us:u64,total_fuel:u64,items:u64,copy:u64,capacity:u64,release:u64,depth:u64,policy_items:u64,policy_copy:u64,policy_capacity:u64,policy_release:u64,policy_depth:u64,fuel:u64,deadline_us:u64,cancelled:u64)->u64{let _call=$crate::guest_fault::enter("owned.read-actor-failure");match $crate::owned_abi::original_job_budget([operation,generation,epoch,clock_binding,absolute_deadline_us,total_fuel,items,copy,capacity,release,depth,policy_items,policy_copy,policy_capacity,policy_release,policy_depth,fuel,deadline_us,cancelled]){Ok(budget)=>$crate::reactor::original_actor_context::exports::read_actor_failure_owned(failed_epoch,call_kind,budget),Err(kind)=>$crate::operation_authority::owned_result::encode_refusal(kind)}}
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        #[unsafe(no_mangle)]
        pub extern "C" fn semio_owned_acknowledge_actor_failure_v1(failed_epoch:u64,call_kind:u64,operation:u64,generation:u64,epoch:u64,clock_binding:u64,absolute_deadline_us:u64,total_fuel:u64,items:u64,copy:u64,capacity:u64,release:u64,depth:u64,policy_items:u64,policy_copy:u64,policy_capacity:u64,policy_release:u64,policy_depth:u64,fuel:u64,deadline_us:u64,cancelled:u64)->u64{let _call=$crate::guest_fault::enter("owned.acknowledge-actor-failure");match $crate::owned_abi::original_job_budget([operation,generation,epoch,clock_binding,absolute_deadline_us,total_fuel,items,copy,capacity,release,depth,policy_items,policy_copy,policy_capacity,policy_release,policy_depth,fuel,deadline_us,cancelled]){Ok(budget)=>$crate::reactor::original_actor_context::exports::acknowledge_actor_failure_owned(failed_epoch,call_kind,budget),Err(kind)=>$crate::operation_authority::owned_result::encode_refusal(kind)}}
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        #[unsafe(no_mangle)]
        pub extern "C" fn semio_owned_borrow_actor_failure_v1(failed_epoch:u64,call_kind:u64,operation:u64,generation:u64,offset:u64,length:u64)->u64{let _call=$crate::guest_fault::enter("owned.borrow-actor-failure");$crate::reactor::original_actor_context::exports::borrow_actor_failure_owned(failed_epoch,call_kind,operation,generation,offset,length)}
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        #[unsafe(no_mangle)]
        pub extern "C" fn semio_owned_acknowledge_actor_failure_chunk_v1(failed_epoch:u64,call_kind:u64,offset:u64,length:u64,operation:u64,generation:u64,epoch:u64,clock_binding:u64,absolute_deadline_us:u64,total_fuel:u64,items:u64,copy:u64,capacity:u64,release:u64,depth:u64,policy_items:u64,policy_copy:u64,policy_capacity:u64,policy_release:u64,policy_depth:u64,fuel:u64,deadline_us:u64,cancelled:u64)->u64{let _call=$crate::guest_fault::enter("owned.acknowledge-actor-failure-chunk");match $crate::owned_abi::original_job_budget([operation,generation,epoch,clock_binding,absolute_deadline_us,total_fuel,items,copy,capacity,release,depth,policy_items,policy_copy,policy_capacity,policy_release,policy_depth,fuel,deadline_us,cancelled]){Ok(budget)=>$crate::reactor::original_actor_context::exports::acknowledge_actor_failure_chunk_owned(failed_epoch,call_kind,offset,length,budget),Err(kind)=>$crate::operation_authority::owned_result::encode_refusal(kind)}}
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        #[unsafe(no_mangle)]
        pub extern "C" fn semio_owned_step_job_v1(job:u64,operation:u64,generation:u64,epoch:u64,clock_binding:u64,absolute_deadline_us:u64,total_fuel:u64,items:u64,copy:u64,capacity:u64,release:u64,depth:u64,policy_items:u64,policy_copy:u64,policy_capacity:u64,policy_release:u64,policy_depth:u64,fuel:u64,deadline_us:u64,cancelled:u64) -> u64 {let _call=$crate::guest_fault::enter("owned.step-job");
            match $crate::owned_abi::original_job_budget([operation,generation,epoch,clock_binding,absolute_deadline_us,total_fuel,items,copy,capacity,release,depth,policy_items,policy_copy,policy_capacity,policy_release,policy_depth,fuel,deadline_us,cancelled]){Ok(budget)=>$crate::reactor::original_actor_context::exports::step_job_owned(job,budget),Err(kind)=>$crate::operation_authority::owned_result::encode_refusal(kind)}
        }
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        #[unsafe(no_mangle)]
        pub extern "C" fn semio_owned_read_job_output_v1(job:u64,operation:u64,generation:u64,epoch:u64,clock_binding:u64,absolute_deadline_us:u64,total_fuel:u64,items:u64,copy:u64,capacity:u64,release:u64,depth:u64,policy_items:u64,policy_copy:u64,policy_capacity:u64,policy_release:u64,policy_depth:u64,fuel:u64,deadline_us:u64,cancelled:u64) -> u64 {let _call=$crate::guest_fault::enter("owned.read-job-output");
            match $crate::owned_abi::original_job_budget([operation,generation,epoch,clock_binding,absolute_deadline_us,total_fuel,items,copy,capacity,release,depth,policy_items,policy_copy,policy_capacity,policy_release,policy_depth,fuel,deadline_us,cancelled]){Ok(budget)=>$crate::reactor::original_actor_context::exports::read_job_output_owned(job,budget),Err(kind)=>$crate::operation_authority::owned_result::encode_refusal(kind)}
        }
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        #[unsafe(no_mangle)]
        pub extern "C" fn semio_owned_acknowledge_job_output_v1(job:u64,operation:u64,generation:u64,epoch:u64,clock_binding:u64,absolute_deadline_us:u64,total_fuel:u64,items:u64,copy:u64,capacity:u64,release:u64,depth:u64,policy_items:u64,policy_copy:u64,policy_capacity:u64,policy_release:u64,policy_depth:u64,fuel:u64,deadline_us:u64,cancelled:u64) -> u64 {let _call=$crate::guest_fault::enter("owned.acknowledge-job-output");
            match $crate::owned_abi::original_job_budget([operation,generation,epoch,clock_binding,absolute_deadline_us,total_fuel,items,copy,capacity,release,depth,policy_items,policy_copy,policy_capacity,policy_release,policy_depth,fuel,deadline_us,cancelled]){Ok(budget)=>$crate::reactor::original_actor_context::exports::acknowledge_job_output_owned(job,budget),Err(kind)=>$crate::operation_authority::owned_result::encode_refusal(kind)}
        }
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        #[unsafe(no_mangle)]
        pub extern "C" fn semio_owned_cancel_job_v1(job:u64,operation:u64,generation:u64,epoch:u64,clock_binding:u64,absolute_deadline_us:u64,total_fuel:u64,items:u64,copy:u64,capacity:u64,release:u64,depth:u64,policy_items:u64,policy_copy:u64,policy_capacity:u64,policy_release:u64,policy_depth:u64,fuel:u64,deadline_us:u64,cancelled:u64) -> u64 {let _call=$crate::guest_fault::enter("owned.cancel-job");
            match $crate::owned_abi::original_job_budget([operation,generation,epoch,clock_binding,absolute_deadline_us,total_fuel,items,copy,capacity,release,depth,policy_items,policy_copy,policy_capacity,policy_release,policy_depth,fuel,deadline_us,cancelled]){Ok(budget)=>$crate::reactor::original_actor_context::exports::cancel_job_owned(job,budget),Err(kind)=>$crate::operation_authority::owned_result::encode_refusal(kind)}
        }
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        #[unsafe(no_mangle)]
        pub extern "C" fn semio_owned_close_jobs_v1(operation:u64,generation:u64,epoch:u64,clock_binding:u64,absolute_deadline_us:u64,total_fuel:u64,items:u64,copy:u64,capacity:u64,release:u64,depth:u64,policy_items:u64,policy_copy:u64,policy_capacity:u64,policy_release:u64,policy_depth:u64,fuel:u64,deadline_us:u64,cancelled:u64) -> u64 {let _call=$crate::guest_fault::enter("owned.close-jobs");
            match $crate::owned_abi::original_job_budget([operation,generation,epoch,clock_binding,absolute_deadline_us,total_fuel,items,copy,capacity,release,depth,policy_items,policy_copy,policy_capacity,policy_release,policy_depth,fuel,deadline_us,cancelled]){Ok(budget)=>$crate::reactor::original_actor_context::exports::close_jobs_owned(budget),Err(kind)=>$crate::operation_authority::owned_result::encode_refusal(kind)}
        }
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        #[unsafe(no_mangle)]
        pub extern "C" fn semio_owned_borrow_job_output_v1(job:u64,operation:u64,generation:u64,offset:u64,length:u64) -> u64 {let _call=$crate::guest_fault::enter("owned.borrow-job-output");$crate::reactor::original_actor_context::exports::borrow_job_output_owned(job,operation,generation,offset,length)}
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        #[unsafe(no_mangle)]
        pub extern "C" fn semio_owned_acknowledge_job_output_chunk_v1(job:u64,offset:u64,length:u64,operation:u64,generation:u64,epoch:u64,clock_binding:u64,absolute_deadline_us:u64,total_fuel:u64,items:u64,copy:u64,capacity:u64,release:u64,depth:u64,policy_items:u64,policy_copy:u64,policy_capacity:u64,policy_release:u64,policy_depth:u64,fuel:u64,deadline_us:u64,cancelled:u64) -> u64 {let _call=$crate::guest_fault::enter("owned.acknowledge-job-output-chunk");match $crate::owned_abi::original_job_budget([operation,generation,epoch,clock_binding,absolute_deadline_us,total_fuel,items,copy,capacity,release,depth,policy_items,policy_copy,policy_capacity,policy_release,policy_depth,fuel,deadline_us,cancelled]){Ok(budget)=>$crate::reactor::original_actor_context::exports::acknowledge_job_output_chunk_owned(job,offset,length,budget),Err(kind)=>$crate::operation_authority::owned_result::encode_refusal(kind)}}
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        #[unsafe(no_mangle)]
        pub extern "C" fn semio_owned_checkpoint_v1() -> u64 {let _call=$crate::guest_fault::enter("owned.checkpoint");
            $ensure();
            let result = $runtime.with(|runtime| $crate::__async::poll::resolve_ready($crate::reactor::checkpoint_now(runtime))).map_err(|fault| $crate::encode_fault_bytes(&fault));
            $crate::owned_abi::return_json(&result)
        }
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn semio_owned_restore_v1(pointer: u32, length: u32) -> u64 {let _call=$crate::guest_fault::enter("owned.restore");
            let input = unsafe { $crate::owned_abi::take_json::<$crate::owned_abi::RestoreInput>(pointer, length) };
            $ensure();
            let result = match input {
                Ok(input) => $runtime.with(|runtime| $crate::__async::poll::resolve_ready($crate::reactor::restore_now(runtime, &input.state))).map_err(|fault| $crate::encode_fault_bytes(&fault)),
                Err(error) => Err(error),
            };
            $crate::owned_abi::return_json(&result)
        }
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        #[unsafe(no_mangle)]
        pub extern "C" fn semio_owned_describe_v1() -> u64 {let _call=$crate::guest_fault::enter("owned.describe");
            $ensure();
            $crate::owned_abi::return_bytes($describe_bytes())
        }
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        #[unsafe(no_mangle)]
        pub extern "C" fn semio_owned_channel_version_v1() -> u64 {let _call=$crate::guest_fault::enter("owned.channel-version");
            $crate::owned_abi::return_json(&$crate::component::wasip2::channel_version())
        }
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn semio_owned_sqlite_schema_v1(pointer: u32, length: u32) -> u64 {let _call=$crate::guest_fault::enter("owned.sqlite-schema");
            let input = unsafe { $crate::owned_abi::take_json::<$crate::sqlite_wire::SnapshotInput>(pointer, length) };
            $ensure();
            let result = match input {
                Ok(input) => $crate::plugin_runtime::plugin_snapshot_sqlite_schema(&input.dialect).map_err(|fault| $crate::encode_fault_bytes(&fault)),
                Err(error) => Err(error),
            };
            $crate::owned_abi::return_json(&result)
        }
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn semio_owned_sqlite_export_v1(pointer: u32, length: u32) -> u64 {let _call=$crate::guest_fault::enter("owned.sqlite-export");
            let input = unsafe { $crate::owned_abi::take_json::<$crate::sqlite_wire::SnapshotInput>(pointer, length) };
            $ensure();
            let result = match input {
                Ok(input) => {let mut input=Some(input);match $crate::operation_authority::with_snapshot_authority(&mut input,$crate::io::io_mechanism::IoNativeDirection::Decode,false,|input,native,snapshot|$crate::__async::poll::resolve_ready($crate::plugin_runtime::plugin_snapshot_sqlite_export(input,native,snapshot))){Ok(result)=>result.map_err(|fault| $crate::encode_fault_bytes(&fault)),Err(error)=>return $crate::operation_authority::owned_result::encode_refusal(error.kind)}},
                Err(error) => Err(error),
            };
            $crate::owned_abi::return_json(&result)
        }
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn semio_owned_sqlite_import_v1(pointer: u32, length: u32) -> u64 {let _call=$crate::guest_fault::enter("owned.sqlite-import");
            let input = unsafe { $crate::owned_abi::take_json::<$crate::sqlite_wire::SnapshotInput>(pointer, length) };
            $ensure();
            let result = match input {
                Ok(input) => {let mut input=Some(input);match $crate::operation_authority::with_snapshot_authority(&mut input,$crate::io::io_mechanism::IoNativeDirection::Encode,false,|input,native,snapshot|$crate::__async::poll::resolve_ready($crate::plugin_runtime::plugin_snapshot_sqlite_import(input,native,snapshot))){Ok(result)=>result.map_err(|fault| $crate::encode_fault_bytes(&fault)),Err(error)=>return $crate::operation_authority::owned_result::encode_refusal(error.kind)}},
                Err(error) => Err(error),
            };
            $crate::owned_abi::return_json(&result)
        }
        #[cfg(all(target_arch="wasm32",target_env="p2"))]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn semio_owned_sqlite_retirement_v1(pointer:u32,length:u32)->u64 {let _call=$crate::guest_fault::enter("owned.sqlite-retirement");
            let body=match unsafe{$crate::owned_abi::take_json::<usize>(pointer,length)}{Ok(body)=>body,Err(error)=>return $crate::owned_abi::return_json(&Err::<$crate::sqlite_wire::SnapshotRetirement,_>(error))};
            match $crate::operation_authority::snapshot_retirement(body){Ok(value)=>$crate::owned_abi::return_json(&Ok::<_,Vec<u8>>(value)),Err(error)=>$crate::operation_authority::owned_result::encode_refusal(error.kind)}
        }
        #[cfg(all(target_arch="wasm32",target_env="p2"))]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn semio_owned_sqlite_close_v1(pointer:u32,length:u32)->u64 {let _call=$crate::guest_fault::enter("owned.sqlite-close");
            let input=unsafe{$crate::owned_abi::take_json::<$crate::sqlite_wire::SnapshotCloseInput>(pointer,length)};
            let input=match input{Ok(input)=>input,Err(error)=>return $crate::owned_abi::return_json(&Err::<$crate::sqlite_wire::SnapshotCloseReceipt,_>(error))};
            let grant=match input.native.native(){Ok(grant)=>grant,Err(error)=>return $crate::operation_authority::owned_result::encode_refusal(error.kind)};
            let Some(budget)=input.budget else{return $crate::operation_authority::owned_result::encode_refusal($crate::operation_authority::refusal(4).kind)};
            match $crate::operation_authority::snapshot_close(input.ticket,grant,budget){Ok((retirement,progress,refusal))=>$crate::owned_abi::return_json(&Ok::<_,Vec<u8>>($crate::sqlite_wire::SnapshotCloseReceipt{retirement,progress:progress.into(),refusal})),Err(error)=>$crate::operation_authority::owned_result::encode_refusal(error.kind)}
        }
        #[cfg(all(target_arch="wasm32",target_env="p2"))]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn semio_owned_sqlite_take_file_v1(pointer:u32,length:u32)->u64 {let _call=$crate::guest_fault::enter("owned.sqlite-take-file");
            let ticket=match unsafe{$crate::owned_abi::take_json::<u64>(pointer,length)}{Ok(ticket)=>ticket,Err(error)=>return $crate::owned_abi::return_json(&Err::<$crate::sqlite_wire::SnapshotFileResult,_>(error))};
            match $crate::operation_authority::snapshot_take::<$crate::sqlite_wire::SnapshotFileResult>(ticket,false){Ok(result)=>$crate::owned_abi::return_json(&result.map_err(|fault|$crate::encode_fault_bytes(&fault))),Err(error)=>$crate::operation_authority::owned_result::encode_refusal(error.kind)}
        }
        #[cfg(all(target_arch="wasm32",target_env="p2"))]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn semio_owned_sqlite_take_payload_v1(pointer:u32,length:u32)->u64 {let _call=$crate::guest_fault::enter("owned.sqlite-take-payload");
            let ticket=match unsafe{$crate::owned_abi::take_json::<u64>(pointer,length)}{Ok(ticket)=>ticket,Err(error)=>return $crate::owned_abi::return_json(&Err::<$crate::sqlite_wire::SnapshotPayloadResult,_>(error))};
            match $crate::operation_authority::snapshot_take::<$crate::sqlite_wire::SnapshotPayloadResult>(ticket,false){Ok(result)=>$crate::owned_abi::return_json(&result.map_err(|fault|$crate::encode_fault_bytes(&fault))),Err(error)=>$crate::operation_authority::owned_result::encode_refusal(error.kind)}
        }
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn semio_owned_pack_schema_hash_v1(pointer: u32, length: u32) -> u64 {let _call=$crate::guest_fault::enter("owned.pack-schema-hash");
            let input = unsafe { $crate::owned_abi::take_json::<$crate::owned_abi::CodecInput>(pointer, length) };
            $ensure();
            let result = match input {
                Ok(input) => $runtime
                    .with(|runtime| $crate::__async::poll::resolve_ready($crate::plugin_runtime::plugin_artifact_pack_schema_hash(runtime, &input.artifact_schema)))
                    .map(|hash| hash.to_vec())
                    .map_err(|fault| $crate::encode_fault_bytes(&fault)),
                Err(error) => Err(error),
            };
            $crate::owned_abi::return_json(&result)
        }
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn semio_owned_genesis_v1(pointer: u32, length: u32) -> u64 {let _call=$crate::guest_fault::enter("owned.genesis");
            let input = unsafe { $crate::owned_abi::take_json::<$crate::owned_abi::CodecInput>(pointer, length) };
            $ensure();
            let result = match input {
                Ok(input) => $runtime
                    .with(|runtime| $crate::__async::poll::resolve_ready($crate::plugin_runtime::plugin_artifact_genesis(runtime, &input.artifact_schema, &input.document_id)))
                    .map(|files| $crate::owned_abi::CodecPair { pack: files.pack, spr: files.spr })
                    .map_err(|fault| $crate::encode_fault_bytes(&fault)),
                Err(error) => Err(error),
            };
            $crate::owned_abi::return_json(&result)
        }
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn semio_owned_print_mirror_v1(pointer: u32, length: u32) -> u64 {let _call=$crate::guest_fault::enter("owned.print-mirror");
            let input = unsafe { $crate::owned_abi::take_json::<$crate::owned_abi::CodecInput>(pointer, length) };
            $ensure();
            let result = match input {
                Ok(input) => $runtime
                    .with(|runtime| $crate::__async::poll::resolve_ready($crate::plugin_runtime::plugin_artifact_print_mirror(runtime, &input.artifact_schema, &input.pack, &input.spr)))
                    .map(|files| $crate::owned_abi::CodecMirror { dsl: files.dsl, ops: files.ops })
                    .map_err(|fault| $crate::encode_fault_bytes(&fault)),
                Err(error) => Err(error),
            };
            $crate::owned_abi::return_json(&result)
        }
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn semio_owned_apply_ops_v1(pointer: u32, length: u32) -> u64 {let _call=$crate::guest_fault::enter("owned.apply-ops");
            let input = unsafe { $crate::owned_abi::take_json::<$crate::owned_abi::CodecInput>(pointer, length) };
            $ensure();
            let result = match input {
                Ok(input) => match $runtime
                    .with(|runtime| $crate::operation_authority::with_owned_operation_authority(|identity| $crate::__async::poll::resolve_ready($crate::plugin_runtime::plugin_artifact_apply_ops(runtime, &input.artifact_schema, &input.pack, &input.spr, &input.ops , identity))))
                    {Ok(result)=>result,Err(error)=>return $crate::operation_authority::owned_result::encode_refusal(error.kind)}
                    .map(|files| $crate::owned_abi::CodecPair { pack: files.pack, spr: files.spr })
                    .map_err(|fault| $crate::encode_fault_bytes(&fault)),
                Err(error) => Err(error),
            };
            $crate::owned_abi::return_json(&result)
        }
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn semio_owned_query_original_v1(pointer: u32, length: u32) -> u64 {let _call=$crate::guest_fault::enter("owned.query-original");
            let input = unsafe { $crate::owned_abi::take_json::<$crate::owned_abi::CodecOriginalQueryInput>(pointer, length) };
            $ensure();
            let result = match input {
                Ok(input) => $runtime.with(|runtime| $crate::__async::poll::resolve_ready($crate::plugin_runtime::plugin_artifact_query_original(runtime, &input.artifact_schema, &input.pack, &input.spr, &input.document_id, &input.link_id)))
                    .map(|result| match result {
                        None => $crate::owned_abi::CodecOriginalQueryResult::Absent,
                        Some($crate::ArtifactOriginalQueryResult::Missing) => $crate::owned_abi::CodecOriginalQueryResult::Missing,
                        Some($crate::ArtifactOriginalQueryResult::Available(blake3)) => $crate::owned_abi::CodecOriginalQueryResult::Available { blake3 },
                    }).map_err(|fault| $crate::encode_fault_bytes(&fault)),
                Err(error) => Err(error),
            };
            $crate::owned_abi::return_json(&result)
        }
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn semio_owned_replay_envelopes_v1(pointer: u32, length: u32) -> u64 {let _call=$crate::guest_fault::enter("owned.replay-envelopes");
            let input = unsafe { $crate::owned_abi::take_json::<$crate::owned_abi::CodecInput>(pointer, length) };
            $ensure();
            let result = match input {
                Ok(input) => $runtime
                    .with(|runtime| $crate::__async::poll::resolve_ready($crate::plugin_runtime::plugin_artifact_replay_envelopes(runtime, &input.artifact_schema, &input.pack, &input.spr, &input.ops)))
                    .map(|files| $crate::owned_abi::CodecPair { pack: files.pack, spr: files.spr })
                    .map_err(|fault| $crate::encode_fault_bytes(&fault)),
                Err(error) => Err(error),
            };
            $crate::owned_abi::return_json(&result)
        }
    };
}
/// 🔌️ Exports one typed actor runtime for a plugin bundle.
#[macro_export]
macro_rules! plugin_exports {
    ($mounted_policy:expr, $bundle_fn:expr, $app:ty) => {
        $crate::__semio_plugin_actor_exports!($mounted_policy, $bundle_fn, $app, $crate::describe::describe_plugin, || {}, on_open);
    };
    ($mounted_policy:expr, $bundle_fn:expr, $app:ty, prepare) => {
        $crate::__semio_plugin_actor_exports!($mounted_policy, $bundle_fn, $app, $crate::describe::describe_plugin, || {}, prepare);
    };
}
#[doc(hidden)]
#[macro_export]
macro_rules! __semio_actor_preparation_export {
    (on_open, $runtime:ident, $ensure:ident) => {};
    (prepare, $runtime:ident, $ensure:ident) => {
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        #[unsafe(no_mangle)]
        pub extern "C" fn semio_owned_prepare_actor_v1() -> i32 {let _call=$crate::guest_fault::enter("owned.prepare-actor");
            $ensure();
            $runtime.with(|runtime| i32::from(runtime.plugin.borrow().is_some() && runtime.plugin_assembly_error.borrow().is_none()))
        }
    };
}
#[macro_export]
macro_rules! __semio_plugin_actor_exports {
    ($mounted_policy:expr, $bundle_fn:expr, $app:ty, $describe:path, $refresh:expr, $role:ident) => {
        $crate::component_persistent_local! {
            static __SEMIO_PLUGIN_RUNTIME: $crate::plugin_runtime::PluginRuntime<$app> = $crate::plugin_runtime::PluginRuntime::new($mounted_policy).expect("explicit embedding mounted policy");
        }
        fn __semio_ensure_plugin_runtime() {
            static ONCE: std::sync::Once = std::sync::Once::new();
            ONCE.call_once(|| {
                $crate::guest_fault::install_panic_report();
                __semio_install_plugin_bundle();
            });
            ($refresh)();
        }
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        fn __semio_describe_component() -> Vec<u8> {
            __SEMIO_PLUGIN_RUNTIME.with(|runtime| $crate::__async::poll::resolve_ready($describe(runtime)))
        }
        $crate::__semio_owned_core_exports!(__SEMIO_PLUGIN_RUNTIME, __semio_ensure_plugin_runtime, __semio_describe_component);
        $crate::__semio_actor_preparation_export!($role, __SEMIO_PLUGIN_RUNTIME, __semio_ensure_plugin_runtime);
        $crate::__semio_actor_exports!(__SemioComponentGuest, __SEMIO_PLUGIN_RUNTIME, __semio_ensure_plugin_runtime, __semio_describe_component);
        fn __semio_install_plugin_bundle() {
            __SEMIO_PLUGIN_RUNTIME.with(|runtime| {
                $crate::plugin_runtime::install_plugin_bundle_result(runtime, ($bundle_fn)());
            });
        }
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        #[used]
        static _SEMIO_PLUGIN_COMPONENT_LINK: fn() = $crate::component_export_anchor;
        $crate::__semio_plugin_descriptor_fresh_test!($describe);
    };
}
/// 🧩️ Installs an extension crate's bundle builder into TLS for WIT guest exports.
#[macro_export]
macro_rules! extension_exports {
    ($mounted_policy:expr, $bundle_fn:expr, $plugin_fn:expr, $app:ty) => {
        $crate::component_persistent_local! {
            static __SEMIO_PENDING_EXTENSION: std::cell::RefCell<Option<$crate::ExtensionBundle>> = std::cell::RefCell::new(None);
        }
        $crate::__semio_plugin_actor_exports!(
            $mounted_policy,
            || {
                __SEMIO_PENDING_EXTENSION
                    .with(|pending| {
                        let mut pending = pending.borrow_mut();
                        if pending.is_none() {
                            *pending = Some(($bundle_fn)());
                        }
                        $crate::__async::poll::resolve_ready($crate::plugin_runtime::install_extension_bundle(&mut pending))
                    })
                    .map_err(|fault| $crate::PluginAssemblyError::new("extension.install", format!("{fault:?}")))?;
                $crate::__async::poll::resolve_ready($crate::plugin_runtime::extension_activate()).map_err(|fault| $crate::PluginAssemblyError::new("extension.activate", format!("{fault:?}")))?;
                ($plugin_fn)()
            },
            $app,
            $crate::describe::describe_extension_with_apps,
            || __SEMIO_PENDING_EXTENSION.with(|pending| {
                let mut pending = pending.borrow_mut();
                if pending.is_some() && $crate::__async::poll::resolve_ready($crate::plugin_runtime::install_extension_bundle(&mut pending)).expect("retained extension admission") {
                    $crate::__async::poll::resolve_ready($crate::plugin_runtime::extension_activate()).expect("admitted extension activation");
                }
            }),
            on_open
        );
    };
    ($mounted_policy:expr, $bundle_fn:expr) => {
        $crate::component_persistent_local! {
            static __SEMIO_EXTENSION_RUNTIME: $crate::plugin_runtime::PluginRuntime<$crate::app::NoPluginApp> = $crate::plugin_runtime::PluginRuntime::new($mounted_policy).expect("explicit embedding mounted policy");
            static __SEMIO_PENDING_EXTENSION: std::cell::RefCell<Option<$crate::ExtensionBundle>> = std::cell::RefCell::new(None);
        }
        fn __semio_ensure_extension_runtime() {
            static ONCE: std::sync::Once = std::sync::Once::new();
            ONCE.call_once(|| {
                $crate::guest_fault::install_panic_report();
                __semio_install_extension_bundle();
                $crate::__async::poll::resolve_ready($crate::plugin_runtime::extension_activate()).expect("installed extension activation");
            });
            __SEMIO_PENDING_EXTENSION.with(|pending| {
                let mut pending = pending.borrow_mut();
                if pending.is_some() && $crate::__async::poll::resolve_ready($crate::plugin_runtime::install_extension_bundle(&mut pending)).expect("retained extension admission") {
                    $crate::__async::poll::resolve_ready($crate::plugin_runtime::extension_activate()).expect("admitted extension activation");
                }
            });
        }
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        fn __semio_describe_component() -> Vec<u8> {
            $crate::__async::poll::resolve_ready($crate::describe::describe_extension())
        }
        $crate::__semio_owned_core_exports!(__SEMIO_EXTENSION_RUNTIME, __semio_ensure_extension_runtime, __semio_describe_component);
        $crate::__semio_actor_exports!(__SemioExtensionGuest, __SEMIO_EXTENSION_RUNTIME, __semio_ensure_extension_runtime, __semio_describe_component);
        fn __semio_install_extension_bundle() {
            __SEMIO_PENDING_EXTENSION.with(|pending| {
                let mut pending = pending.borrow_mut();
                if pending.is_none() {
                    *pending = Some(($bundle_fn)());
                }
                $crate::__async::poll::resolve_ready($crate::plugin_runtime::install_extension_bundle(&mut pending)).expect("retained extension admission");
            });
        }
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        #[used]
        static _SEMIO_EXTENSION_COMPONENT_LINK: fn() = $crate::component_export_anchor;
        $crate::__semio_extension_descriptor_fresh_test!();
    };
}
