# 🔎 Prior Findings for CAD End to End (read-only audit)

Scope: `$P` = `/Users/ueli/Documents/semio/✏️s/🔌️plugins/📐️cad`, artifact subset `$A` = `$P/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any`. Sources read: the DEV-CAD-REACT-E2E notes (2026-09-15/16/17), the 🌙️10 and 🌙️11 ticket notes that name cad, BIM, FEM, sourcing, artifact-panel and bilingual-label work. No file in the repo was edited, no git command was run, no build or test was run.

Status key: **adopted** = present in cad source today, **missing** = not present, **stale** = an old note claims a gap that the source no longer has, **unverified** = could not be checked by reading.

## Ranked fixes

1. **Controlled decoder and progress/cancel for Open File (missing).** `importCadFile` decodes the payload with a silent fallback to the raw string (`$A/✏️editor/🎮️commands/📥️io/🦀️.rs:31-34`) and imports synchronously (`import_cad_object_by_extension`, `$A/🚪️io/🦀️.rs:463`). `import_media` for `geometry:in` does the same (`$A/✏️editor/🪟️editor-and-interaction-scope/🦀️.rs:217-236`). No progress, no cancel, no bounded size check before STEP/OBJ/STL/GLB parse. Fix: route both through a bounded job with a declared cancel id, and a controlled natural decoder that rejects oversize or unknown payloads with a fault instead of falling back.
2. **`operation_progress_controls` per window (missing).** No reference to `operation_progress`, `progress_controls` or `cancelTypedOperation` anywhere under `$P`. Only `$A/✏️editor/📤️media-export-job/🦀️.rs` checks `cx.is_cancelled()` (line 20), with no progress surface. Fix: render `operation_progress_controls` in the Shape, Building, Energy and Structure windows and in the status area, bound to `operation_progress_scope()`.
3. **Panel paging navigation (missing).** The artifact tree still closes an over-page section with a plain `+N` row. No `setPanelPage`, `panel_pages` or `PanelPage` symbol exists in `$P` (grep empty). Fix: add the `panel_pages` config field across the five schema twins and the route, proof and fixture registrations, as puzzle 3d does (per DEV-CAD-REACT-E2E open item 2).
4. **Object mutations (stale note, verify live).** The DEV-CAD-REACT-E2E open item 1 says `addObject`, `patchObject`, `patchSelection`, `deleteObject`, `duplicateObject` and the transform verbs return `Emit::default()`. Source no longer does that: `patchObject` and `patchSelection` go through `origin_delta_emit` / `patch_emit` → `cad_child_leaves_emit` (`$A/✏️editor/🎮️commands/🧱️object/🦀️.rs:36-41, 84-87, 110-113`), `addObject` and `duplicateObject` through `cad_transform_tool_emit` (lines 62, 148), `deleteObject` through `cad_child_leaves_emit` (line 131). Status: **adopted in source, unverified live**. The "gumball snaps back" claim needs a browser drag before it is trusted. Update the DEV note.
5. **Retained-audit oracle (missing).** `$defs.CadRetainedJobs` is absent from every cad schema file (grep over `$P` empty; `$A/🧬️schema/🔣️.json` has no such def). `bun ./📜️script.ts retained-audit` cannot compare anything. Fix: restore the def in the `🔣️.json` and regenerate the descriptor, or delete the oracle step if the retained jobs now live elsewhere.
6. **Wasm release source-size headroom (at risk).** The release boundary scan (`MIT-BESTAND-DEMONSTRATOR-CDN-REDEPLOY-READINESS/🔬️release-boundaries-after-cad-raw-law.md`, limit 4000 active lines) lists cad-release framework crates at or near the cap: `semio-framework-3d-brep-boolean` 4000/4000, `semio-framework-3d-brep-representation` 3999/4000, `semio-framework-3d-brep-native-registry` 3995/4000, `semio-framework-3d-brep-engine` 3981/4000, `semio-framework-3d-brep-construction` 3928/4000, `semio-framework-3d-brep-solid-transaction` 3970/4000. Any growth breaks the cad wasm release. Fix: split these crates by domain before the next cad feature lands.
7. **Framework 64-entry history ledger, no compaction (framework, open).** `ARTIFACT_HISTORY_LEDGER_CAPACITY` (DEV phase 2) saturates after about 30 committed interactions. cad mitigates by coalescing engagement steps (`$A/✏️editor/🎮️commands/🤝️engagement/🦀️.rs`, `engagement_emit` at line 22). The compaction itself is a framework fix not in `$P`.
8. **Framework echo cost (framework, open; cad side partly adopted).** Adopted in cad: `world_meshes_json_cached` (`$A/✏️editor/🎭️modes/✏️edit/🦀️.rs:238`), `cad_interaction_scope` (`$A/✏️editor/🪟️editor-and-interaction-scope/🦀️.rs:17`, wired at line 98). Still open and framework-side: three guest turns per pure hover, whole-surface republish of the paged mesh lane, redundant post-action refresh.
9. **17 `Unsupported` commit families plus 5 stopping interactions (missing).** Booleans, edits, lofts and sweeps, features, measures and anchor answer `Unsupported` (DEV phase 2). `interaction.call` mode choosers (`curve.construct`, `surface.construct`, `energy.energy.constructBasePlate`), `measure.area` (`kernel.query`) and `surface.extrudeCrv` (`assignExtrusionDistance`) stop at their first state. Not changed by source reading; still open.
10. **Engagement HUD `N selected` (unverified).** DEV phase 1 item 3 says `window_engagements` has no request context so the count shows 0 off the render path. Not re-checked in this audit.
11. **Native test debt (unverified).** DEV notes report 19 of 350 `semio-s-artifact-cad-cad --lib` tests failing (registry-less `artifact_app_laws::new_app`, store harness contracts, codec unknown-field law, byte-exact preview stamps, binary round trips). Not re-run here; the notes are the only evidence.
12. **Wrong error text (cleanup).** `$A/✏️editor/📤️media-export-job/🦀️.rs:20` says "Cad media pricing was cancelled". Should read "media export". Trivial, but user-visible in faults.

## Generic framework fixes from the BIM, FEM, sourcing and artifact-panel tickets

| Fix (from ticket) | Cad source status | Evidence |
|---|---|---|
| selectRow / domain-bound table (FEM fem3d-inspection-v3, BIM r3-recipe-ui §8) | **adopted for the tree** | Document tree is `PanelTreeBuilder::new(...)?.interaction_domain(CAD_PLAY_CONTROLLER_ID, CAD_INTERACTION_DOMAIN)` at `$A/✏️editor/📌️panels/🗿️artifact/🦀️.rs:174`; rows carry no per-row argument map (lines 52-61). No cad table surface was found; not checked exhaustively. |
| Viewer route producer | **unverified, no counterpart found** | `$A/👁️viewer/` has no route or producer symbols (grep empty). Not known whether cad's viewer needs one. |
| Controlled natural decoder for Open File (WELL-KNOWN-XLSX claude-xlsx-paged-decoder, PDF browser journey) | **missing** | See fix 1. `importCadFile` falls back to raw string on a parse error (`$A/✏️editor/🎮️commands/📥️io/🦀️.rs:31`). |
| operation_progress_controls per window (BIM r3-recipe-ui §9, PUZZLE io-progress-audit) | **missing** | See fix 2. |
| Presence declaration (BIM r1-explore-editor-viewer §presence) | **adopted** | Editor declares `type Presence = CadPresence` and `PresenceMutation` (`$A/✏️editor/🪟️editor-and-interaction-scope/🦀️.rs:60-61`), with local-root and peer retirement factories and a store disposer (lines 80-90). Viewer uses `NoPresence` (`$A/👁️viewer/🦀️.rs:85-86`). |
| Bilingual manifest label (BILINGUAL-PLUGIN-MANIFEST-LABEL report) | **partly adopted** | Extension bundles use `semio_plugin::LocalizedLabel::native(en, de)` (`$P/🧩️extensions/🏢️aec-building/🦀️.rs:95`, `📐️spatial-shape/🦀️.rs:33`, `🏛️aec-building-structure/🦀️.rs:73`, `🔥️aec-building-energy/🦀️.rs:65`). The artifact kind label is bilingual (`$A/🧬️schema/📸️snapshot/🦀️.rs:414`). The plugin-root label is not in `$P`: `🏭️bridge/🦀️.rs` has no label call. The stdio owner and hub composition live outside `$P`, so unverified. |
| Artifact panel holds only the artifact tree (ARTIFACT-PANELS-HOLD-ONLY-THE-ARTIFACT-TREE) | **adopted** | `$A/✏️editor/📌️panels/🗿️artifact/🦀️.rs:167-195` builds only window sections of tree items. The Inspection and Catalogue panels are separate files (`🔍️inspection/`, `🛍️catalogue/`), as the brief intends. |
| Tree closes over-page section with `+N` (DEV open item 2) | **missing** | See fix 3. |

## Files changed

None. Read-only audit. The only file written is this report. A temporary grep output under `/Users/ueli/t` was created and deleted.

## Not verified

- Live browser checks of any item (object mutations, hover, Open File, progress UI). The DEV notes are the only evidence for runtime claims.
- Native test and build results. Nothing was compiled or run.
- The sourcing and GET-FEM tickets were checked by keyword only, not read in full.
