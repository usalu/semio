# retained2d-2 report

## Done

- `RetainedClone` derived on `Puzzle2dDiff`, `Puzzle2dArtifact`, the five `list_delta!` families (leading derive attribute) and the meta/handle/node/edge/target-region patch records.
- `#[retire_owned(cold_ceiling = 4096)]` on `Puzzle2dDiff`, the five patch records, `Puzzle2dArtifact`, `Puzzle2dMeta`, `Puzzle2dNode`, `Puzzle2dEdge`, `Puzzle2dKindCatalogs` (needed so close quotes stay within the 4096-byte turn bound; Artifact alone was insufficient).
- Funded `meta` fragment: `S2/🧬️schema/🔺️diff/🧳️retained/🦀️.rs` (`Puzzle2dMetaApply`, `retained_meta_fields`) via `retained_row_patch!` and `RetainedPatchDiffApply`. A patch carrying `kind_compatibility` is refused (`Ready(progress,false)`) in the validation turn.
- New test crate `S2/🧬️schema/🔺️diff/🧪️tests/🧬️retained/` (member added to `◻️2d/Cargo.toml`, entry hand-written in `◻️2d/Cargo.lock`). Schema crate Cargo.toml gained `replication` (package rename) and `semio-framework-value-native-owned`.
- Cross-check: funded result equals cold `apply_diff_cold` and a serde_json oracle, exact quotes, no heap observer used.

## Results

- New crate: 5/5 pass.
- 2D unit lib: 119 pass, 1 fail (only the known `original_node_emission...`).
- apply-sharing 2D (`-p semio-s-artifact-puzzle-2d-v1 --lib apply_sharing`): 2 passed, 0 failed.
- apply-sharing 5D: see the last section.

## Not done / state

- Nothing mounted into kit preparation; cold path intact; derive file untouched.
- `📋️build-owners.json` and `🔒️dependencies.json` not regenerated.
- Step 4 (target regions) not started.

## Exact next step

Target-regions fragment: `RetainedDiffFragment<Vec<Puzzle2dTargetRegion>>` for `Puzzle2dTargetRegionDelta` using `PagedListEditCursor` / `get_mut_source_step` and the 2D `🔎️lookup`; then lift the `kind_compatibility` refusal in `Puzzle2dMetaApply` and optionally add a ceiling option to `list_delta!` for delta types. Delete `T/🗑️generated/retained2d-2/` at ticket close.
