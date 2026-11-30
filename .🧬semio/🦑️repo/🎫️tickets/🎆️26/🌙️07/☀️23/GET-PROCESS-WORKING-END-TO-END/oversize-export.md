# Oversized model refusal notice and Export Document after history edits

Date: 2026-11-29. Source: `harness-new-shell.md` defects 2 and 3 (Process 3D, hub built 18:47).

## A) Oversized model file refused without a notice

State found: every refusal path of the file picker already ends in the same localized notice; the 18:47 hub predates them.

| path | where | refusal |
|---|---|---|
| react shell, bounded pick | `ShellHost/host-effects/document-load-effects` `applyRequestFileOpenEffect` | `FileOpenSizeRefusalV1` -> `notifyDocumentTransfer("import-size-limit")` |
| react shell, original media | same file | extent refusal -> `import-size-limit` |
| wgpu page door (wasm) | `wgpu/host-io` `request-file-open` | `{"refusal":{"notice":"import-size-limit","file"}}`, any other failure -> `import-failed`, never a silent cancel |
| wgpu native picker | `📂️doc-open/…/theme-file-import-and-accessibility` `read_picked_file` | `import-size-limit` / `import-failed` before allocating |
| wgpu shell | `begin_import_transfer` | shows `import_transfer_notice` (en/de), code `shell.documentTransfer.<notice>`, severity Error, starts no transfer |

The handler at `…/📤️media/🦀️.rs:94` (`ImportModelFile`) only sees files that passed the picker, so it never reports size; that is by design (size is the picker's contract, `max_file_bytes = PROCESS3D_MODEL_FILE_BYTES`). The earlier fix (`load-model-size-notice.md`) is in the tree; the browser run found no notice because the hub in the run does not contain it (needs the wgpu wasm shell rebuild, see rebuild request).

Also wrong in the harness: `gen-actions-transfer.py` Foversized-b expected `/cannot be imported|nicht importieren/` (the garbage-file text), which the size notice never contains. Fixed to also accept `exceeds the size limit` and the German `Größenbegrenzung`.

New law (vitest, `🛬️picked-files`): `tells a refused file to the person in English and German, naming the file, on every shell` (the shared `DOCUMENT_TRANSFER_NOTICE_LABELS_V1["import-size-limit"]`, en and de, with `{file}`). Run: 8 tests passed (`🗑️generated/refusal-vitest.txt`). The Rust twins already exist: `an_oversized_file_is_a_typed_refusal_not_a_cancel` and `a_refused_pick_is_told_to_the_person_in_both_languages` (wgpu shell tests).

## B) `OwnershipLimit: original construction needs 6 items, 2949 copy bytes ...`

### Findings
- Not a ceiling. Native reproduction printed the real ceiling: `16777216 items, 528482304 copy bytes, 268435456 capacity, 536870912 release, depth 4096`, against a demand of 6 items and a few KiB. The message ("beyond what the turn ceiling can ever issue") is misleading.
- The demand is a quote with `depth 0` (and 0 capacity, 0 release). `OriginalConstructionDemand::fits` requires `depth > 0`, so no grant can ever fund it. Before commit 763 this was a silent `Pending` (the "Import/Export never settles" stall, D2); commit 763 turned it into the refusal.
- The 2949 / 5417 bytes are not payload: they are the fixed overhead (candidate, capture, Source outcome placement, capture progress), which differs by build. The quoted unit itself is empty.
- Origin (backtrace in a native run): `OriginalReplayStage::advance_input` phase 2 in `🏪️store/🕰️history/🏁️replay/📬️publication` called `resident.action(cx, self.inverses.preparation_demands(), ..)`. `preparation_demands()` returns `Default::default()` once the inverse rows are already staged (`prepared()`), so the step constructed a unit with a zero quote. Reached by `revertToCommand` on a document with a checkpoint, an alternative and edits (history edit rows revert, Undo replay with nothing left to stage).
- Why Export Document then fails: the refused construction stays resident in the actor (the refusal is returned as `native-return-refused`, `authority (invariant-violated)` on every later turn: noteShellCommand x8, export). So Export Document is a victim, not the cause. The first refusal in `hx5-historyedit-live.txt` is `revertToCommand` (input #52).
- Verdict on the budget question: no constant to scale and no leak; a caller quoted a construction it did not need.

### Fix
1. `…/📬️publication/🦀️.rs` phase 2: when `inverses.prepared()` skip the action and move to phase 3; only stage while rows remain.
2. `🧵️job/🏭️construction/🦀️.rs` `admit_original_construction`: a quote with no items or no depth is an `InvariantViolated` refusal naming the defect ("names no depth, so no grant can ever fund it"), not an `OwnershipLimit` ceiling claim; the ceiling refusal now names the constructed type and the ceiling itself.

### Laws
- `process3d_history_archive_door` (editor package, `editor/tests/history-archive-door/rs`): new `a_document_with_checkpoints_alternatives_edits_and_reverts_exports_and_restores_identically` (checkpoint, alternative, edits, undo, redo, revert, new checkpoint, export, restore in a fresh editor, identical re-export), plus `undo_answers_…`, `redo_answers_…`, `revert_to_command_answers_over_a_document_carrying_history`.
  - Red before the fix (attempts oe5 to oe7): the combined law and the revert law failed with the refusal above; undo and redo passed.
  - Green after the fix (`🗑️generated/oe-fixa-out.txt`): 6 passed, 0 failed (the 2 existing laws unchanged).
- Framework law `a_quote_without_depth_is_refused_as_the_callers_defect_not_as_a_ceiling` in `🧵️job/🏭️construction/🧪️tests`: written, NOT yet run. The job (`oversize-export-run.sh fixc`, workspace `🧰️framework`, `-p semio-framework-job --lib a_quote_without_depth`) was still queued behind the capacity gate (about 58 min, host out of memory) when this report was written; it writes `🗑️generated/oe-fixc-out.txt` and `oe-fixc.done` (`exit <rc>`). A compile or assertion error in that one test is possible.

## Run notes
Runner `oversize-export-run.sh` (CARGO_TARGET_DIR under `🗑️generated/native-tests`, `-j 2`, `repo capacity run --memory=5000 --cpu=2`). Each run queued 30 to 60 minutes behind the capacity gate; two runs failed to compile on other agents' in-flight edits (brep arrangement, typed-ops privacy), unrelated.

## Changed files
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🕰️history/🏁️replay/📬️publication/🦀️.rs`
- `🧰️framework/🔨️modules/🧵️job/🏭️construction/🦀️.rs`
- `🧰️framework/🔨️modules/🧵️job/🏭️construction/🧪️tests/🦀️.rs`
- `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🕰️history-archive-door/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🛬️picked-files/🟦️.ts`
- ticket: `gen-actions-transfer.py`, `oversize-export-run.sh`, `🗑️generated/rebuild-request-oversize-export.txt`

## Not done
Browser re-run (needs the hub rebuild): `V=oe PAIRS="transfer:9555 historyedit:9556" ./run-actions.sh` (Foversized-b, HE14, SS0 to SS4).
