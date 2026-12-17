# Source size split, 2026-12-14

## Limit derivation
- `process.source.read-bytes-exceeded` is raised in `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/📖️read/🟦️.ts` (`admitted`).
- `maximumBytes` is not a per-file policy. `🎟️admission/🟦️.ts` passes `limits.maxSourceBytes - used + (previous ?? 0)`: the remaining crate budget (`used` = bytes of the crate's source closure read so far).
- `limits.maxSourceBytes` comes from `effectiveCargoSourceBoundaryV1(policy, unit.boundary)`, which takes the minimum of the policy value (262144 for the process3d editor, as reported by `process.source.boundary-exceeded`) and an optional per-unit boundary.
- So the 66302-byte file only tripped because 262144 - 62341 bytes were already consumed by the other files of the editor crate. The binding limit is the per-crate source-closure total (262144 bytes, 256 KiB), not a per-file size. The limit was not raised.

## Change
The editor crate closure was 266105 bytes (7 files). A new crate carries the play-app core. The dependency direction is editor -> play.

New crate `semio-s-artifact-process-process3d-play`, root `✏️editor/🕹️play/🦀️.rs`, manifest `✏️editor/🕹️play/📦️packages/🦀️rust/Cargo.toml`:
- `🕹️play/🦀️.rs`: imports, `Process3dCommand` (`app_commands!`), `Process3dPlayApp`, bounded/model-import/resumable proof catalogs, `process3d_io`, `store_preparation` re-export (25 KB).
- `🕹️play/🧵️retained-commands/🦀️.rs` (moved, 53 KB).
- `🕹️play/🪟️editor-impl/🦀️.rs` (moved, now 31.5 KB) plus new child `🪟️editor-impl/🧭️action-bridge/🦀️.rs` (34 KB, `command_from_action`; the trait method is a one-line delegate). `editor-impl` was 66302 bytes.
- `✏️editor/🫧️transient/👆️placement/🦀️.rs` stays in place (its transient owner string names that folder) and is declared as `pub mod placement_hover` in the play root through `#[path = "../🫧️transient/👆️placement/🦀️.rs"]` (52 KB).
- Proof `owner_file` literals now name `🕹️play/🦀️.rs`.

Editor crate (`✏️editor/🦀️.rs`) keeps the manifest stitch (`create_process3d_app`), `initialization`, `examples::demo_session`, and `pub use semio_s_artifact_process_process3d_play::*`, so every client keeps the same public API. The stale dangling doc comment (`Behavior` region) that broke `expected item after doc comment` is removed.

Wiring: workspace `Cargo.toml` member + `[workspace.dependencies.semio-s-artifact-process-process3d-play]`; editor `Cargo.toml` depends on it.

Estimated closures (script: path-attribute closure of each `[lib]`/`[[test]]` target):
| crate | before | after |
|---|---|---|
| editor | 266105 | ~73.5 KB |
| play | - | ~197 KB (about 25% headroom) |

## Other process3d crates against the 262144-byte crate limit (lib closures)
| crate | bytes | share of limit |
|---|---|---|
| 💡️inferences | 254818 | 97% |
| 🧬️schema | 249221 | 95% |
| 🎮️commands | 244918 | 93% |
| ✏️edit (modes) | 234009 | 89% |
| 📌️panels | 179746 | 69% |
| 🧬️mutations | 172635 | 66% |

Inferences, schema, commands and edit have less than 15% headroom (the first two less than 5%); they pass today but need their own splits next. They were not split in this ticket because compile verification of the first split could not complete (below). Test targets with more than 200 KB: `process3d_panels_workshop` (208 KB); test closures are only admitted for `--tests` runs.
No file in `✏️s/🔌️plugins/🏭️process/` exceeds the budget on its own, but several are large: `inferences/🌳️evaluation` 196 KB, `commands/🪜️step` 136 KB, `snapshot/🦀️.ts` 113 KB, `workpiece/🪧️placement` 107 KB.

## Verification
- `repo cargo --store=shared --configuration=prototype --parallelism=2 -- check [--workspace --tests | -p ...play -p ...editor]` was attempted six times. Every attempt was aborted by `No space left on device` on the shared rust cache image (`.cache/b/r/m`, 17 GiB) before reaching the process3d crates (logs `🗑️generated/source-size-split-check{1..6}.log`). No compile error attributable to the split was observed; the play and editor crates were not yet compiled.
- Not verified: compile of play + editor + dependents, and the admission check itself. Needs a retry after the cache image growth (coordinator pause) with `repo cargo --store=shared ... -- check -p semio-s-artifact-process-process3d-play -p semio-s-artifact-process-process3d-editor`, then the full dev command.
- Likely compile fixups if any: private items the editor now needs from play (`pub(super)` -> `pub`), unused imports left in the editor `use` list (warnings only), `placement_hover::WorkpiecePlacementOwner` visibility for `initialization`.

## Pre-emptive split of the near-limit crates (2026-12-14, second pass)
Measure: path-attribute closure of each `[lib]`/`[[test]]` target, the same files the admission counts (`include_str!` data is excluded; the only `include!` files are in the records crates). Limit 262144 bytes; goal below about 75% (196 KB).

| crate | before | after | new sibling crate (after) |
|---|---|---|---|
| inferences | 254818 (97%) | 124818 (48%) | `semio-s-artifact-process-process3d-kernel-replay` 137283 (52%) |
| model (schema) | 249221 (95%) | 153388 (59%) | `semio-s-artifact-process-process3d-sqlite-cells` ~46.5 KB (18%); `sqlite-recipe-projection` grew 111428 -> 162673 (62%) |
| commands | 244918 (93%) | 137065 (52%) | `semio-s-artifact-process-process3d-placement-commands` 111483 (43%) |
| modes (edit) | 234009 (89%) | ~99.8 KB (38%) | `semio-s-artifact-process-process3d-workpiece-placement` 134320 (51%) |

Splits (dependency direction always downward, so original crates re-export and clients keep their paths):
- inferences -> kernel-replay (`🧬️schema/💡️inferences/🧮️kernel-replay/`): the memo + replay half of `🌳tree/🧮️evaluation` (now `🧮️kernel-replay/🧠️evaluation/🦀️.rs`, items made `pub`), the `tree` types, `twist_drill`, `pocket_jig_boundary`, the kernel solid builders (`solid_for_spec`, `primitive_centre_offset`, `routed_pass_tool`, `tool_solid_for_measure`) and `hash_value`. `inferences` keeps the inference owners, preview sessions and the `*_at` queries and re-exports every moved public name (`tree`, `twist_drill`, `ProcessKernelReplay`, `replay_tree`, ...). `validate_countersink_at` moved to the preview side, `resolve_rivet_pair` and `certified_wood_screw_drive` to the replay side (they were the only cross-calls).
- model: orphan rules keep the `ArtifactSqliteSnapshot` impls in the model, so only downward slices moved: the step-measure decode (`read_measure` + `MeasureReader`, 50 KB) into `sqlite-recipe-projection` next to `write_measure`, and the cell counting (`Check`/`Cells`, `owned_measure`, `borrowed_measure`) into the new `sqlite-cells` crate.
- commands -> placement-commands (`✏️editor/🎮️commands/🧲️placement/`): `add_step`, the 33 `add_*`/`arm_*`/`place_member`/`move_member` step modules, `place_capability`, `validate_position`, `insert_step_emit`; `commands::step`/`commands::world` re-export them.
- modes -> workpiece-placement (`✏️editor/👆️workpiece-placement/`): the whole `workpiece/👆️placement/` tree; `workpiece::placement` is now `pub use ... as placement`.
Each new crate is a workspace member plus `[workspace.dependencies.*]` entry in the process3d `Cargo.toml` and a dependency of its parent.

Scan of every crate under `✏️s/🔌️plugins/🏭️process/` after the split: none above 85%. Largest remaining: test target `process3d_panels_workshop` of editor 208626 (80%, test closures only count with `--tests`), play 196638 (75%), workshop-laws 191589 (73%), panels 179746 (69%), mutations 172635 (66%), machine-planning 167281 (64%). Watch play (75%) and workshop-laws next.

Verification: source edits only (cargo paused). Pending after RESUME: `repo cargo --store=shared --configuration=prototype --parallelism=2 -- check --workspace --tests` from the process3d workspace dir. Expected fix-ups: `Cargo.lock` gains four packages (do not use `--locked`); visibility of moved items (`pub(super)` -> `pub`); unused imports (warnings only); in kernel-replay the glob `pub use evaluation::*` plus `use super::*` cycle; model `read_measure(rows.one(24, ..)?, &mut rows, c)` borrow and `MeasureReader<'a>` lifetime.
