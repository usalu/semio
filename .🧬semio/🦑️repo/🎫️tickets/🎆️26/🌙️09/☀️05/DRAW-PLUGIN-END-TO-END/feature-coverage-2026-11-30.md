# Draw Feature Coverage (2026-11-30)

**Bases used in the evidence column**
- [E] = `/Users/ueli/Documents/semio/✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`. The command folders are under [E]/🎮️commands. The plugin-root `🎮️commands` folder only holds `📌️.empty.md`.
- [B] = `/Users/ueli/Documents/semio/✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser`
- [T] = `/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END`

**Journey key:** "layers" = [T]/journey-layers-arrange-28.mjs, "tools" = [T]/journey-tools-keyboard-28.mjs, "io" = [T]/journey-io-viewer-28.mjs, "ab" = [T]/journey-ab.mjs (PDF export), "acc" = the acceptance journey [B]/🟦️.mjs, run via [T]/attest-draw-journeys-26.ts.

| feature | kind | rust test | browser journey | last status | evidence path |
|---|---|---|---|---|---|
| addLayer | command | yes, 2 src, add-layer tests (4 per matrix) | layers steps 40, 42, 43 | rows PASS; arg-less palette row has no execute control | [E]/🎮️commands/➕️add-layer ; [T]/layers-arrange-2026-11-28.md |
| dropLayerKind | command | 1 ref (command-laws) | layers step 43 (synthetic drop) | NEEDS RESTAGE, routing not in served bundle | [E]/🎮️commands/📥️drop-layer-kind ; [T]/layers-arrange-2026-11-28.md |
| moveLayer (layer row drag) | command | yes, move-layer tests (layer_drop_fixtures) | layers step 41 | NEEDS RESTAGE (row never reorders on served build) | [E]/🎮️commands/🚚️move-layer ; [T]/layers-arrange-2026-11-28.md |
| deleteLayer | command | 3 refs in editor tests | none (probe only: probe-panel-layers.mjs) | no browser assertion | [E]/🎮️commands/🗑️delete-layer |
| duplicateLayer | command | 2 refs | layers step 20 | PASS; " copy" suffix localized in third round, needs restage | [E]/🎮️commands/📋️duplicate-layer ; [T]/layers-arrange-2026-11-28.md |
| toggleLayerVisible | command | 1 ref | layers step 12 (via Inspection) | PASS | [E]/🎮️commands/👁️toggle-layer-visible |
| patchLayer (inspector field edits) | command | yes, 6 tests | layers steps 10–18 | PASS; 17b (two rapid edits) OPEN, intermittent | [E]/🎮️commands/🩹️patch-layer ; [T]/layers-arrange-2026-11-28.md |
| patchLayers (multi) | command | 2 refs | layers step 19 | PASS | [E]/🎮️commands/🧵️patch-layers |
| setSelectedOpacity | command | window-laws | layers step 11 | PASS | [E]/🎮️commands/🌫️set-selected-opacity |
| editSelection (Arrange Selection form) | command | yes, 17 tests | layers steps 20–25 | PASS (align, distribute, z-order, group, duplicate, delete) | [E]/🎮️commands/🎛️edit-selection ; [T]/layers-arrange-2026-11-28.md |
| editFill | command | 7 refs | none direct (fill set via patchLayer in layers step 14) | no direct browser step | [E]/🎮️commands/🎨️edit-fill |
| editPath (Node Edit, simplify) | command | yes, simplify tests (8 refs) | none | no browser step | [E]/🎮️commands/✏️edit-path |
| combineBoolean | command | yes, 3 tests | layers steps 26–27; tools | PASS (union, intersection, subtract, exclude) | [E]/🎮️commands/🔀️combine-boolean ; [T]/layers-arrange-2026-11-28.md |
| deleteSelection (Delete / Backspace) | command | yes, 4 tests | layers step 33; tools | PASS (undo restores; selection not restored, needs restage) | [E]/🎮️commands/✂️delete-selection ; [T]/tools-keyboard-2026-11-28.md |
| nudgeSelection (4 arrows) | command | yes, 6 tests | tools (arrow nudge, rapid nudges) | PASS in isolated runs; rapid-nudge flake on long en document | [E]/🎮️commands/🕹️nudge-selection ; [T]/tools-keyboard-2026-11-28.md |
| nudgeSelection Fast (Shift+arrow) | command | same folder | tools | same as above | [E]/🎮️commands/🕹️nudge-selection |
| importImage (PNG/JPEG via file open) | command | yes, 9 tests across admission/publication | tools (8x8 PNG via file chooser, then trace) | journey written; pass not recorded in newest report; 'file-import.envelope' bug fixed | [E]/🎮️commands/📥️import-image ; [T]/tools-keyboard-2026-11-28.md |
| importSvg | command | 0 in folder; deserializer has 34 names (io) | io section import-svg | implemented; browser pass not recorded | [E]/🎮️commands/📥️import-svg ; [T]/io-viewer-2026-11-28.md |
| exportDocument (palette) | command | yes, export folder tests (about 10 per matrix) | ab (PDF); io (PNG, PDF, SVG, JSON, TXT, archive) | see format rows below | [E]/🎮️commands/📤️export-document ; [T]/io-viewer-2026-11-28.md |
| setActiveExample | command | yes, command-laws:221, registered demo laws | acc (Demo boot, Blank switch) | Blank switch stalls (8/8, second replacement admission); en never reaches Blank | [E]/🎮️commands/🖼️set-active-example ; [T]/feature-matrix-2026-11-28.md |
| replaceDocument | command (internal) | every_command + wire | none | none | [E]/🎮️commands/📸️replace-document |
| loadDocumentJson | command (internal, hidden) | every_command + wire, load tests | none (not UI-reachable) | by design | [E]/🎮️commands/📄️load-document-json |
| commitDocument | command (internal) | every_command + wire | none | none | [E]/🎮️commands/📃️commit-document |
| engagementInput / engagementSubmit | command | command-laws, window config | none | none | [E]/🎮️commands/🧭️engagement-input ; [E]/🎮️commands/📤️engagement-submit |
| setCamera / setCameraZoom | command | 1 ref each (window-laws, command-laws) | editor: none; viewer: io section camera-wheel | viewer zoom PASS en/de | [E]/🎮️commands/📷️set-camera ; [E]/🎮️commands/🔭️set-camera-zoom |
| canvasPointerDown (tool dispatch: rect, pen, ellipse, line, polygon, trace, pan) | command | yes, 5 src; canvas-tool and utility-laws tests | acc (rectangle), tools | rectangle PASS; others PASS after admit_live fix (de 21/21, en 19/21) | [E]/🎮️commands/🖱️canvas-pointer-down ; [T]/tools-keyboard-2026-11-28.md |
| canvasPointerMove | command | 1 src + utility-laws | acc (rectangle drag), tools | PASS | [E]/🎮️commands/↔️canvas-pointer-move |
| canvasPointerUp | command | 1 ref + window-laws | acc (rectangle commits) | PASS | [E]/🎮️commands/⬆️canvas-pointer-up |
| canvasDoubleClick | command | 2 refs | tools (pen double-click commit) | fixed via lane ordering; en red in last run | [E]/🎮️commands/🖱️canvas-double-click ; [T]/tools-keyboard-2026-11-28.md |
| canvasCommitDraft (Enter) | command | 1 ref | tools (pen, polygon click-click-Enter) | PASS in de; en flaky | [E]/🎮️commands/✅️canvas-commit-draft |
| canvasEscape | command | 3 refs | tools (Escape clears; pen Escape cancels draft) | PASS | [E]/🎮️commands/🚪️canvas-escape |
| commands-2 (folder, purpose not verified) | command | 1 src | none | not assessed | [E]/🎮️commands/🪜️commands-2 |
| dropOnLayerTree | command | 1 src | layers step 43 | NEEDS RESTAGE | [E]/🎮️commands/🪂️drop-on-layer-tree |
| selectDirect | utility | yes, 5 tests (footprint, paint) | tools | PASS | [E]/🪛️utilities or [E]/✏️editor… utility-laws ; [T]/tools-keyboard-2026-11-28.md |
| selectMarquee | utility | yes, 6 tests | tools | PASS (selects 8; sat fault fixed) | [T]/tools-keyboard-2026-11-28.md |
| selectLasso | utility | yes, 9 tests | tools | PASS | [T]/tools-keyboard-2026-11-28.md |
| editNodes | utility | 7 refs, no named test | tools (node drag, one mod+z) | PASS en and de | [T]/tools-keyboard-2026-11-28.md |
| pen (path draft) | utility | yes, 2 tests | tools (click-click-Enter, double-click commit, Escape cancel) | flaky, committed in 2 of 3 runs before fix; de PASS after fix | [T]/tools-keyboard-2026-11-28.md |
| shapeRect | utility | yes, 10 tests | acc (drag, undo) | PASS | [B]/🟦️.mjs ; [E]/🧪️tests/🔬️canvas-tool |
| shapeEllipse | utility | yes, 8 tests | none directly (tools journey covers gesture class) | commits after admit_live fix; no ellipse assertion | [T]/tools-keyboard-2026-11-28.md |
| shapeLine | utility | 3 refs, utility-laws only | none directly | commits after fix; no assertion | [T]/tools-keyboard-2026-11-28.md |
| shapePolygon | utility | yes, 4 tests | tools (click x4, Enter) | PASS in de, flaky en | [T]/tools-keyboard-2026-11-28.md |
| booleanCombine (utility arm) | utility | 2 refs | tools (arms only; result via combineBoolean) | arms PASS | [T]/tools-keyboard-2026-11-28.md |
| trace | utility | yes, 25 tests | tools (no source = nothing; after PNG import = trace layer) | trace-after-import not confirmed in a run | [T]/tools-keyboard-2026-11-28.md |
| transformMove (Pan) | utility | 2 refs + viewer camera tests | tools (pan drag) | PASS after fix | [T]/tools-keyboard-2026-11-28.md |
| Undo mod+z | keyboard | semantic undo tests | acc, tools, layers 34 | PASS | [B]/🟦️.mjs ; [T]/tools-keyboard-2026-11-28.md |
| Redo mod+shift+z | keyboard | undo/redo laws | tools, acc | PASS | [T]/tools-keyboard-2026-11-28.md |
| Copy / Paste / Cut (mod+c/v/x, Actions pane) | keyboard/clipboard | 3 rs in 📋️clipboard + runtime tests (32 refs) | layers 30–32, acc | PASS (cross-layer paste keeps style) | [E]/📋️clipboard ; [T]/layers-arrange-2026-11-28.md |
| Arrow and Delete keys | keyboard | see nudge and deleteSelection | tools, layers 33 | PASS | [T]/tools-keyboard-2026-11-28.md |
| Layers panel (framework.panel.artifact) | panel | 2 of 6 files, 12 tests per matrix | layers 00–06, 40–44 | 35/36 pass; tree range-select fixed; drag and drop-layer need restage | [E]/📌️panels/🗂️layers ; [T]/layers-arrange-2026-11-28.md |
| Catalogue panel | panel | 10 tests | layers 42, acc (opens) | PASS for listing; drop route needs restage | [E]/📌️panels/🛍️catalogue |
| Inspection / Properties panel | panel | yes, 15 tests | layers 10–19 | PASS; 17b intermittent | [E]/📌️panels/🔍️properties |
| Actions / command panel (footer forms) | panel | none located | layers (openCommandForm helper) | used by journeys, works | [T]/command-panel-28.mjs |
| Clipboard fragment | format/feature | yes, 3 rs in 📋️clipboard | layers 30–32 | PASS | [E]/📋️clipboard |
| Edit mode layout (single canvas + panels) | layout | 1 rs test | acc boot | PASS | [E]/🎭️modes/✏️edit |
| Viewer mode switch | mode | 3 of 9 files in 👁️viewer | io section viewer-enter; viewer-journey-26.mjs | PASS en/de (viewer-26.md) | [T]/viewer-26.md |
| Viewer setCamera (pan, wheel zoom) | viewer | yes, camera tests | io viewer-camera-wheel | PASS en/de (en predicate fixed) | [T]/io-viewer-2026-11-28.md |
| Viewer host-only verbs (pointer, drag, drop) | viewer | yes, declared-action tests | io viewer-host-only | PASS, bit-identical extent | [T]/io-viewer-2026-11-28.md |
| Viewer read-only refusal | viewer | viewer unit | io viewer-readonly | PASS | [T]/io-viewer-2026-11-28.md |
| Viewer Export Document (archive) | viewer | viewer unit | io viewer-actions-export | PASS; PNG/PDF/SVG not in viewer (parity gap) | [T]/io-viewer-2026-11-28.md |
| Viewer example switch and editor restore | viewer | none | io viewer-example-switch, editor-restored | FAIL en (never reaches Blank), de cascade | [T]/io-viewer-2026-11-28.md |
| Example: Demo | example | 1 rs (registered demo) | acc boot (emblem layer) | PASS; load about 130 s | [E]/📚️examples ; [T]/feature-matrix-2026-11-28.md |
| Example: Blank Drawing | example | registered_blank test | acc switch | stall, FAIL in en | [T]/feature-matrix-2026-11-28.md |
| Example: No example (UI option) | example | none | none | no assertion | [B]/🔣️.json |
| Locale en | i18n | yes (labels, status) | acc en, io, tools, layers | PASS on most rows | [T]/layers-arrange-2026-11-28.md |
| Locale de | i18n | yes (de laws) | acc de, tools, layers | tools 21/21, layers 33/35 | [T]/tools-keyboard-2026-11-28.md |
| Sync folder card (attach, detach, saved status) | host feature | none in Draw | acc (attach, detach, reattach) | PASS per folder-binding-2026-11-24.md (older) | [T]/folder-binding-2026-11-24.md |
| Reload restore (persisted replay) | persistence | yes, drawing_document_catalog_replays_persisted_history | acc reload | PASS; selection-after-undo needs restage | [T]/layers-arrange-2026-11-28.md |
| Undo across reload | persistence | none located | none | OPEN | [T]/feature-matrix-2026-11-28.md |
| Export PNG (width, height, transparent) | format | yes, 16 names | io png-default, sized, transparent | FAIL: no download in 280 s (2026-11-28); not re-run | [T]/io-viewer-2026-11-28.md |
| Export PDF 1.4 | format | yes, 15 names | io export-pdf; ab (PDF) | PASS (en and de) | [T]/io-viewer-2026-11-28.md ; [T]/journey-ab.mjs |
| Export SVG | format | yes, 37 names | io export-svg | FAIL in browser (fractional rgb); integer fix applied, not verified | [T]/io-viewer-2026-11-28.md |
| Export JSON (rfc8259) | format | 5 names (per matrix, before fix) | io export-json | implemented, not verified in a run | [T]/io-viewer-2026-11-28.md |
| Export TXT | format | owed law, not run | io export-txt | implemented, not verified | [T]/io-viewer-2026-11-28.md |
| Export DXF R12 | format | owed law, not run | none | FAIL: not offered; media-table fix applied, unverified | [T]/io-viewer-2026-11-28.md |
| Export DWG AC1018 | format | owed law, not run | none | same as DXF | [T]/io-viewer-2026-11-28.md |
| Export archive (.semio-archive) | format | archive laws | io export-archive | PASS (independent reader) | [T]/io-viewer-2026-11-28.md |
| Export vector port and pack (artifact:out) | format | yes, pack and port laws | none | no browser check | [E]/🖥️play-app |
| Import archive (round trip) | format | archive tests | io import-archive-roundtrip | PASS | [T]/io-viewer-2026-11-28.md |
| Import foreign files (svg, txt, json) | format | none | io import-foreign-refused | PASS as refusal (archive only) | [T]/io-viewer-2026-11-28.md |
| Import SVG (deserializer) | format | 34 names in io SVG deserializer | io import-svg (section written) | implemented; browser result not recorded | [T]/io-viewer-2026-11-28.md |
| Import PNG and JPEG (importImage) | format | 9 tests | tools (file chooser) | fixed envelope bug; run not recorded | [T]/tools-keyboard-2026-11-28.md |
| Import JSON / pack (loadDocumentJson) | format | yes, fixture tests | none (hidden) | by design | [E]/📄️load-document-json |
| PNG and PDF memory funding (large export and importSvg stalls) | infra | none | none | not confirmed; diagnostic pending | [T]/png-importsvg-funding-2026-11-29.md |
| Guest boot and paint | runtime | yes, canvas window ownership runtime | acc boot (orange pixels) | PASS | [E]/🖥️play-app |
| Job cancellation | runtime | job-funds, 17 pass | none | older report | [T]/feature-matrix-2026-11-28.md |
| Returned-read pump (export read) | runtime | export tests unit:175 | none | STALL, open | [T]/returned-read-pump-2026-11-29.md |
| Final component attestation | verification | n/a | attest-draw-journeys-26.ts (en, de) | NOT RUN; check-only passed on earlier receipt fcc8e11c... only | [T]/attestation-26.md |
| Native test gate (cargo) | verification | 201 pass / 54 harness failures (2026-09-18) | n/a | latest runs blocked: E0050 compile error in in-flight peer change, 2026-11-30 | [T]/draw-native-tests-2026-11-28.md |
| TypeScript test gate | verification | n/a | n/a | 824–832 tests, tsc 0 errors (2026-11-26) | [P]/📦️packages/🟦️typescript |

**Summary of latest status (newest reports first)**
- Native tests (draw-native-tests-2026-11-28.md, last entry 2026-11-30 03:15): cargo runs fail to compile in peer-edited code. Nothing newer is green.
- Browser, tools (2026-11-28): gesture fault fixed; de 21/21, en 19/21. Flakes: pen double-click and rapid nudges on the accumulated en document.
- Browser, layers (2026-11-28): 33/35 de, 31/36 en on the dev server. Open: 17b, drag reorder, catalogue drop, selection restore, undo-of-delete, all waiting on a restage.
- Browser, io and viewer (2026-11-28): PDF, archive, archive import, viewer mode, camera, read-only refusal pass. PNG and SVG fail; DXF, DWG, TXT, JSON, importSvg have fixes or implementations not yet verified.
- Attestation (2026-11-26): no final-component acceptance run yet.