# Why a small GIS document needs so many load units

Read-only analysis, nothing built. `P` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`, `H` = `…/🔨️modules/🏪️store/🧾️document/📜️history/💧️hydration`, `M` = `…/🔨️modules/🌉️mcp/🏠️workspace`. "Measured" means the `SEMIO_LOAD_TRACE` logs of the earlier Terrain runs (old host and guest, before the pump-cycle and item-grant changes).

## 1. What a unit is

Status `completed` = settled + hydration fold + replacement stage + members + replacement `decoded` + `hydration_sequence` (`P/🗃️document/🗄️document-archive-load/🦀️.rs:328`, `:425`). `total` adds the same moving terms, so `total - completed` stays a small number and the progress fraction is always near 1.

| Term | One unit | Source |
|---|---|---|
| SPR history decode (inside "settled") | one retained item of a decode turn receipt | `P/🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs:285` |
| `hydration_sequence` | one maintenance step of parent hydration that spent anything | same file `:381-388` |
| fold | the fold job's own count | `H/🧬️hydration-types-constructors-and-drive/🦀️.rs:527` |

My earlier formula named `decoded` as a main term. **Correction:** replacement `decoded` is initialised to 0 (`P/🗃️document/🔁️store-replacement-admission-and-member-drive/🦀️.rs:83`) and I find no writer in current source, although its docstring (`🧾️store-replacement-vocabulary/🦀️.rs:257`) calls it the live count of the long phase.

The "constants" (stage ≤ 8, members, one settle) are negligible.

The Pack does **not** produce units in proportion to its size: it is hashed page-wise (`H/🚶️hydration-step/📦️pack-scan-and-fold`, `step_scan_pack`) and decoded in **one** synchronous step (`step_decode_pack`). So neither the Terrain nor the Map snapshot schema can be turned into a unit count, and I derived none from them. A large Pack costs fuel inside few units. That one step is also not interruptible.

### Measured Terrain distribution (cancelled run, 875 polls, 9086 units)

`total - completed` changes mark transitions:

| Polls | Units | Units/poll | `total - completed` |
|---|---|---|---|
| 1–33 | 0 → 279 | 8.5 | 1 (before parent hydration) |
| 34–353 | 287 → 2012 | 5.4 | 3 |
| 354–435 | 2062 → 3174 | 13.7 | 2, then 8 |
| 436–590 | 3247 → 5437 | 14.2 | 9 |
| 591–875 | 5509 → 9086 | 12.6 | 8 (still running when cancelled) |

- **Measured:** SPR decode is about 280 units (3 %).
- **Inferred:** polls 34–353 are parent hydration (about 1,750 units). From about poll 364, `8 - stage` matches the store replacement at stage 0, which would make at least 6,900 units (75 %) replacement initialisation.
- **Unresolved:** in current source I find nothing that raises `completed` by thousands during replacement stage 0 (no `decoded` writer; `fold_progress` counts replayed mutations, and a fresh document has almost none). Either the running guest differs from the source, or my reading of the difference is wrong and this is still parent hydration. Status alone cannot decide it. **Do not optimise a phase before this is measured** (plan A, step 0).

My earlier statement that the count is "dominated by schema and structure work" was not shown. Map's 12,136 and 5,416 are stop points, not totals, so they do not compare with Terrain.

## 2. Work repeated per load

- Owner catalog: built on each load (`A::persisted_document_store_owners`, ladder `HydrateParent`) and closed again one owner per step (`H/🚶️hydration-step/🏁️retirement-and-finish`, `step_close_envelope_owners`, items `min(1)`). The catalog has about 10 owners plus 6 factory tickets (`🏪️store/🏗️initialization/🏠️owners/🦀️.rs:108-122`): **tens of units, under 1 %**. Caching it is not worth a custody change.
- Record schemas and their specs are already `static`; snapshot publication is per process.
- I found no descriptor or codec table of relevant size that is rebuilt per document. Nothing here is a lever.

## 3. One item per step

- `drive_hydration_retirement` and `drive_hydration_runtime` force `maximum_items: min(1)` (`H/🧬️hydration-types-constructors-and-drive/🦀️.rs:42`, `:53`).
- `admit_active` issues 1 item; `step_close_envelope_owners` `min(1)`; `step_bind_genesis` admits one transition row per step.
- The fold already batches (`fold_step_quote`, `📥️fold/🦀️.rs:93`).

A loop of up to `grant.maximum_items` single releases inside one step, checking `is_cancelled` / `should_yield` and the remaining release bytes before each, keeps every bound: each release is still quoted and admitted alone. One unit then stands for a batch.

## 4. Is a loaded document reused?

**Yes after a successful load; no document is ever loaded by create, open or snapshot.**

- `snapshot` / read is answered from the stored pair without a guest: `M/🔀️routing-and-shell-routed/🦀️.rs:458` (`unloaded_read`).
- `create` opens a private channel, activates, reads and drops it (`M/🛂️gateway-backend/🧩️artifact-creation-and-routing/🦀️.rs`, `create_plugin_artifact`); validation also uses its own channel or a linked codec.
- The first `action_invoke` loads: `seed_session_guest` (`routing:522`) → `load_session_document` (`M/📨️plugin-artifact-channel/📂️documents-and-backbone/🦀️.rs:127`).
- Later commands return early at `:129-130` (same instance, same artifact). After an edit `persist_folder_guest` updates the seeded pair (`routing:390`), so `changed` (`routing:531`) stays false.
- The guest is thrown away: other artifact on the same app slot (`:131`, **one warm document per app**), changed stored pair or hub baseline (`routing:532`), actor rebind, cancel that does not settle (`load_archive_carrier`). A failed load leaves nothing: the next command starts from zero.

So the second edit of a document should not pay the load (from the code; not measured). The 22–35 s cold boot is component open, paid once per process; its parts are not measured.

Keeping it warm ahead of the first edit: `activate_session` already exists with progress and cancel (`M/🛂️gateway-backend/🔌️plugin-activation-and-bindings/🦀️.rs:142`). Starting it at `artifact_open` only moves the cost, and `exchange_scoped` holds the `channels` lock for the whole load (`routing`, before `unloaded_read`), so snapshot would block behind it. It needs a per-route lock first.

**Inference loads a document it does not need.** `bind_artifact_document` calls `activate_session` (`activation:90`), which seeds the whole document, then returns the **stored** pair (`read_artifact_bytes`). `Infer` commands are explicitly not seeded (`exchange_scoped`, `filter(... AppCommand::Infer)`). The only consumer of the loaded guest is `artifact_children` (`read_session_child_heads`), for owned members, and that call seeds too.

## Ranking

1. ~~Skip the session load for inference.~~ **Withdrawn**, see "Plan B result".
2. **Attribute the units, then batch the one-item steps** (helps edit and every load). Gain unknown until step 0; if releases dominate, up to the item grant per step (64 assured items suggests large), otherwise nothing.
3. Host decode per poll: at most about 13 % (host-decode-cost.md).
4. Preload at open: hides latency, does not shorten it, needs the lock change.
5. Catalog or schema caching: under 1 %.

## Plan A — attribute and batch

0. Native law (no wasm) driving `RetainedPersistedDocumentHydration` and the store initializer over a fixture per GIS-like shape (empty history, one record; 3 KB and 31 KB Pack), counting productive steps per `Phase` and per replacement stage, printing them. Files: `H/🧪️tests/`, fixture `H/🧫️fixtures/🔣️load-steps.json` (+ schema, TypeScript validation). This also settles the unresolved segment.
1. For the phases that dominate: batch loop in `drive_hydration_retirement` / `drive_hydration_runtime` (or their counterpart in `🏪️store/🏗️initialization`).
   Laws: steps(N owners, grant items k) ≤ ceil(N/k)+c; items 1 behaves as today; cancel between releases stops at once and closes; release bytes never exceed the grant; released order equals the fixture order.
2. Separately: give replacement `decoded` a writer or delete the field, so status tells phases apart.

## Plan B result: not implemented, its condition does not hold

No source was changed. A skip built on `binding.archive == None` would be wrong, and no other condition is decidable inside the MCP workspace module.

**A composed document does not always have a stored archive**

- `create_plugin_artifact` writes a pair only (`write_if_current`, `DOCUMENT_PUT_EVENT`; `archive: None`).
- `persist_folder_guest` → `write_snapshot_if_current` keeps the kind of the current event: it re-wraps members only when the current event is already an archive (`🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync/🦀️.rs:196-212`). A pair-only document stays pair-only after every edit.
- Hub bindings carry `archive: None` (`M/🛂️gateway-backend/🌐️hub-session-documents/🦀️.rs:47`).
- "Import" is `create_plugin_artifact` with initial content, so pair only. The only archive writers in the MCP module are probe documents.

**A Map has owned members, and its test binding has no archive**

- The snapshot declares `#[child]` slots `drawing`, `image` (optional, absent) and `value` (`✏️s/…/🗺️gismap/…/🧬️schema/📸️snapshot/🦀️.rs:27-36`).
- On a load without stored members the guest mints them: `complete_document_archive_genesis` → `genesis_child_pack` (`P/🧵️instance/📄️docs/🦠️envelope/📥️staging/🚪️ingress/🦀️.rs:581-611`). So "archive is None" means "members not stored", not "no members".
- The test Map is made by `artifact_create`: no archive (from the code). The `LoadDocumentArchive` in the trace is the carrier built from the pair (`load_document_archive`, `members: Vec::new()`).

**The members are needed, although Map inference does not read them**

- `infer_gis_map_controlled` decodes only `canonical_payload`; `dependencies` are only counted against the allocation budget (`🗺️gismap/🧠️inference-service/🦀️.rs:43`).
- But the stale-revision stamp covers them: `composition_content_stamp(artifact_id, pack, spr, children)` (`🌉️mcp/💡️inference/🏃️run-handler/🦀️.rs:29`). Leaving them out changes the stamp, which you asked me to keep.

**Why there is no other condition.** Child slots are declared only in the Rust schema and the guest. `InstalledArtifactKind`, the plugin descriptor and the stored pair's host-readable parts name none. A fail-closed rule would therefore always load, so a fixture and law for it would test dead code. I did not add them.

### What would work (needs framework sources)

A guest call that derives the member heads from the parent Pack **without** hydration or store replacement: decode the Pack, project the child slots, call `genesis_child_pack` (for stored archives, read the members from the archive). It is the same pure work `complete_document_archive_genesis` does, and could follow the existing guest codec route (`guest_document_codec::print_mirror_verdict`). Inference would then send zero load commands for Map too.

- Law first: for each fixture, the derived heads equal the `ReadChildHeads` answer of a loaded guest, byte for byte, so the content stamp is unchanged. If they differ, this route is out.
- Host cases `{hasArchive, shellOwned, expectedLoads, expectedChildren}`, plus "guest lacks the call" → load as today.
- It helps inference only. Editing still needs the load.

**Side finding, not verified by a run:** because a pair-only document stays pair-only, edits a guest makes inside `drawing` or `value` are not persisted by the MCP folder workspace; the next load mints them again from the parent. Harmless if the parent is the only source of truth, data loss if a member can be edited on its own.

## Plan A step 0 — design (not implemented)

One native law that drives a whole archive load, without wasm, and attributes every unit.

- Harness: the existing artifact-app fixture loader (`P/🧪️testing/🧪️artifact-app-laws/🎟️fixture-dispatch-steps-and-document-loading`).
- After each `maintenance_step` record the key (`ActiveDocumentArchiveLoadPhase`, hydration `Phase`, `ActiveArtifactStoreReplacementState`) and the change of each status term: settled, fold, stage, members, replacement decoded, `hydration_sequence`. Read the load record directly; no production field or log is added.
- Output: a table per key of steps and units, printed; assertions: the terms sum to `completed`, `completed` never falls, and every step with a unit has exactly one key.
- Fixture `🔣️load-steps.json` with schema and TypeScript validation: documents with no history and with one record, Pack of about 3 KB and 31 KB, and a composed one with two genesis members. No step ceilings until the first run has given numbers.
- This settles the unresolved segment above and shows which of `min(1)` sites matter.

## Test run and step 0, 2026-12-22

### Value crates (host decode forwarding), compiled and run natively
- `--test native_quote_walks`: 2 pass, 0 fail. Quotes/turns: 2 levels 1122/286 (3.9), 4 levels 5257/584 (9.0), 8 levels 20835/1180 (17.7): linear in depth.
- Whole `semio-framework-value-native-owned` + `semio-framework-value-derive` (35 test binaries): 167 pass, 3 fail.
  - `native_slot_custody::compact_native_slot_closes_owned_output_across_recorded_post_recovery`: `NativeReceiveSlot<_, String>` is 10176 B, bound 9968.
  - `native_work::schema::metadata_work_interruption_resumes_without_replaying_the_key` and the same law in `record_matcher_driver`: "original construction action retains an unsettled reply" (`🎟️control/🧬️contract/🏭️construction/🦀️.rs:21`).
  - Inferred not caused by the forwarding edit (it adds no field and touches neither the construction action nor the schema matcher). No baseline run exists, so not proven.
- The `[[test]]` entries `native_quote_walks` (value-native-owned manifest) and `load_units` (gis2d laws manifest) were both dropped again by someone else's rewrite of those files after I added them; re-added. Check they are still there before running.

### Pump and item-grant tests: not run
- `cargo test` of the nine packages needs a 3336 MB capacity grant and waited over 14 minutes (estimated start after about 2 hours).
- `cargo check --tests` of the same nine was admitted, but reached 141 checked crates in about 100 minutes without finishing; stopped to free the cargo slot. No error up to that point. It says nothing about the test laws.

### Step 0: law written, not compiled, not run; no measured numbers
- `✏️s/…/🗺️gismap/…/✏️editor/🧪️tests/📊️load-units/` (law, `🔣️.json`, schema, TypeScript check: 2 pass), test target `load_units` in the gis2d laws manifest.
- It loads an empty Map (small) and the default example Map (assumed to be the ~31 KB document; the law prints the Pack size) and prints units, turns and Work per `load phase | hydration phase | replacement state` and per term. No production code changed: the hydration phase is read from `diagnostic()`.
- Run: `repo cargo --store=shared --configuration=prototype --parallelism=2 -- test -p semio-s-artifact-gis-gismap-gis2d-unit-tests --test load_units -- --nocapture`
- Step 3 not started: without numbers no phase is shown to dominate.
