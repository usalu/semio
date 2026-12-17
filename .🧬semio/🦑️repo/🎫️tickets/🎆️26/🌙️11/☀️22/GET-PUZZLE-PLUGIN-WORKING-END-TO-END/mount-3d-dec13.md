# Mount of the funded 3D mutation engine (plan, nothing saved)

Status: prepared as copies in `ready/mount-3d` and engine folder `ready/m3d13-final2`; nothing below is saved to the product (landing pause). Each target file has its base md5 in `ready/mount-3d/base.md5`; check it before saving.

## Finding: the 3D engine is not compiled into the product yet

`🧬️mutations/🦀️.rs` (3D) has no `mod retained`. The folder `🧬️mutations/🧳️retained/` (older engine, 557-line root file, 84-case-less fixture of 1434 lines) and its test file exist, but no `[[test]]` target in `🧬️mutations/📦️packages/🦀️rust/Cargo.toml` runs `🧳️retained/🧪️tests/🦀️.rs`. 2D, by contrast, mounts it in the snapshot mirror and the root. So the mount has four parts.

## Parts (all paths below `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/`)

1. Engine folder: replace `🧬️schema/🧬️mutations/🧳️retained/` with `ready/m3d13-final2` (root `🦀️.rs`, `📐️rows ➕️inserts ➖️removes 🪺️nested 🌊️cascades ✋️selection 📨️texts`, tests `🧪️tests/🦀️.rs` + `🔣️.json`). The own `🔎️index` and the general part of `📨️messages` are gone: they come from the shared crate `semio-framework-replication-retained-selection-index` (Sorter, Probe, Msg, Msgs, Plan, fixed specs); only `📨️texts` (UNKNOWN_SPEC, CASCADE_SPEC) stays 3D-specific.
2. `🧬️schema/🧬️mutations/🦀️.rs` (base 8fe1a1c5...): after line `//#region 🌳️Modules` (line 300) add `#[path = "🧳️retained/🦀️.rs"] mod retained; pub use retained::Puzzle3dMutationPreparation;`. Ready file: `ready/mount-3d/mutations-🦀️.rs.new`.
3. `🧬️schema/🧬️mutations/📦️packages/🦀️rust/Cargo.toml` (base 8e7fcef8...): dependency `semio-framework-replication-retained-selection-index` (path `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🔎️selection-index/📦️packages/🦀️rust`, once af26 has landed it), dev-dependencies `semio-framework-value-clone-source-testing` and `semio-framework-trace`, and `[[test]] name = "retained-mutation"` with `required-features = ["testing"]` and path `../../🧳️retained/🧪️tests/🦀️.rs`. Ready file: `ready/mount-3d/mutations-Cargo.toml.new`. The workspace `Cargo.lock` of the 3D artifact must then be regenerated (the crate set changes); the 3D `Cargo.toml` workspace member list needs the selection-index crate as member only if it lives in this workspace (it lives in the framework workspace).
4. Root: `✏️editor/📸️snapshot/🌱️play-snapshot-authority-and-codecs/🦀️.rs` (base 93a3637d...): before `//#endregion 🔖️PlaySnapshot` (line 155) add `impl SharedTypedRoot for Puzzle3dPlaySnapshot` (typed, typed_mut refuses a filled `value` or a shared Arc, from_shared_typed, forget_derived), `semio_framework_value::shared_typed_root_projection!(Puzzle3dPlaySnapshot);` and `protocol::typed_root_retained!(Puzzle3dPlaySnapshot; diff Puzzle3dDiff; mutation Puzzle3dMutation);`. Ready file: `ready/mount-3d/play-snapshot-authority-and-codecs-🦀️.rs.new`. The 3D root has no derived cache besides `value`, so no extra cache type as in 2D.

## What becomes dead

Nothing of the cold path (it is the oracle of every law and the fallback of `Mutation<_>`). Dead and replaced in the same save: the old retained engine files (rows/inserts/removes/nested, 557-line root, old fixture of 1434 lines, old test file of 250 lines), which only the folder itself used. The own `🔎️index` and `📨️messages` copies are not saved at all.

## Proof so far

- m3d13-t21 (own index, before the switch): 11 of 11 tests, messages compared verbatim in 84 cases plus 4 id variants x body sizes plus absent-id and repeated-change cases.
- Root mount: `ready/mount-3d/root-proof.rs` is a stand-in root with exactly the same impls (names replaced); it has not run yet (the machine rule stopped all runs); the earlier compile attempt c7 failed only on the lock file, not on code. Not yet proven: the trait bounds of `SharedTypedRoot` for `Puzzle3dSnapshot` (needs `RetainedClone`, expected from the 3D retained-clone mirror).
- Switch to the shared crate: edited in the copy, not yet compiled (c8 cancelled by me on the coordinator's request).

## Product tests that then run over the new path

- `retained-mutation` (11 tests, new target above).
- `original_node_emission_publishes_and_undoes_with_exact_receipts` is the 2D editor test (`◻️2d/.../✏️editor/🧪️tests/🔬️unit/📤️original-emission`); 3D has no counterpart, so it does not run for 3D. A 3D counterpart (create object through `OriginalEmissionInput<EditorApp<Puzzle3dPlayApp>>`) is a follow-up test to write after the mount.
- 3D editor unit tests that dispatch a mutation through the `Puzzle3dPlaySnapshot` root (session registry, commands, main window) compile against the root impls and must be rerun after item 4.

## Root proof (update)

m3d13-t23 (`--test root-proof`): 1 passed, exit 0. The stand-in root (same impls, over the real `Puzzle3dSnapshot`, `Puzzle3dMutation`, `Puzzle3dDiff`) satisfies `SharedTypedRoot`, `shared_typed_root_projection!` and `typed_root_retained!` as written above; no bound was missing. Left for the live check: compile `Puzzle3dPlaySnapshot` itself with the three mount lines (its `RetireOwned`, `Clone` and `PartialEq` are identical to the stand-in's).

## 3D counterpart of the 2D original-emission test (written, not run)

Files (copies in `ready/mount-3d`, nothing saved live):
- `emission-test.rs` becomes the new test target file `✏️editor/🧪️tests/🔬️original-emission/🦀️.rs` (absent today, no base md5).
- `emission-test.json` becomes `✏️editor/🧪️tests/🔬️original-emission/🔣️.json` (absent today). Language-neutral: a `setup` list of typed mutations that seeds three objects and one attraction, and five cases (`move-one-object`, `create-one-object`, `delete-object-with-its-connection`, `drag-a-selection-of-several-objects`, `refuse-a-duplicate-object-with-a-message`), each with `outcome` admitted or refused.
- `editor-Cargo.toml.new` replaces `✏️editor/📦️packages/🦀️rust/Cargo.toml` (base md5 36b1de4c04f1ab0f1346eafeb73f24ff, also in `base.md5`): adds the `[[test]] name = "editor-original-emission"` target and the dev-dependency `semio-plugin-job` (for `OriginalEmissionInput`).

Crate: `semio-s-artifact-puzzle-3d-editor` (the editor package, next to `editor-action-producer`). Command after landing and after the mount of the root: `repo test` on that project with the test filter `editor-original-emission` (cargo equivalent: `cargo test -p semio-s-artifact-puzzle-3d-editor --test editor-original-emission`, run through the repo launcher and the m3d13-style capacity wrapper).

What each case does, modelled on the 2D test: one mounted editor app (`new_app_with_registry` as in `editor-action-producer`), the setup and then the case mutation each go through `dispatch_original_emission` (own turns, each turn's heap traffic equals its posted paid progress, each publication turn carries exactly one family receipt equal to its progress delta, each result page closes by paid turns and is acknowledged once). Admitted cases compare the document (JSON) with the cold result of the central applier `apply_puzzle3d_mutation`, require one more history entry, then `undo` must restore the exact pack bytes (`encode_pack`) and `redo` the edit. The refusal case requires the cold path to refuse, the document bytes and the history length unchanged, and the terminal page to contain the cold reason text. Each case runs in its own thread (collecting law).

Unproven and the likely first fixes on the live run: the file was transcribed from the 2D test and the 3D `editor-action-producer` and could not be compiled in a copy (the editor crate graph is out of reach of the copy package). The emission `verb` is used only as a label (the case uses the mutation kind). The exact page text of a refusal (the assertion on the reason text) and the fault-or-terminal lane of a refusal are guesses; if the live run shows another text, adjust only that assertion to the observed cold message, never weaken the unchanged-bytes and unchanged-history assertions. Dead after the mount: still nothing; this test adds a target.
