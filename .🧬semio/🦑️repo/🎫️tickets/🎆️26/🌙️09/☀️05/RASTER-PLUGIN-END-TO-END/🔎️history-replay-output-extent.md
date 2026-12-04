# History Replay Output Extent

In `native-editor-repairs-20261204T1811Z.log`, both `quick::history_edits_end_to_end` and `quick::conflict_history_edits_end_to_end` failed in history `Replaying` at `maintenance.store-replacement.quote` with `operation output payload extent exhausted`. That shared refusal does not identify which output producer failed.

`ArtifactPreparedOperationOutput::append` checks the entire pending source fragment against the remaining payload extent before its bounded page or byte action. Thus this message proves that the pending fragment did not fit; it does not by itself prove the output length had reached the exact bound. No cursor duplication is established from the old failure.

The current runtime-gated diagnostics identify the owner. The transition producer reports measured wire length, current output, pending bytes, bound and cursor completion; a measured length above the bound indicates a genuine large source, while a small measured length and large accumulated output indicates inconsistent repeated streaming. The envelope-batch producer reports actual envelope count, total diff/inverse source payload bytes, current output, pending bytes, bound and row cursor. Compare those source sizes and row progression before changing any authority or capacity. The current native run remains queued; these discriminating observations are not yet available.
