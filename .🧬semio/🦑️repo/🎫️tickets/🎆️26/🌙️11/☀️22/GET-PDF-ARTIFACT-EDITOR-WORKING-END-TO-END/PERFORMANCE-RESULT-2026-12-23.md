# Per-edit waste: result, 2026-12-23

B = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base`, E = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine`.

## 1. Only the visible tab is refreshed
- Change: `collectVisibleWindowIds` (TS and Rust twin), `windowLayoutVisibleWindowIdsV1`; React ShellHost fetch partition, spawned session and tab switch use it; wgpu `DockState::visible_window_ids`, hidden windows retired and rendered when revealed. `collectWindowIds` keeps returning all windows (close, maximize, mounted set).
- Ran (`repo test-file`): kernel `👁️visible-window-refresh` 4/4; layout corpus 39/39; `🪟️spawned-layout-projection` 12/12; `🪟️mounted-window-fetch` 16/16 (its close-composite case now uses a split: it needs both windows visible).
- `repo typecheck --no-importers` on the three ShellHost files, the kernel dirty scope and the layout module: passed (6 stale generated outputs used as they are).
- `🔒️shell-option-locks/🟦️.ts`: 47/47. The earlier "0 tests" was my mistake: `🔄️refresh-scopes-and-example-picker` only exports a registration function, its parent suite runs it.
- Unproven: no Rust of this item was compiled or run (layout twin, wgpu Dock, wgpu Shell).
- Source body: a size cap already existed (`✏️editor/🖼️page/📜️source-view`, another agent). No stream elision; I ran no test of it.

### Not run (cancelled by the coordinator; run at the end)
```
T='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END'
sh "$T/cargo-gate.sh" waste-dock test --lib --no-fail-fast --manifest-path '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛰️Dock/🧪️tests/🔬️laws/📦️packages/🦀️rust/Cargo.toml' -p semio-renderer-wgpu-dock-laws -- a_background_tab_is_not_visible corpus_queries
sh "$T/cargo-gate.sh" waste-shell test --lib --manifest-path '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📦️packages/🦀️rust/Cargo.toml' -p semio-renderer-wgpu
```

## 2. Diff apply edits the document in place
- Change: `apply` mutates only the lanes the diff names; keyed/indexed lanes and pages are moved, not cloned. Test `applying_a_diff_copies_nothing_it_does_not_name` with `🔺️diff/🧪️tests/🧫️fixtures/♻️sharing.json` (heap pointers unchanged).
- Still copies: a `graph_edit` or admitted-roles diff clones the snapshot; an objects diff builds a new object list; framework `apply_diff_cold` clones its base before calling `apply`. This is not structural sharing: that waits on the shared pages of the large-files work.

## 3. One parse per scene string
Already done by another agent (`📐️Canvas2dHost/📜️scene-reader`). I added its suite to the Vitest config and ran it: 17/17.

## 4. Export lift of an unchanged document: NOT DONE
A digest skip is sound only if it covers the typed lanes and the graph. The only such digest at hand serializes the whole snapshot; its cost against the lift is unmeasured, and recording it at open sits in the import agent's files. No unmeasured code was added.
`reconcile` learns that nothing moved only by lifting. A skip needs persisted provenance (a lanes-spelled marker maintained by every diff); a plain flag goes stale when code writes snapshot fields directly and would export a stale graph.

## 5. JBIG2 globals are an indirect object
- Change: `hoist_globals` moved to the filters module; `serialize_document` applies it to retained streams (image lowering already did).
- Ran: `a_rewrite_spells_jbig2_globals_as_an_indirect_object` 1 passed (`-p semio-s-artifact-stdio-pdf-io-export -- jbig2`, log waste-export).
- Native Save (agreed with its owner): `graph.rs` hoists through `writer::hoisted_globals` in both graph preparations, so graph quote and writers are unchanged. **Not compiled unless waste-pdf5 covers it; no native-Save test feeds a stream with inline globals.** An appended (increment) row carrying globals is still refused.

## 6. `SetPageContent` carries its base
- Change: required `base` (SHA-256 of the page content's canonical JSON) in Rust, TS, GraphQL, proto and JSON schema; a write over other content is refused with `mutation.target-mismatch`; inverse, editor callers, gesture composition and the `mutate-pdf-1-7` adapter stamp it. Fixture `✏️set-page-content/🧪️tests/🧫️fixtures/👥️two-writers.json`.
- Unproven: the `mutate-pdf-1-7` adapter was not built or run. Agents and forms now have to supply `base`.
- No third-party library reproduces items 2 or 6.

## Item 2 measurement
`measure_one_edit_of_a_1600_page_document` (diff tests) writes `🗑️generated/redaction/apply-cost.txt`: page rotation, plain object entry, direct object edit, on 1600 pages. No numbers yet (run queued); nothing optimised.

## Conformance adapter `mutate-pdf-1-7`
Not built: the repo test host builds it with cargo, which the gate script cannot start. Run when the machine is free: `repo test-file 'B/🧪️tests/📑️mutate-pdf-1-7/🥒️.feature'`.

## Stale `SetPageContent`
The refusal code `mutation.target-mismatch` has en and de labels, and `ShellHost/📬️artifact-opening/🟠️open-entries` shows label plus message (the message text is English only). Read in code, not seen in a running app.

## Rust runs for items 2, 5, 6
**None of the item 2 and 6 Rust tests has run.** Earlier attempts stopped at compile errors (editor work in progress; then two mistakes in my two-writer test, since fixed). The corrected run was still queued in the gate behind higher-priority jobs when I stopped; it writes `🗑️generated/cargo/waste-pdf5.log`. To run it again:
```
T='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END'
sh "$T/cargo-gate.sh" waste-pdf5 test --lib --no-fail-fast --manifest-path '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.toml' -p semio-s-artifact-stdio-pdf-schema-4 -p semio-s-artifact-stdio-pdf-mut-base-8 -p semio-s-artifact-stdio-pdf-page-editor -p semio-s-artifact-stdio-pdf-native-save -- diff::tests set_page_content jbig2 manipulation object_edits page_text
```
It covers: the sharing test, the two-writer test, the editor callers of item 6, and native Save's `a_full_rewrite_passes_fax_and_jbig2_images_through`.

## Follow-up (same day)
- Stale write message: the `mutation.target-mismatch` toast label (en, de; both density variants) now says the target changed meanwhile, nothing was overwritten, make the edit again. `open-entries` no longer appends the developer English message to rejected or degraded notices, for any code. `repo typecheck` of the two files passed; not seen in a running app.
- Conformance adapter: queued as `gate-run.sh waste-adapter repo test-file '…/📑️mutate-pdf-1-7/🥒️.feature'` (log `waste-adapter.log`). No result yet.
- Export skip: measurement `measure_a_snapshot_digest_against_an_unchanged_export` (diff tests; 1600 pages, plus a synthetic unreferenced 100 MB stream) writes `🗑️generated/redaction/export-cost.txt`. It times `encode_pack` (hashing excluded) against `encode_pdf`. No numbers yet; nothing implemented.
- Object diffs: `apply-cost.txt` comes from the same run. Threshold 16 ms.
- JBIG2: added `a_full_save_spells_inline_jbig2_globals_as_an_indirect_object` and `an_appended_save_refuses_inline_jbig2_globals` (expects `SaveCause::Stream`, code `stdio.pdf.save-declined-stream`) to native-save `🔬️original-save`. Not run.
- Stream bodies: `ab534c0ba902ff7ed` owns `PagedBytes`, stream bodies and the copy quotes in `graph.rs`.
- All of the above Rust waits for `waste-pdf5` (its filter covers `diff::tests` and `jbig2`).
