# 🧩️ Live convergence, 2026-12-23 (session bim-converge)

State: **not yet compiled**. The live `cargo check --lib` was ended at about 490 units (0 errors, **no BIM crate reached**) on the coordinator's word, to free memory for the component; next run from the snapshot.

## Listed breakages
| Item | State |
| --- | --- |
| sqlite `🗄️schema/🟦️.ts` lacked the mesh tables | already fixed by another machine (132 tables in `.sql` and TS) |
| manifests naming `-model-gltf` / `-model-energy` | no manifest names them; all path dependencies resolve (266 manifests) |
| lock files | model lock passed `cargo metadata --locked` before the restore; since then `-gbxml-xml` was added by hand |

## Done in live (all uncompiled, no test run since)
- Restored BIM lines overwritten at 14:43 (editor, io, schema mirrors, sqlite), merged with newer work of the other machine and of `bim-perf` / `bim-features`.
- Deliberately not restored (superseded): the six-format export list (live has 13), inline serializers (now `📤️export/🧵️serializers`), `== Schema::Ifc4` (now `modern()`), the in-place IFC import inserts (now staged maps), `operation_progress_scope`.
- `-authored` moved from dev-dependencies to dependencies of `-bim`.
- Document size guard 0b, 0c, 0d, 0e merged into live (TS already mostly present; Rust applied). `saved-state/document-size` 9/9 and `natural-scope` 47/47 pass; **Rust uncompiled**.
- Read-through of the exporters fixed four compile errors: glTF mount (deleted by HEAD `142d9e7a8589`), two wrong imports in `🔀️hubs`, an unused viewer mount of `📥️import`.
- Browser findings 46 and 40/54 fixed (uncompiled, unseen); 6, 51, 52/53, 56, 57 already fixed by reading.
- Model `Cargo.lock` completed by hand by the coordinator (not yet cargo-confirmed); bridge and hub locks still to publish (`lock-comparison-1223.md`).
- One form for download notes: `notices` / `with_notices`. BIM gbXML mounted export and the framework media export credit test switched; `ARTIFACT_OUTPUT_METADATA_BYTES` re-exported in `semio_plugin::app`. `host-input-download-report-live.patch` (patch 8) is obsolete.
- gbXML crate split (4100 lines, limit 4000): `…-gbxml-xml` (879 lines), `…-gbxml` 3254. `📋️build-owners.json` entry added by hand; not in the oracle list.
- `🧰️framework/Cargo.lock` was edited by hand (`serde_json` for `-3d-brep-vector`); the sync overwrites lock files often, so check it with `.cache/bim-goal/lockcheck.py`.
- `g1-m15-420` (**uncompiled**): framework `in_circle2d` filter now uses Shewchuk's permanent bound; `orient2d` checked, bound holds, unchanged. Fixture and Python oracle in `⚖️predicates/🧪️tests` (`--check` passes), Rust fixture tests added (not run), `serde_json` dev-dependency added by hand to the framework workspace lock. No live caller of `in_circle2d`; terrain's `tin::circle_side` may switch to it. Blocker stays open until the tests run.

## Later the same evening
- Live: `-plan-linework` split (`-plan-drawing`) ported; hubs `SpaceBoundary::Bounded { point }` -> `seed`.
- `~/.frz/bim-1223e` (with the coordinator's leave): `-gbxml` and `-plan-linework` split; compiler-style read clean; uncompiled here.
- 1223e rebased onto live as patches `converge-1223e-0..4` (`converge-1223e.md`, incl. crate sizes counted as component build and as test run). Not in live: waits for the 1223e link. Supersedes `~/.frz/converge1223/merged` (use `r2`).
- Patches not in live: `predicates-shared-1223.patch` (one exact predicate, norm section mesh origin), `regions-origin-1223.patch` (national coordinates: rooms lose walls today).

## Prepared outside the repository (not in live)
`~/.frz/converge1223`: three-way merge of the frozen 1223e BIM tree (underlays, drawing parsers, hole-exact, bodies, graph-plan). `merged/` has no conflict markers. Uncompiled. To apply: merge again with base `ours0`, ours live, theirs `merged`, never copy.
- The base (`~/.frz/bim`) holds features live never had, so losses outside `✏️editor` are possible; check against `1223e/merge-1223e.md`. `IMPORTED_UNLINKED` disappeared, not decided.
- 1223e uses `report` / `with_report`: convert to `notices` and check the shell's counted list (patch 7).

## Runs
| Run | Result |
| --- | --- |
| `cargo metadata --locked` (model) | passed (before the restore) |
| TypeScript and Python tests | **not run**: cancelled by capacity, then held for the coordinator's memory rule |
| Rust tests | **not run** |
| `cargo check --lib` | two refusals at `--locked` (lock), one outdated `repo`; since 21:11 compiling, no errors yet |
| Fleet | unusable: pending macOS "network volumes" consent prompt (blocker `g1-m15-407`) |

## Open
- Run the check batches, send errors by owner.
- Add the member lines of `registry-rows-1223.md` after the first check passes.
- Framework host-input patches 5 (shell notes) and 6 (copy boot example) into live (8 dropped).
- The editor crate may be over 262,144 bytes (two measures disagree: 242 KB and ~272 KB); `bim-features` splits it after the first check.
- Apply the 1223e merge after 1223e compiled.
- Tests (slot after the 1223e link).

## Check from a frozen copy of the live tree
Scripts: `converge-check-snapshot.sh`, `converge-snapshot-take.py`. Copy: `~/.frz/ccl` (short on purpose: shorter than the live prefix). Run from the ticket folder.

| What | Command |
| --- | --- |
| Take, or refresh to the current live tree | `sh converge-check-snapshot.sh take` |
| Check (same groups as `converge-check.sh`) | `sh converge-check-snapshot.sh [1-schema 2-inferences 3-io 4-editor]` |
| Renew single files | `sh converge-check-snapshot.sh renew <file>…` (repository-relative or absolute; a file gone from live is removed) |
| Other workspace | `CHECK_WORKSPACE='✏️s/🔌️plugins/🔋️energy' sh converge-check-snapshot.sh [crate…]` (no crate: `--workspace`) |
| Any other cargo call | `sh converge-check-snapshot.sh cargo <args>…` |

- Logs: `🗑️generated/converge/check-snapshot.log` (other workspace: `check-snapshot-<folder>.log`), in the live ticket.
- Taken: state of **2026-12-23 22:11:55**, 200,865 entries. 242 s (copy pass 204 s, verify pass 23 s with 0 changes). Free space fell by 713 MiB (other workers were writing, so approximate). `renew` of one file: 3 s. `Cargo.toml` (root) renewed once as a test, unchanged.
- Consistency: per-file size and mtime against live, repeated until one pass found nothing to copy or remove.
- Contents: the checkout snapshot protocol's selection (no `.git`, `.cache`, `.🧬semio`, `🎓️teaching`, `target`, generated output); `node_modules` are links to live. Energy sources are included; all `path` entries of the BIM (1,004 manifests) and energy (894) workspaces resolve inside the copy.
- Environment: `SEMIO_WORKSPACE_ROOT` = copy, `SEMIO_MACHINE_STATE_DIRECTORY` = live `.cache` (unit cache, lanes, leases), `SEMIO_SOURCE_SNAPSHOT_ORIGIN`/`_DIGEST`.
- **Unverified**: that cargo runs from the copy. `repo cargo … metadata --locked` was accepted by the launcher (run record in live `.cache/f/runs/20261224T061257986Z-52206-yxpi8q`) but only waited for machine capacity and ended with exit 130 before cargo started; then cargo was ruled out for memory.
- Expected, not proven: units are shared with live's cache (same state directory; the snapshot design says unit caches stay shared). The lane may be a new one. In the log: `building in lane p…` names the lane; count `Compiling`/`Checking` lines (`grep -acE '^ *(Compiling|Checking) ' check-snapshot.log`) and compare with a live run, and read the reused/unit-cache totals in `.cache/f/runs/<run>/output.log` if printed. Thousands of third-party and framework units compiling again means no sharing: stop it.
- The "case-sensitive compiler partition is unavailable" line also appears in live runs; it is not a sign of a different store.
- Repo generators may run inside the copy (input digests differ); `take` puts live's files back.

## Patches waiting in the ticket (none in live, all uncompiled)
- 1223e chain (`patch -p1`, in order): `entities-split-live`, `converge-1223e-0..4`, then `bim-perf`'s `split-tests-after-converge`, `room-bim`.
- `predicates-shared-1223`, `regions-origin-1223`, `large-coordinates-1223-framework` (from `bim-features`).
- `import-offset-notice-1223` -> `ifc-units-1223` -> `ifc-units-spatial-for-features` (IFC units were ignored: mm files imported 1000x too large); `ifc-units-1223e` for `~/.frz/bim-1223e`, held until 1223e compiled.
- `large-coordinates-shared-1223` (framework, after `large-coordinates-1223-framework` and `regions-origin-1223`) and `large-coordinates-shared-1223-bim` (on live+1223e+features): one shared origin helper. Open: the 3D viewport still sends absolute `f32` (about 0.25 m at 2,600,000); region areas may differ in the last bits.

## State before the usage pause (2026-12-23, late evening)
**Ready:** the patches listed above; `scene-origin-1223.patch` + `scene-origin-design-1223.md` (3D only, 10 km steps, camera lane); snapshot `~/.frz/ccl` (live at 22:11:55, cargo from it unverified); combined state being assembled by `bim-features` in `~/.frz/ccx` (snapshot + `features1223-r1` + `converge-1223e-0`).
**Open:** the combined check; tests; plan and section views (scene origin, after 01:00); `large-coordinates-shared-1223-bim` envelope hunk to re-merge with scene origin; comparison of the combined copy with live (below, when the helper reports); hub/`✏️s` locks.
**Next command** (only after the coordinator writes that the component is through; from the ticket folder):

```bash
SNAPSHOT=$HOME/.frz/ccx sh converge-check-snapshot.sh
```

It runs all BIM library crates in one `--keep-going` run, two jobs, remote caches off; log `🗑️generated/converge/check-snapshot.log`. Errors: feature crates to `bim-features`, readers/inferences/history to `bim-perf`, the rest to this session; fixes in `~/.frz/ccx`.

**Helper result (combined copy vs live):** no lost live work found in the BIM plugin (not reviewed line by line). Absent from `features1223-r1`: `cursor-keys`/`nudge`/`place` (intended) and 10 `set-view` fixture files (`duplicate-hidden`, `hides-categories`; to be confirmed by `bim-features`). **Untested:** whether offset notice and units apply on top, so they are not in the first check. Before the check, renew in `~/.frz/ccx` the files changed in live since 22:11:55 (world window `Cargo.toml`, brep `solid-edges`, several stdio/energy/block `Cargo.toml`).

**Combined check, first attempt (ended ~23:45 on the coordinator's word, memory needed for the site build):** `~/.frz/ccx`, workspace `--lib`, 1 job: 225+ units, 0 errors, no BIM crate reached. Lock stage passed for model, `✏️s`, `🌎️hub`. `-p` for every crate is too long for `repo cargo`, so use workspace mode; the fleet only takes over units too big for this Mac. Finished units stay cached. Restart only when the coordinator writes, from the ticket folder:

```bash
SNAPSHOT=$HOME/.frz/ccx CHECK_WORKSPACE='✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model' sh converge-check-snapshot.sh
```

## Combined check on `~/.frz/ccx`, 2026-12-24 (rounds 1-4)
BIM library crates compiled for the first time. Errors found and fixed (in `ccx`; where the code exists also in live and `~/.frz/bim-1223e`): `download.report` consumer in `plugin-instance-members`; String into `Vec<StructuralFinding>` (`support-member-no-geometry`, EN/DE); `BuildingPad: Anonymous`; `plan-drawing` drafting `clone`; `gbxml` stand-in notes; svg `PlanStyle` import; `hubs` `Point2`; `modify` (`RoofEdge`, `Placement` arms); `sheets-dxf` `plan.pens`; `ifc-2` `cold_remove`. By reading: `-io` `-hubs` dependency, `SolidId`, `stair_type` winders, three test literals, `canvas_point`.
After round 4 everything not depending on `-ifc-2` had passed. **Round 5 (the rest, behind `-ifc-2`: `-io`, editor, commands, `-v1` and others) has not compiled**: queued for memory, then withdrawn by the coordinator. Start only when the coordinator writes:

```bash
SNAPSHOT=$HOME/.frz/ccx CHECK_JOBS=1 CHECK_WORKSPACE='✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model' sh converge-check-snapshot.sh $(tr '\n' ' ' < ccx-roots.txt)
```
Tests have not run. `ccx` is ahead of live by the features and these fixes; `converge-check-snapshot.sh` runs local only (offload and remote caches off).


## Browser finding 73 (and 27): panic on a retiring typed-operation fault page (2026-12-24)

Cause (from reading, not reproduced): `MountedTypedCommandFullOperation::terminal_publication` reads a fault page's bytes. While the page retires in bounded steps (after its acknowledgement, or on close without one) its source authority is closing and `TypedOperationResultPage::bytes` panics (`📬️typed-operation/🦀️.rs:128`).

Change, in live, `~/.frz/ccx` and `~/.frz/bim-1223e` (there marked `NOT-BUILT-finding-73.md`):
- `🔄️full-operation/🦀️.rs`, `result_page_retirement_step`: a fault page stores `terminal_fault` before its first close step.
- Law in `🚫️cancellation-publication-boundaries`: after every retirement step the publication still gives the fault.

Not compiled, not run yet (round 5 compiles library targets only; the law needs a test build).

## Preparing `~/.frz/ccx` for the component build (2026-12-24, no cargo)

- Round 5 compiled nothing: interrupted in the capacity queue; a second, waiting start was stopped on the coordinator's word.
- Applied to `ccx` only: millimetre IFC units (`units-ccx.patch`). Adapted by hand: `to_si` returns typed `Note`s, the laws compare their texts through `bilingual`. Second reading (`units-notice-review-1224.md`): every converted value is converted once; uncompiled.
- The import offset notice is NOT applied: `ccx` already has its own `georeference` import, and the patch duplicated it (it would not compile). Removed again; `import-offset-notice-1223.patch` and `ifc-units-spatial-for-features.patch` are obsolete for `ccx`. The energy workspace lock still lacks the new `stdio-ifc-geometry` edge if energy takes the BIM IFC import from `ccx`.
- The patch had put the new `semio-s-artifact-stdio-ifc-geometry` lock edge on `…-dispatch-context(-tests)`; moved to `…-ifc-2` in the model and hub locks.
- Size limits (4,000 lines, 262,144 bytes, 32 files): 346 BIM library crates of `ccx`, none over (own count of non-test `mod` files; `ifc-2` 25 files, 3,208 lines, 218,457 bytes).
- Locks: model workspace has no real difference for BIM crates (the rest reported by the manifest comparison are optional `testkit` dependencies). `cargo metadata --locked` not run.
- Framework faults fixed in live and missing in `ccx`: `seal-framework-gap-1224.md`.

### Locks of `ccx` (2026-12-24, without cargo)

`lock-strict-1224.py` (python 3.12) compares each workspace lock with the manifests: non-optional dependencies, undeclared edges. `lock-fill-1224.py` adds missing package blocks from the other locks.

| Lock | Before | Now |
|---|---|---|
| model workspace (round 5) | clean | clean |
| `🌎️hub` (component build) | 5 edges and 3 packages missing (`ifc-styles`, `ifc-quantity-check`, `sheets-dxf`, `hubs`) | clean |
| bridge | `pixels-adjust`, `pixels-tiles` missing | clean |

Change: `ccx-lock-edges-1224.patch`, `ccx` only. Not covered: edges of optional dependencies that only feature resolution decides; cargo has not read these locks.

## Framework fault fixes on `ccx` (2026-12-24)

A1–A16 and B2–B4 applied to `ccx` only (`ccx-seal-fixes-1224.md`, `.patch`; 72 files). B6 left out (mixed file). Locks checked again afterwards: clean in all four workspaces. Nothing compiled, type-checked or tested.

### Commands after the signal, in this order, one job each

1. Round 5: `SNAPSHOT=$HOME/.frz/ccx CHECK_JOBS=1 CHECK_WORKSPACE='✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model' sh converge-check-snapshot.sh $(tr '\n' ' ' < ccx-roots.txt)`
2. `sh seal-wasm-1224.sh` (12 framework crates; the dag model is not in the component graph, its fix stays unchecked there)
3. The seal.
- TypeScript, beside it if memory allows, else before the site build: `sh seal-typecheck-1224.sh` (dry run checked: 39 files touched and importing; compiler not run).

The three further live faults are confirmed on blocker `g1-m15-448`.

### Review of the seal fixes by bim-features (2026-12-24)

No compile blocker and no serious data-loss fault found by reading. Three minor points, none changed in `ccx` (all behave as in live):

1. A3: writes are suspended only from the first read-back on; a publish between attach and that read-back still reaches the writer (whether the worker refuses it is unchecked).
2. A4: a stale fault on undo/redo counts as applied. Read: `expectedDocumentRevision` is set only when the caller passes one, so keyboard and menu undo are not affected; a staged or agent call with one could be dropped silently.
3. A12: the no-progress watch counts wall time, so a chain that was running through a sleep of over 300 s can be stopped on wake.

### Stale faults, fixtures (2026-12-24)

Stale faults settle once (`seal-stale-settle-1224.md`); channel-27 fixtures, retention law, vitest runner (`seal-stale-fixtures-1224.md`). `seal-typecheck-1224.sh` covers all four seal patches.

Disk (2026-12-24): `~/.frz/converge1223` removed (its result is the `converge-1223e-*` patches; its plan and conflict lists are in `scratch-scripts-1224/`).

Undo fix from browser acceptance carried from live into `ccx` (`ccx-undo-from-live-1224.patch`, plus new `started-operation-owner.test.ts`): operation-fault-settle 38/0, started-operation-owner 3/0 under bun.

Second review points (bim-features), in `ccx` and live: an undo of an edit the projection had not shown yet counts as done (law added, dispatch and fault-settle laws 41/0 in both); the section outline is refilled after the cap is switched off and on (no law, not type-checked).

## Release blockers of the update test (2026-12-24)

Way out for unreadable stored documents (`kept-document-1224.md`), 3D auto-fit and inspection tab strip (`seal-fit-tabs-1224.md`): in `~/.frz/site-1223e/src`, live and `ccx`. Laws pass under bun/Vitest; not built, type-checked or tried in a browser. Open: the four `document-observer` status laws fail in every tree (older); live fails 3 laws of `section-and-edges.test.ts` (two imports not exported, not from this work).

Speed patches of bim-perf in `ccx` (one-plan, scene-lane-arm, option-scope-deferred): read only; locks checked again, clean; their four framework crates added to `seal-wasm-1224.sh`.

wgpu Shell `take_window_topology_action`: the token removal stood inside `debug_assert_eq!`, so a release build never removed it. Fixed in live and `ccx` (not compiled). A search of both framework trees found no other mutation inside a `debug_assert`. A test cannot show it in a debug build.

## `ccx` closed (2026-12-24 14:12)

After the bim-perf and bim-features patches: locks clean in all four workspaces, 346 BIM crates within size limits, nothing compiled. Backup: `~/.frz/backup-1223/ccx-20261224-1412.tar.gz` (16,373 source files that differ from `bim-1223e` or the published interface; list in the archive and in `ccx-differences-1224.tsv`, which also names 5,275 files absent from `ccx`; script `pack-ccx-1224.py`). Sources only: files by extension, none over 8 MB, no build output. Next: round 5 on the signal.

Keyboard cursor (2026-12-24): reported as lost, it was replaced on purpose by the host keyboard cursor (`keyboard-cursor-1223.md`), which `ccx` has; only the old help text was corrected (`cursor-restore-1224.patch`). Still missing against `bim-1223e`: the outliner `branch` (deferred in `converge-1223e.md`). `ccx` closed again, new backup ccx-20261224-1420.tar.gz.

## Outliner reveal, 3D placement fault, `ccx` closed again (2026-12-24 15:02)

- Tree row reveal in `ccx` (`tree-reveal-ccx-1224.patch`); second reading split two over-limit crates (DXF, PDF drawing readers) that the component size gate would have refused (`tree-reveal-review-ccx-1224.patch`); 63 locks edited by hand, not read by cargo.
- 3D window of a placed building stored elements at the wrong place: fixed in live and `ccx` (`section-box-review-1224.md`); hotfix `~/.frz/bim-1223f` (placement only, `hotfix-1223f.md`), GO given to the coordinator.
- `feature-loss-check.py`: besides the cursor, `📤️export/🧾️json` (diagnostics as JSON moved to `📤️export/⚠️diagnostics`, no longer a registered export).
- Backup `~/.frz/backup-1223/ccx-20261224-1502.tar.gz`. Nothing compiled.

After the 15:02 backup: `space-move-1224-ccx.patch` (bim-perf; a space dropped out of the computed model on a storey change) applied to `ccx`; not compiled. The backup lacks these two files; the patch is in the ticket.

## Two live conflicts and the threads=1 proof (24 December, evening)

- `World3dHost/👆️pointer-and-drop/🔶️active-utility/🟦️.ts`: live had lost our `modellingOptions` hand-back (the parent file destructures it). Merged into the current live file; live's `world3dPressHitsModel` kept.
- `ShellHost/🧵️backbone-worker/📬️document-event-messages/🟦️.ts`: live had lost the whole kept-unreadable-document wiring. Merged; live's browser-recovery load block and `entry.cancel?.signal` kept.
- Checked: imported modules and names resolve, both files transpile. Not run: type check, vitest laws.
- Seen, not changed: in live's `load` wrapper a thrown load error returns a promise that never settles, so the kept-document ways out are not offered for that case; the recovery panel covers it instead.
- Restored by the watch: `🌳️box-tree` is the 15:55 content, `📎️hub-port-and-document-backbone` keeps the `signal` argument.
- `threads-proof-1224.sh` prepared (`sh -n` only, never run). If it holds, four `threads=0` places in ccx `.cargo/config.toml` change (lines 12, 28, 47, 56), because target rustflags replace the build ones.

## Thrown folder load settles; unsaved notice mounted again (24 December, evening; live only)

- The `load` wrapper no longer swallows a thrown load into a promise that never settles: the read-back refuses it (gate failed, reason logged and noticed, folder detached, keep/copy/reload offered). "Keep the stored file" now releases the cover (`documentOpeningV1.released`), and the notice sits above it (`z-[60]`).
- Live's `ShellHost/🟦️.tsx` did not mount `UnloadedDocumentsNotice` at all; mounted again. Stacking is not checked in a browser.
- Laws (vitest): keep-stored (two shell laws were red before), browser-recovery, unloaded-document: 19/19. document-observer: 9 pass, 4 fail (the older status laws, `status.remote.kind` on null).
- Live's `ShellHost/🟦️.tsx` had that mount from about 06:30 to 13:14; the version that replaced it also lacks the local-documents dialog and title, `GuestRecoveryNotice` and the empty-surface starts. Not ours, not restored; their modules are still there.
- `threads-proof-1224.sh` now writes under the ticket's generated folder and is run through `repo capacity run`.

## Lost shell mounts and state restored (24 December, evening; live only)

- Cause, as far as established: versions of `ShellHost/🟦️.tsx` (13:14), `🔶️core/🟦️.tsx` (12:26) and `🗄️shell-uri-documents/🟦️.ts` (12:36) replaced our 06:33/06:38 versions. No session on this machine wrote the shell file after 06:37; the 13:14 one imported modules that arrived later, so it came from another machine (which one is not established). The tickets that own its new features (remodel: interrupted runs, sample hand-over; CAD: input order) record no removal.
- Three-way merge (ours 06:3x, the other side's base, live): local-documents dialog, document name and title, guest recovery, unloaded-document notice, empty-surface starts. Newer live features kept.
- Law: `ShellHost/🧪️tests/🧷️mounts` with its fixture, listed in the React vitest config; 8/8. local-documents, guest-recovery, unloaded-document, browser-recovery: 27/27. Type check of the three files: see below.
- Seen, not touched: `World3dHost/🧱️instance-layers/🌳️box-tree` lost identifiers between 06:50 and 15:55 (the watch reported it restored). The changed `World3dHost` imports (auto-fit, surface tint) are reworks, not losses: the newer code is there.
- Type check of the three files: NOT run (stopped in the capacity queue at 18:44 for the energy build). Static only: imports resolve, transpile, each restored name is returned by a sub-hook.

## Typed entry reads the author's language (ccx only, 24.12. evening, not compiled)

- German: comma is the decimal sign; a pair is `x; y`, `x, y` (comma and space) or `x y`. `7.5` is read too. English unchanged, `7; 3` also a pair. German `7,5,3` is refused (`bim.tool.input-ambiguous`).
- Covers the typed line of the gesture tools and `placeElements`. Law table `✏️editor/🧵️gestures/⌨️typed/🧪️tests/🧫️units/🔣️.json`, Python oracle `ok 41`. Read by a second agent, which fixed one compile error.
- The shell's Space rule needed no change; its law types the lines in en and de (not run). `7 3` cannot be typed key by key: Space submits `7`.
- Open, for a later patch: preview of what was understood; refusal message shows the fixed example, not the typed line; other readers (`📏️display::typed`, `🧩️entities/🔤️field-codecs` `parse_number`/`parse_point`, `📋️schedules/🧮️table`, tool options via `.parse()`); section offset and family expressions not audited; with no view a typed line is refused while `placeElements`/`set-field` fall back to English.
- Not ported to live or ccy.

## `ccx` closed after the typed-entry change (24.12., 20:37)

- Locks clean in all four workspaces (1024 / 26 / 367 / 346 members, nothing missing or undeclared).
- 346 BIM crates within size limits (largest: `dispatch-context` 3931 lines of 4000, 234264 bytes).
- `feature-loss-check.py` against `bim-1223e`: 175 commands now, 155 before; missing only the explained `cursor*` commands, `cursor-keys` and `export/json`.
- Backup: newest `~/.frz/backup-1223/ccx-*.tar.gz`. Nothing compiled.
