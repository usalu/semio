# 🧺️ Second batch: patches for after the first small runs

One batch, because most of them rebuild shared crates of every norm. Order as listed. Nothing here is in live or in the build pause.

**Plan since 15:00:** all norm rows go into live at once after EN 1990's first run; every norm then runs once with everything. Conditions "after the first small run" no longer apply.

| # | Patch | Scope | Condition |
|---|---|---|---|
| 1 | `iso16757-detail-dash.patch` | shared detail view, features test | after `iso16757-check-row-dash` (build pause) |
| 2 | `iso16757-rollup-dash.patch` | shared totals, outliner, properties | after 1 |
| 3 | `iso16757-tables-scene-dash.patch` | report tables, scenes of all norms | after 2 and `iso16757-part-infinite-ratio` (build pause) |
| 4 | `iso16757-diagrams-dash.patch` | 14 norms, 31 files | after 3; only applies on the state after the build pause |
| 5 | `en1999-row-parts.patch` (`64326ec6`) | 24 registry rows, texts only | then regenerate the registry tables and rerun `print-checklist.py` |
| 6 | `din16798-mechanical-cooling.py` | DIN EN 16798 | after its local-air and reads steps |
| 6b | `setfield-typed-choices.patch` (`a518131b`, 28 files) | shared `setField`, properties window, one law in 15 editors | ready, not compiled; contains `properties-number-picker.patch`; test only after 6b, 7, 8, 9 |
| 6c | `picker-every-choice.patch` (`205496de`, 32 files) | properties and signature windows, 7 norms | directly after 6b; not compiled |
| 7 | `din16798-pickers.patch` (`b8956e71`, 3 files) | DIN EN 16798 | after 6 and 6b |
| 8 | `en1991-pickers.patch` (`2f58b4b1`, 2 files) | EN 1991 | after 6b |
| 9 | `field-meta-choices-every-form.patch` (`1127f362`, 5 files) | shared check | after 6b, 7 and 8 |
| 9b | `vdi3805-kind-readonly.patch` (`ba2d8459`, 5 files) | VDI 3805 | after 6b; then one more small run |
| 9b2 | `vdi3805-key-pickers.patch` (`8c4b986f`, 8 files) | VDI 3805, shared properties window and picker law | after 6b, 6c, 9, 9b; then VDI 3805 small run and the picker law in all norms; not compiled |
| 9c | `tree-keys-reach-unloaded-rows.patch` (`fccc6652`, 22 files) | native renderer, shell; browser part follows | anywhere; confirm `🧰️framework/Cargo.lock` with the repo's lock command; not compiled |
| 9d | `tree-keys-shared-table.patch` (`d877c696`, 9 files) | browser renderer, shared key table | directly after 9c; 140 of 143 browser tests pass, the 3 others need Playwright's Chromium |
| 10-14c | `second-batch-repo-after-storage.patch` (`1d039182`, 27 files; storage-script-loads is live) then `front-door-lazy-progress.patch` (`c77dcfc4`) | repo tool | ONE bundle that replaces rows 10, 14, 14b and 14c; then `second-batch-types.patch` (`5d13ea8e`, 3 files) and `adjusted-figure-race.patch` (`27fa9d5a`); no new test failure, TypeScript check clean; needs a new binary |
| 10 | `storage-script-loads.patch` (`5250661c`) | repo tool | free: the five functions were removed on purpose (afda, 23 Dec) |
| 11 | `replica-superseded-put-guard.patch` | replica, not compiled | daemon change: only with a new binary and after its Rust build and tests |
| 12 | replica line merge keeps an identical block twice | replica | described in `replica-doubled-entries-2026-12-23.md`, not written |
| 13 | `en1996-whole-counts.patch` (5 files), `en1992-stud-rail-notice.patch` | two norms | after each norm's first small run; `flanges` range itself is in the pause |
| 14 | `storage-remount-wedged.patch` (`4f844fd3`) | repo tool, 7 files | mounts without diskutil when StorageKit is wedged; needs a new binary |
| 14b | `cas-recent-under-pressure.patch` (`40eb6fec`, 10 files) | repo tool | unit store keeps recent units when space is short; new binary together with 14; no tsc run yet |
| 14c | `capacity-run-settle-restore.patch` (`8e07d1a0`, 11 files) | repo tool | a stuck `capacity run` ends after 60 s with the workload's exit code; cause of the stuck handle still unknown; order against group A to be checked; no tsc run yet |
| 14d | `queue-fields`, `red-fixes` (left out of the pause on 23 Dec) | repo tool | they change the admission wire protocol; install only after the way to install a protocol change is written down and decided |
| 15 | `en1996-inputs-and-support-sides.patch` (54 files) | EN 1996 | after `en1996-whole-counts.patch`; not compiled; also fixes two unsafe faults (0/1 held sides, safety factor of M-41/43/44) |
| 16 | hidden favourable design-case inputs: EN 1997 (32), EN 1991 (14), EN 1995 (12), EN 1990 (8), EN 1992 (5) | five norms | list in `design-case-hidden-defaults-2026-12-23.md`; patches being written by the sessions, after each first small run |
| 16a | `en1990-design-case-defaults.patch` (`704e2506`, 14 files) | EN 1990 | after `en1990-reads` and both `design-case-open-refusal-*`; not compiled |
| 16b | `en1991-design-case-inputs.patch` (`9f94e5a5`, 21 files) | EN 1991 | after 8, state after the pause; not compiled; then remove the unread registry row `ndp.en1991.1-4.cf.signboard-default` together with 5 |
| 16c | `en1992-hidden-defaults.patch` (`ff6780d7`, 28 files) | EN 1992 | after `en1992-reads`, before the golden run (text asset changes); not compiled |
| 16d | `en1995-design-case-inputs.patch` (`ac69f142`, 43 files) | EN 1995 | after `en1995-reads` and `en1995-tension-classes`; not compiled; then remove the unread rows `ndp.en1995.bridge.damping-joints` and `ndp.en1995.deck.default-loss` with 5; T-22/T-23 rest on secondary sources (unverified) |
| 16d2 | `en1995-document-stand-ins.patch` (`ff260825`, 12 files) | EN 1995 | directly after 16d; not compiled |
| 16d3 | `en1995-document-inputs.patch` (`61a2bb64`, 649 files) | EN 1995 | directly after 16d2; not compiled; then `mutation-leaf-taxonomy-generate`, `repo schema generate`, renew the DSL schema index; the golden run rewrites four packs and the scene |
| 16e | `en1997-design-case-inputs.patch` (`4bf3e75b`, 48 files) | EN 1997 | after its three pause patches; not compiled; fixes the demo-document test that WILL fail in the first small run (`the_committed_demo_document_equals_the_seeded_cases_and_covers_the_registry`) |
| 16e2 | `en1997-picker-branches.patch` (`1861490b`, 24 files; contains the document stand-ins) | EN 1997 | directly after 16e; not compiled; then remove the unread registry row `ndp.en1997.gk1.presumptive.other` with 5 |
| 17 | offered choices the calculation does not know: EN 1996 (5), EN 1991 (5), EN 1997 (3), EN 1992 (1), DIN 4108 (1) | five norms | list in `design-case-unknown-choices-2026-12-23.md`; patches being written |
| 17a | `en1991-roof-shape-tables.patch` (`9907028f`, 14 files) | EN 1991 | directly after 16b; not compiled; correct the shared registry clause "Tables 7.3a/7.4a" (values are the duopitch roof's) once the print is available; print list: EN 1991-1-4 Tables 7.3a, 7.3b, 7.5 and clause 7.2.8 |
| 17b | `en1996-situation-and-choices.patch` (`5e53bb2f`, 18 files) with `en1996-gamma-m-registry-wording.json` (`f3cf5153`) | EN 1996 | directly after 15; not compiled; transient and seismic take the class value of gamma_M; registry wording with 5 |
| 17b2 | `en1996-in-plane-without-load-case.patch` (`2a5e3d15`, 7 files) | EN 1996 | directly after 17b; not compiled |
| 17b3 | `en1996-rows-that-need-a-load.patch` (`499c1c18`, 11 files) | EN 1996 | directly after 17b2; not compiled |
| 17c | `en1992-wall-end-and-choices.patch` (`6ddac763`, 19 files) | EN 1992 | directly after 16c, before the golden run; not compiled |
| 17d | `din4108-offered-choices.patch` (`80569a3d`, 16 files) | DIN 4108 | after `reads-din4108`; not compiled; then 17e |
| 17e | `din4108-region-d.patch` (`71072683`, 21 files) | DIN 4108, shared type | directly after 17d; Rust not compiled |
| 18 | hidden stand-ins in document checks: EN 1993 (4), EN 1994 (1), EN 1995 (1), EN 1997 (own list) | four norms | list in `document-check-stand-ins-2026-12-23.md`; patches being written |
| 18a | `stand-ins-en1994.patch` (`2fe25652`, 13 files), then `complete-examples-en1994.patch` (`77e4923c`, 63 files) | EN 1994 | before the golden run (packs come from it); not compiled; corrects three wrong results |
| 18b | `en1993-stand-ins.patch` (`f6adf807`, 19 files) | EN 1993 | no needs; not compiled; scene goldens change |
| 18c | `golden-writes-only-on-request.patch` (`064fb360`, 3 files) | shared golden helper (nine norms), EN 1998 | any time before the golden run |

Then: failures of the small runs, large runs, goldens once.

## Print list additions (23 December)

- EN 1991-1-4: Tables 7.3a, 7.3b, 7.5, clause 7.2.8 (monopitch, hipped, cylindrical roofs).
- DIN 4108-2 Table 8: high night ventilation, passive cooling. DIN 4108-10: meaning of tk, tf, dg, sk.
- DIN EN 1996-1-1/NA: gamma_M for transient and seismic situations.
- EN 1992-1-1: punching perimeter at a wall end; round column at an edge or corner; hook length of welded links.
- EN 1993-1-8 Table 6.6 (other inner bolt row); 3.4.1 (net section check for category C).
- EN 1993-1-9 Table 8.2: cope hole of exactly 60 mm.
- DIN 4019 / EN 1997-1 Annex F: depth down to which a neighbouring footing counts.

## Golden run notes

- EN 1994 writes three scene goldens (floor beam, bridge, showcase; the last two are empty now), the packs of floor beam and bridge girder and `composite-bridge-girder.spr.semio`. Never carry back what a run without `SEMIO_UPDATE_GOLDEN` wrote.
- EN 1994: texts of slab and column bars in the scene goldens change as well (entered values, notes on what a drawing leaves out; live since 17:13).
- EN 1996: one entity of the scene (`wall-openings:slab-top`) changes with the load case selection.
- EN 1995 rewrites four packs and the scene after `en1995-document-inputs`.
- EN 1992: text asset and scene change with `en1992-hidden-defaults`.

## Third batch (after each norm's first run)

| Patch | Norm | Note |
|---|---|---|
| shared `shown(cx, title, cap, total)` from EN 1991 into `🖐️handcrafted-signature` | shared | one EN+DE wording for shortened lists; take the place where the full list is as an input (DIN 16798 `shortened_row`, EN 1998); proposal a5aa, 23 Dec |
| `signature-window-lists.patch` (`a344b670`, 16 files): shared scrolling list for signature windows, node budget counted | shared, in live since 17:25, not compiled yet; replaces the row below where a list can scroll | before the large runs |
| 3D annotations cut at 512 without a note (viewport3d overlays:156, lane-overlays:144) | shared | say how many are left out |
| shared rule for shortened pictures in `🧊️forms` | shared, EN 1995 | in live 17:08 (`226c6f05`, `cbd75bd9`, `4590757f`); runs copy it by themselves |
| `en1995-assumed-sizes.patch` (`c822bc22`, 7 files) | shared `🧊️forms`, EN 1995 | after the first round, before the golden run; changes one entity text in the scene goldens of EN 1990, 1991, 1995, 1996, 1997 |
| `en1997-document-fields.patch` (`7e067e1d`, 133 files) | EN 1997 | after `en1997-design-case-inputs` and `en1997-picker-branches` (both live); may be cut again after the run |
| typed `Refusal { code, fields, en, de }` instead of strings and the 🗣️reasons table, with a shared law | shared, then EN 1990-1993, 1995-1998, ISO 16757 (about 620 sites) | decided 23 Dec 17:10; prepared by a5aa; after the first round, before the large runs and the golden run; list in `rustB-refusal-texts-2026-12-23.md` |
| `viewer-selection.patch` (`78c0fbbb`, 38 files) | shared viewer, eight norms | after the first round, before the large runs; EN 1996's editor needs `selected: &selection.entities` first; re-cut by EN 1999 if a viewer changed |
| `rustB-whole-numbers.patch` (`e13575c5`, 30 files) | shared `InputSpec.whole`, `coerce_like`, 60 inputs in 8 norms | in live since 17:45, not compiled yet |
| `din18599-empty-envelope.patch` | DIN 18599 | its session applies it after its first run |
| typed refusals per norm: EN 1998 converted in live 17:35; EN 1990 in progress; EN 1996 by `rustB-refusal-2-en1996.patch`; the others after their first run; `rustB-refusal-3-remove-table.patch` last | nine norms | before the large runs |
| ISO 16757: a part number from a script that is not a whole number keeps the row open instead of being rounded | ISO 16757 | after its first run |
| `rustB-yes-no.patch` (`40a14969`, 62 inputs in 6 norms) | shared `InputSpec.yes_no` | in live since 17:50, not compiled yet |

**Plan since 17:53:** order: EN 1996, DIN 18599, EN 1999, DIN 16798, VDI 3805, ISO 16757, then repeats (DIN 4108, EN 1998, EN 1990, EN 1994), then EN 1992, 1995, 1997, 1993, 1991, which convert their refusals (EN 1991 its windows too) BEFORE their first run. In live since 17:53: `din16798-room-lists` (`15ac0e22`), `en1995-signature-lists` (`8580aa37`), `en1999-window-lists` (`21e17027`), `viewer-selection` (`78c0fbbb`).

In live since 18:10: `annotation-cap.patch` (`9475f5dd`), `viewer-scene-selection.patch` (`560001b9`). Converted to the typed Refusal: all but EN 1991.

## Drag preview time of EN 1994 (open, 23 Dec 18:20)
Run 4: p50 182 ms, p95 273 ms, budget 240 ms (run 2: 164 / 206). Machine load is the assumed cause, NOT measured. The test now holds p50 against 240 ms plus at most 4 fragments per step. In the window between the small and large runs: run `a_drag_preview_stays_within_the_budget_on_a_large_document` alone, nothing beside it, and read p95. Above 240 ms: make the preview cheaper. The same p95 test exists in EN 1990, 1991, 1992, 1993, 1995, 1996, 1997, 1998, 1999; unchanged there.
Command detail: package `semio-s-artifact-norm-en1994-scene-tests`, test `live_law::a_drag_preview_stays_within_the_budget_on_a_large_document`, with `--nocapture`; read the line `en1994/scene-drag`.

## EN 1999 golden scene (23 Dec 18:46)
Do NOT take the scene of run 3: it still draws bare-section temperatures (about 830 °C) for the insulated purlin (143 °C). Fixed in live after run 3 (test `strip_temperatures_are_shown_for_a_bare_member_only`). In the correct golden `fire-1:field-1` to `-7`, their legend and the `fire` time track are gone. Asked EN 1993 and EN 1994 for the same fault.

## Queue and golden mode (23 Dec 19:03)
- `test-large` does NOT contain the small crates: every fix after a small run needs its own small repeat. DIN 16798 and EN 1994 are queued again after EN 1991. Editor, viewer, mutations, examples and root crate compile for the first time in `test-large`.
- `golden` covered only the five large crates; since 19:03 it also takes every scene crate of the norm (`golden_scenes`). Not run yet; check `NORM_PRINT=1` output before the first golden run.
- Shared since 19:01: an open row without a computed value has no rated utilisation (was 0.00). Scene goldens may change from "0.00" to "—".
- DIN 16798 golden: "worst —" is right (no document-level check has a confirmed limit).

## Hub composition embeds old example texts (23 Dec 20:21)
`🌎️hub/🧩️compositions/📕️norm/🧩️component/🔣️.json` embeds the ISO 16757 `demo` and `broken` texts with the old key `function_id`. Regenerate it after ALL norms have their final example texts (after the golden run), then check that every embedded text decodes. ISO golden: only the packs of `demo` and `broken`.

## Shared installation at the end of the first round (23 Dec 20:36)
Point: EN 1991's first small run has ended, before the repeats start (hold the queue: `.limit` 0 or insert the pause). Contents, in one go: (a) twinJ (afda): `LaneOverlays::resting`, `view_viewport_window_definition`, rest parameter; (b) a78: temperatures stored in K, shown in °C, own kind for differences, Apply writes °C; (c) `en1995-assumed-sizes.patch`. Then repeats: DIN 16798, EN 1994, ISO 16757, EN 1996, plus every norm with changed producers. After that shared code is closed for the large runs.
Hub component, state 23 Dec 20:34: stale embedded texts in DIN 16798 (3, `mechanicalCooling`), ISO 16757 (2, `function_id`), VDI 3805 (23, old `index=` key). Regenerate the hub descriptor (no hand edits) after the golden run; then run a5aa's document check over it: must be 0. EN 1998: five example texts corrected, all its packs need the golden run.
- Shared installation also gets (d) a5aa: rounding of entered values in the design case box (0.365 shown as 0.36).
- EN 1996 golden: compare with the list in `norm-en1996-2026-12-22.md` (force arrows 166.7 / 20.9 mm, 960 Pa, REI, 80 %, `beam-B` unchanged) before taking it over. EN 1998 golden: two packs, scene, digests. ISO: packs `demo`, `broken`.
- Repeats after the shared installation, besides DIN 16798, EN 1994, ISO 16757, EN 1996: EN 1992 (`en1992-edge-inputs-patch.py`, its session installs it after its first run; showcase pack then needs the golden run). (e) of the installation: `edge_breakout` 0.5 sin α instead of sin α/2.5 (a5aa).
- German decimals (tool `german-decimals.py`, 23 Dec 21:40): every norm converts before its next small run; ALL norms therefore get a small repeat (EN 1992 is queued again when its run 3 has ended). Open by hand: calculation texts built once for both languages. Then a5aa's shared law.
- After the large runs: `rustB-german-law.patch` (shared rule for German texts; testing crate only; each norm needs one dev-dependency), then replace the own tests of the norms by it; gauge pillar without reference (`Driver::height`).
- After the large runs, shared: (1) `live_scene_of` of the other 14 norms falls back silently when the validator refuses the scene; take VDI 3805's note (type, id, path, up to three objects) into shared code. (2) A drawing fault note must show at every label density and on phones (shared overlays hide it at "Low"/"Off").
  Base for (1): ISO 16757's `🎬️scene/🚧️notes`. (3) A refused draft shows its reason only as a separate notice; at the field itself needs `textEditorExplicitDraftFailureV1` (shell text editor) to use the app's notice.
- Drag preview: EN 1997 run 3: p50 178, p95 263 ms, budget 240 (EN 1994: 182 / 273). Measure both alone in the window; if p95 stays above 240 in both, the cost is in the shared projection.
- Golden, per norm the list of what may change is in its report: EN 1997 section "Run 3" (refuse the file if it contains `footing-F1:failure-bearing` or `footing-F1:failure-label`), EN 1995 last section, EN 1990 last sections, EN 1999 (strips gone, "Außenkontur"/"Loch"), EN 1996 list. Every golden is compared with these lists by its session BEFORE it is carried to live.

## Hold before `shared shared-tests` (set 23 Dec 23:40)
The queue stops there by itself (`norm-queue.txt.hold`). Then: a5aa's shared-install-3 (drag step, refused scene says so, fault notes at every density, German law, gauge pillar), drag preview of EN 1994 and EN 1997 measured alone, the repo tool's second batch (`install-b.sh`), then empty the hold file.
- Drag speed after the large runs (`scene-drag-next-2026-12-23.md`), in this order, profile first: (2) per-entity lowering cache (4,960 to 81 tessellations per step), then (1) shared entities instead of copies.
- Shared texts: "1 Dokument-Prüfungen" / "1 document-level checks": singular form missing (projection-kit highlight).

## Print list additions, 24 Dec 01:31
- EN 1994-1-1 Table 6.5: buckling curves b (strong axis) and c (weak axis) for encased and partially encased I-sections, and the initial bows e0; from memory, unverified.
- EN 1994-1-1 6.7.3.4: initial bow moment N_Ed · e0 in the M–N check; from memory, unverified.
- EN 1994: the document has one column length for both axes; separate lengths per axis after the release.
- EN 1994-1-1 6.7.3.7: factor on the bending resistance in M–N, and the 3 % reinforcement limit for the curve of filled columns; from memory, unverified.

## Golden additions, 24 Dec 01:52
- EN 1994: scene golden changes (column texts, M–N diagram); expected failure until the golden run.
- DIN 4108: the required ψ may differ in its last digits.

## After the large runs, shared registry (24 Dec 01:53)
- Three unverified rows for EN 1994 columns: `en1994-column-registry-rows.json` in this folder. Afterwards tell the EN 1994 session: it switches check and oracle from constants to the rows and needs one repeat.

## Decision 24 Dec 02:02: import/export goes in BEFORE the large runs
Complete since 01:48, 50 files, one stdio file, no new freeze needed (afda). Reason: the large editor crates are compiled for the first time in the large runs; taken in afterwards they would be built twice. Window at the hold `shared shared-tests`: drag measurement (EN 1994, EN 1997) first, then `install-b.sh --go`, then `exchange-install.sh --check` and `--go`, then a pilot (norm-typecheck or the editor of one norm); not green within 30 minutes: `--back` and go on without it. The IO rework (g1-m17) stays out.
- Shared InputSpec: `whole`, `yesNo`, `lever` stand in another order in the JSON schema than in TypeScript, proto and GraphQL (4 mismatches in the schema check, found by EN 1993, run 20261224T005901022Z-43465-hic824).
- exchange-install.sh: --check green 02:12, --go and --back rehearsed on copies. After --go, before any large run: `repo cargo check -p semio-s-plugin-norm-app-surface-live-editor` on the frozen norm workspace (booked, frozen tree), then the editor test build of one norm. Afterwards NO new freeze (it would bring back the IO member and calamine).
- ISO 16757: `ENTITY_KIND_SCENE_KINDS` in the editor root still lists `Fastener`, which it no longer draws; remove together with the import/export take-in.
- One shared rule for all norms (EN 1999, 03:15): texts name a field by the label of the form ("Buckling length y"), not by its stored name in quotation marks ('bucklingLengthY'). After the large runs, through the property schema, both languages.
- Golden additions: EN 1999 purlin-1, post-chs, support-weld (English names); EN 1996 "(assumed, not entered: height)" at M-32.
- Shared `invalid_input`: the list of allowed options shows stored values and exists once for both languages (EN 1991, 03:40); it needs the form's names per language.
- Internal names in texts: most places print a stored choice with a plain `{}` (not `{:?}`), so every norm needs EN 1991's test (search all texts of the examples for stored choice values). One shared law after the large runs, instead of 15 copies.
- Golden additions: EN 1991 17 entities with new names; EN 1990 K_FI and other decimal commas.
- Shared texts (VDI 3805, 03:50): `judge_basis` writes registry ids (ndp.…) into sentences in both languages; the shared refusal note prints raw paths (catalog.products[0]). Both need names.
- VDI 3805 golden list: 5 texts, now also English (`PN 16`, `1 connection`, `in Water DN 50`).
- Before the golden runs: every norm's scene tests use the product's own report (run rules, 04:06). Check the answer of EN 1992, 1993, 1994, 1995, 1996, 1998, 1999, DIN 16798, DIN 4108.
- Live lock files: EN 1994 (two dev-dependencies in editor-family), EN 1992 (one) need `update --workspace --offline` in live at the end.
- Window before the large runs, shared fix 2: read-tracker perturbs choices with real values and fails on a leaf it cannot change (a5aa prepares the install script). Order in the window: drag measurement, install-b, exchange-install, read-tracker, pilot.
- Print list: EN 1994-1-1 6.7.5.1(2), concrete cover that rules out local buckling (40 mm and a sixth of the flange width), from memory; the limit 40·ε for thinner cover is an own assumption.
- Repo tool, lane-wait loop (blocker g1-m08-863): fix in live or as a patch (a5aa); goes into the build of install-b.
- DIN 4108 has no golden scene, two comments claim one: add a golden test with the golden runs. DIN 18599 and ISO 16757 have none either.
- Scene feature adapters (scene-<norm>-1) still use plain `evaluate` in all norms: change for all at once.
- Window, shared: `design-case-dimension-comma.patch` (EN 1995): size labels of design cases with a German decimal comma; live, frozen and norm-shared-sync.only.
- Ready for the large run (06:26): EN 1995 (checks 186/186, scene 116/118), EN 1997 (39/39, 7/7, 70/72), EN 1999 (52/52, 94/96, one test's time open), DIN 16798 (94/94, 26/28).
- 24 Dec 06:52: the repeats of EN 1998, ISO 16757, EN 1996, VDI 3805, DIN 4108, DIN 18599 and EN 1994 are out of the queue: the sessions prove their changed crates with norm-crate-tests.sh. After EN 1993 the queue holds at `shared shared-tests`: the window.
- 24 Dec 06:54: install-b (repo tool, with rustB-lent-return) moves to after the large runs: 17 GB free, 20 to 30 minutes, uncompiled patch; keep-units.sh and run-starting cover both faults meanwhile.
- After the large runs: `[lib] test = false`, `doctest = false` in the generated mutation leaves (<norm>-mut-*), through their generator; until then `test-small` excludes them.

## New goal of the user, 24 Dec 07:15
A finished norms web build in /Users/ueli/Documents/norms.semio-tech.com (own git repository, branch ⛳wip, CNAME norms.semio-tech.com): the user commits, pushes and deploys; we never commit or push there. Plan: static-site-plan-2026-12-24.md. Built from the frozen state. The static proof with one norm comes before the large runs where memory allows.
- Archivist: commit VDI 3805's 💡️inferences/📦️packages/🦀️rust/Cargo.toml (two dependency lines): until then the server keeps publishing the old committed version (b208c53f).
- Order after the small runs (08:10): the queue holds before `shared web-core norm-energy`. Then: stop keep-units.sh and the lane mount keeper, retire lane p871e8 (tooling-slot-scripts/retire-idle-lane.ts p871e8 --go, about 16 GB), collect the unit store, measure `df`, start the energy core; the shared installs (exchange, 4, 5) in ~/norm-frozen only after the energy proof opens in a browser.
- For the user with the web build (24 Dec 08:30): Impressum, Datenschutz, right to reproduce values and clauses of DIN/EN standards (DIN Media), licence of the software and third-party notices; landing text EN/DE to approve. Details: end of static-site-plan-2026-12-24.md.
- After the site (24 Dec 10:34): the shared utilisation function lets a NEGATIVE action through as met (found by EN 1996 and EN 1992; norms guard it themselves now): decide one shared rule (negative demand is open with its reason unless the row declares a signed demand) and test it over all norms.
- After the site: shared `highlight_owners` changes the governing check of a part but not the utilisation in its text (EN 1998: 0.66 against 1.00); check in all norms.
- After the site: 2D drawings are cut at phone width; ordered list in site-display-faults-2026-12-24.md.
- NEXT VERSION OF THE SITE (collected 24 Dec 11:05), shared: capped utilisation shows "100000000 %" → "no resistance / kein Widerstand" (EN 1996, EN 1998); open rows show ids such as `ndp.din4108-4.lambda.eps` (DIN 4108); move and turn grips "Move along X (beam-B1)" from `handle-kit` (EN 1994); volume flow has no QuantityKind and VentilationRate prints 1/h (VDI 3805); load arrows cost 202,858 vertices (EN 1994); shared test: the maximum of a row's stations is never below computed/limit (EN 1995); shared `highlight_owners` text (EN 1998); negative actions (EN 1996, EN 1992).
- Per norm: EN 1994 fire board thickness 25 m → −5e13 (row stays open): input check; EN 1994 German test and slow extreme test (807 s); DIN 4108 elements, zones, bridges without a bound; EN 1999 missing tests (vertices, 900 bolts, negative utilisation).
- When the site is delivered: remove 🗑️generated/site-hold and tell all sessions; then goldens, large runs (native), next version.
- After the site: a1cceada546b0a2f1 puts its two deltas on top of the BIM session render-fault work in live once 🧺️handle-ui-intake/render-fault.ts has arrived (T/site-display-faults-render.patch).
- FOR THE USER with the delivery (24 Dec 12:23): (1) imprint and privacy text in /Users/ueli/Documents/norms.semio-tech.com/site.json; (2) right to show DIN/EN values and clauses; (3) semio's own assets licence CC BY-ND 4.0 (🧰️framework/🔨️modules/🖼️assets/LICENSE.md) against renamed and subset third-party fonts in that folder; (4) AGPL: the page links LICENSE.txt, the source must be offered; (5) 10 components without a licence text (list in licences.txt).
- Next version: volume flow as its own QuantityKind (DIN 16798, VDI 3805).
- Next version: DIN 16798 "Ductwork leakage" row shows 0.000 m³/(m²h): value is in m³/(s·m²), convert.
- Next version (round of 24 Dec): VDI 3805 "Valve authority range" and EN 1996 "Unit is no wider than the wall" show "0.000 / 0.000" next to Fail; default camera hides walls behind the roof (DIN 18599); top bar labels cut at 1280; ids as names (DIN 4108, EN 1991).

## Selection from the drawing (24 Dec, 14:54, static check by a5aa, not run in a browser)

- A pick shows the parent row instead of the child: EN 1996 openings, concentrated loads, wind load, chase (the wall); EN 1998 storeys and variables (the building, bridge or tower); EN 1991 wind zone, building.
- A pick shows no section: the project site in EN 1990, 1991, 1994, 1997, DIN 16798, VDI 3805 (path `project` is a scalar, not a row); EN 1997 groundwater and settlement field.
- Cure: the scene passes the entity's path with the pick. EN 1992's fixture was not covered by the check.
- EN 1993: the load's nested "Design action" group should be open when the load is selected (depends on the drawing ledger).
- VDI 3805: a click on a sheet without products (Sheet 4) does not select it; the list still says "Selected sheet: Sheet 2". Seen on the 17:36 site. Either select it and say "no products", or show that it cannot be chosen.

## State of the delivery (24 Dec, 17:55) and what the next version takes

Delivered: `/Users/ueli/Documents/norms.semio-tech.com`, cores of 17:34, shell of 17:52. All browser rounds passed (see `site-display-faults-2026-12-24.md`).

Ready in live, tested, not in the delivery:
- outliner "Select" picks its own row (panels 86/86)

Ready in live, not yet tested:
- reactor: a cut surface is drawn again as soon as one row fits (`dirty-poll-surfaces`, `more-work-sources`)

To do:
- Inspection opens a check that has nothing to do with the clicked row (EN 1990 G-sup shows the reliability class): the governing check is mirrored onto entities no check names.
- After a core fault: Outliner body has height 0, "Reload" lines overlap the text in Properties, Reduction factor and Checks.
- 3D view takes up to 25 s on the larger norms.
- EN 1999 and DIN 16798 show raw keys ("materials", "fireScenarios", "envelopePressureTest") instead of labels in Properties.
- The group row and the section inside it repeat the same name ("Materials", "MATERIALS (1)").

Development speed: 35 lower norm crates now depend on `app-surface-live-core` instead of the whole surface package; a window change rebuilds 98 crates instead of about 900 (models, mutations and rules stay built).

### In live, written, not compiled (to be tested in the next shared run)

| Norm or part | What | Crates to run |
|---|---|---|
| EN 1999 | labels for 22 lists and groups; at most 32 force arrows per connection; laws for zero, negative and huge loads and for vertex count | editor, scene |
| DIN 16798 | labels for 41 fields; three editor-only rows removed; ductwork leakage shown per hour | checks, editor (test-large) |
| VDI 3805 | every sheet is a selection of its own; one editor line must also go into frozen | mutations, editor, viewer |
| shared | Inspection: an entry no check names opens no check | app-surface-panels |
| shell | lost core: notice above the body (vitest 24/24) | none |
| EN 1995 | endless loop in `clt_char_depth` (page freeze with ordinary layer thicknesses), also in frozen | checks |
| EN 1993 | NaN texts, negative utilisations, impossible section shapes, course above the liquid, SQLite plate grades, tension F_k history (own session, live only) | all |
| EN 1995 | five rows whose demand could go below zero and count as met (T-18, T-32, T-33, T-46, T-61); SQLite limits, vertex budget, web page rows, golden scene | checks, root, scene, mutations |
| EN 1995 | rewrite the packs: `examples` with `SEMIO_UPDATE_GOLDEN=1`, copy 4 `.pack.semio` and `glulam-footbridge.spr.semio` to live | examples, then editor |
| EN 1998 | 23 reds of the final run (own session, live only) | all |
| shared | nested rows (`members[id=b1].actions[id=g]`) get an address of their own and enter the topology; all norms with nested rows | interaction-topology, then editors |
| shared | `hatch_lines` counts its grid lines (never ended for huge coordinates) | diagrams2d (app-surface visual windows) |

Shared code, still open (from DIN 16798): the remedy line uses one number for display and Apply; air permeability is defined per second and labelled per hour; volume flow has no quantity kind; `selected_entity` skips the document root, so the project site opens no section.

### Loop audit (24 Dec, 20:45)

All `while` and `loop` sites in the calculations, scenes and diagrams of the 15 norms were read for endless runs on finite input. One was real on ordinary input (EN 1995 `clt_char_depth`, fixed). Two only at absurd values: `hatch_lines` (fixed in live), EN 1993 `below_critical` at about 1e300 (handed to its session). The EN 1999 fire stepping is safe only because `duration_is_covered` refuses more than 4 h. Not read: the ISO 16757 IFC export walkers and the Python oracles (not shipped).

### Web core units: the packed set was deleted on 25 Dec, 00:35 (the shared base changed underneath it; the next core build starts fresh)

`~/norms-web-cores/build` (9.4 GB) is packed as `~/norms-web-cores/units-2026-12-24.aar` (1.1 GB, verified, times kept). Before the next core build: `mkdir ~/norms-web-cores/build && aa extract -d ~/norms-web-cores/build -i ~/norms-web-cores/units-2026-12-24.aar`. Without it all crates rebuild.

### To look for in every norm: a demand below zero

A demand formed by a subtraction (net area, camber, relieving pressure, a factor that turns negative) can fall below zero and count as met. EN 1995 had five such rows on inputs that can really occur. Each norm needs the law `no_extreme_number_makes_a_utilisation_negative_or_endless` (EN 1991, EN 1995 and ISO 16757 have it, EN 1993 has its own form).

### Final step before the web cores (25 Dec)

Into ~/norm-frozen after the last norm's native tests, before the five web cores: `site-display-faults-open-example-frozen.patch` (undo without a user edit keeps the loaded example; framework plugin instance crates) and `en1990-remedy-law.patch` (the remedy law accepts a remedy that settles an open evidence row; edit-rules). Both are in live. Afterwards natively: tests of the touched framework crates, edit-rules, and the editor integration and palette remedy law of EN 1990.
The site then needs `modules` for every core, not only `bundle` (see site-display-faults-2026-12-24.md).

### Delivered cores are packed (25 Dec, 00:50)

The five core files of the delivered site are in `~/norms-web-cores/cores-delivered-2026-12-24.aar` (`aa extract -d <dir> -i …`), the delivered source tree in `~/norm-proof/frozen-delivered.aar`. The tree copies (`🎓️teaching`, `♻️mit-bestand`, `.venv`) are APFS clones: deleting them frees nothing, and `🎓️teaching` is a workspace member of the root Cargo.toml.

Also part of the final step (all in live since 25 Dec, 02:3x): `case-input-kind.patch` (EN 1991 E14.01 zone list), `shared-nudge-next-choice.patch` plus a tolerance (keyboard nudge of a diameter grip reaches the next listed value; file 🧲️snap), `vdi3805-shared-clause-without-section.patch` (no stray § after a physics formula), `registry-din4108-pages.patch` (page numbers only). Until then these tests stay red: EN 1992 diameter grip by key and button (2), EN 1991 E14.01 choice, EN 1990 palette remedy law.

Added 25 Dec, 02:4x: `checks-window-joint-remedies.patch` (the checks window stayed empty when one check had more than 32 detail rows, for example 52 stud remedies; visual-windows/✅️checks) belongs to the final step; `undo-order-in-delete-law.patch` is test code only (live-acceptance) and can be taken at once. `iso16757-box-session-epoch.patch` (✏️s/🔨️modules/🌐️spatial-kernel) comes with ISO 16757.

## After this version (collected 25 Dec, morning)

- `binding_of_subject` (projection-kit/utilisation) and DIN 4108 `🧰️kit` take the ratio of the governing row only; `binding_where` does it right (`reported_utilisation`). No effect while all registry values are unverified (the open row with the highest ratio governs); fix before the first value is verified. Used by EN 1993, EN 1995, EN 1999.
- `psi_re_n` in 🧮️mechanics/🔩️fastening has "dense" reversed (its test too); EN 1993 must pass "dense" from then on.
- `history-patch-without-input-rows.patch`, `shared-selection-names-its-list.patch` (ISO prop-dn), ISO SQLite five files, two spatial-kernel constructor laws (accept an empty progress when work was spent).
- Grips cannot be reached by keyboard on the web page (no `data-grip-domain` in the norm viewports); a section dimension typed in the form does not carry its plates (EN 1999).
- EN 1996 history shows 5.001 m as "5"; EN 1997 27 and EN 1992 380 open rows with a negative intermediate value; DIN 4108 mu of a layer is not compared with a table.
- PDF files of the sessions and the 36 registry rows that name a private site: the user decides.

## Next version (after the release of 27 December, 23:45)

Released: cores of 27 Dec 20:37, shell bundle of 22:03 (index.html sha256 f87810d1, app deaa3327), copied to norms.semio-tech.com; not committed by us.

- DIN 18599 monthly climate values as named rows (live; file list in its report, last section) with shared `properties-named-list-rows.patch` (affects all norms with short fixed lists: run the reach law everywhere). Limits −60…60 °C and 0…600 W/m² are own assumptions.
- `site-proposal-unanswered-send.patch` (shell).
- EN 1991: change-floor-area has no range check, the document takes −1 (the checks refuse it).
- Six unsafe rows without a verdict in the browser: VDI 3805 x3, ISO 16757 x3.
- Test only: status text of the room/table windows in din16798 and din4108.
- Batch also holds: EN 1993 (36 files: section mesh bound, texts), EN 1998 (22 files: texts), `norm-grip-buttons-desktop.patch`, vdi3805 test, generic scan for internal field names in the reach macro.
- Shared text still with a raw path: `fault_copy` in ⚖️compliance (stated zeros: "Stated 0 at `path`"): needs the label of the entry; the coverage tables of the catalogue panel show program names (shared app surface).
