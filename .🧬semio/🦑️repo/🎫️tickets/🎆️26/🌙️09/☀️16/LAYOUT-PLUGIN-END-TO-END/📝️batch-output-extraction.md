# Batch Sparse Output Extraction

The Layout mutation compile unit previously included a 7,119-byte concrete batch sparse-output owner. Its diff allocation, phase progression, transfer of affected frame identifiers and original-funded retirement now live in the existing retained fields crate, which already depends on the Layout diff, decision plan and value effect interfaces. A 2,180-byte typed dispatcher remains in the mutations crate: the reduction there is approximately 4,939 source bytes, before minor follow-up edits. The leaf is non-generic over the mutation enum; the root validates the original plan binding and extracts the same payload. A consumed admission token keeps budget admission and the one work-unit charge before payload lookup and sparse publication. Inverse preparation was not moved or modified.

The shared enum cannot simply move to another crate: its implementation of the kernel's retained-mutation trait must remain co-located with the enum or the trait, and its preparation references the inverse and output owners.

## Verification

Pinned nightly rustfmt parsed the dispatcher, extracted owner and fields module with skip_children. This checks syntax only, not type correctness or behavior. The existing native mutation laws cover drag, rotation, scaling, inverse row counts and round trips, but have not been run on this change while the shared workspace candidate occupies the build capacity. The attempted repo stdio mutation-law gate reported 38 unimplemented support ledgers; it did not validate runtime behavior. The exact wasm compilation peak after the extraction is unmeasured.

Required follow-up: run the existing focused batch mutation laws and funded admission/retirement tests when the candidate releases capacity; validate sparse outputs and inverse allocations, then measure the exact wasm compile unit against the budget.

The Layout boundary preflight measured the mutation crate at 252,617 bytes across 23 files and the fields crate at 184,276 bytes across 16 files. The full preflight failed on the unrelated Layout editor crate at 265,222 bytes (3,078 above the limit). No batch-transform Bun companion was found in the ticket.

Exact native regression owners: the mutation law integration suite mounts `🧪️tests/🔬️unit/🦀️.rs`, including `frame_selection_leaves_replay_on_a_moved_base` and `every_committed_inverse_fits_its_declared_fold_footprint`; it also mounts `🧳️retained/🖼️frame/👥️batch/🗺️plan/🧪️tests/🦀️.rs` (`numeric_original_target_order_lock_bounds_and_heap_receipts_share_neutral_witnesses`) and `🧳️retained/🏭️prepare/🧪️tests/🦀️.rs` (`genuine_generic_issuer_decides_preflights_inverts_commits_and_executes_issued_inverse`). These are identified, not executed on this change.
