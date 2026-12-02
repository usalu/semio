# XLSX Mutation Boundary

The wIeHcrF Cargo log reports E0432 at mutations/🦀️.rs:39 for `validate_cell_edit_worksheet_root`, E0425 at canonical-edit/🦀️.rs:246 for `XlsxWorksheetAuthority`, and E0425 at canonical-edit/🦀️.rs:665 for `validate_cell_edit_worksheet_location`. The live inference cell-address module defines the latter two and no longer defines the root validator; the live mutation cell-address boundary had the same stale and missing exports. Existing mutation unit tests also address `WorksheetAddressCursor` and `WorksheetAddressStatus` through that boundary.

Changed only the mutation boundary: replaced the nonexistent validator with the canonical location validator, and explicitly re-exported the authority, cursor and status owned by the inference module. No source was copied and no compiler build was started.

The language-neutral `xlsx-boundary.json` and `xlsx-boundary-check.py` failed on the missing location validator before the edit and passed after it. The check compares provider declarations and consumer re-export names; an independently invoked pinned Rust compiler compiled a small synthetic re-export oracle. This is not a full crate compilation and does not prove unrelated XLSX source compiles. The first attempt to invoke rustc via repo queued a 3584 MiB Cargo capacity grant and was immediately cancelled; the tiny oracle then used the pinned rustc directly without waiting for or disturbing live builds.

The fresh `wfp2G1b` component pass compiled `semio_s_artifact_stdio_xlsx_base_mutations` for `wasm32-wasip2` and emitted a new library and metadata under the prototype profile. Cargo reports `fresh: false` for this unit, with no error diagnostics at the checkpoint. This verifies the repaired boundary in the actual Stdio compiler graph. Stdio component publication is still pending.

The same component pass subsequently emitted a newly compiled `semio_s_artifact_stdio_xlsx_strict_mutations` artifact as well, extending the check to the strict mutation consumer.
