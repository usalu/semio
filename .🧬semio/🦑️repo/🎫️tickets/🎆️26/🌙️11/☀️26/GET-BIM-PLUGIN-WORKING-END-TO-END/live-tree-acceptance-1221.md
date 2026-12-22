# Live tree acceptance, 2026-12-21 (afternoon)

Earlier runs of the day ended without a verdict: the native Stdio tests stopped on `InputBuilder::completion` (now present in the live tree), and the pinned browser build ran out of compiler volume space.

- The pinned source cuts are dropped. Both gates now run on the live tree: `repo ./📜️script.ts dev playground bim react prototype` (port 6302) and `repo cargo … check/test` on the model workspace.
- Two cargo runs at once starve each other in the capacity gate (`admission-tempfail`, load 2 to 4 on 10 cores). They now run one after the other, browser first.
- `preview_start` cannot start the playground: the process blocks in `open` of `~/Documents` (macOS folder permission of the app helper). Start it from a shell and attach the browser by URL.
- Fixed: Alt+S/P/L/A (support, point, line, area load) had no args-bridge arm. 21 refusal codes had no English/German notice. Tests now derive both from the real tables. Compile and test still pending.
- Fixed: `repo run repo-mcp:install` crashed in `startVerdictV1`, which passed a timestamp as the drift session. `current-witness.test.ts` passes.

## State at 17:50 PST, 2026-12-21

**Not accepted yet.** No browser scenario and no native workspace check has passed on the current source.

| Work | State |
|---|---|
| three.js oracle cases `export-bim-1-gltf`, `infer-bim-1-solids-three`, `solids-bim-1-wall-depth-three` | reported passing with full parity (2/2, 1/1, 1/1) by the agent that fixed them; code diffs reviewed, runs not repeated |
| Other adapters that call `ModelInference::infer`, Python cases on the re-blessed fixtures, unit tests in check mode | running |
| Args-bridge arms, refusal notices, completeness tests | edited, not compiled |
| Browser playground, run 4 | building the component; units are being reused |
| Acceptance scenarios house-viewer, house, office, demo-edited | wait for the playground |
| Native check and tests of the model workspace | wait for the playground |

### Playground runs

1. Failed on the Cargo profile selector limit, which another worker had since raised.
2. Killed by SIGKILL after about 4 h with the disk nearly full (610 MB free); the sender is unknown.
3. Ended by SIGTERM when Claude Code restarted, at 307 component units.
4. Started 17:27.

### Disk and cache

The compile cache cap follows free disk (see `unit-reuse-1221.md`). Removed to make room: 75 release-build folders of 17 and 18 December in `~/.cache/semio/native-fallback`, and the lanes of three finished test hosts in `.cache/b/r/m/u/l` (30 GB). The cap rose from 4.75 to 31.5 GiB.

### Acceptance run

`--source-root` must equal the `cwd` of the provenance receipt (the snapshot folder), `--url` must be given, and `--ifc-reader installed` is needed because only a Python 3.14 IfcOpenShell wheel is cached. Chromium is installed in the repo's Playwright cache.

## Browser build runs, evening of 2026-12-21

| Run | End | Cause |
|---|---|---|
| h | refused 22:23, 208 MiB short | final pass charged 2446 MiB; finished units were counted again (see `storage-gate-1221.md`) |
| i | stopped 22:52 | `png_encoding` not found: the snapshot caught another worker's split of the pixels crates half done; the pixels workspace crate checks clean since |
| j | failed at startup 23:05 | try-acquire refused after 1 ms at the shared lease gate (see `lease-gate-patience-1221.md`) |
| k | refused 2026-12-22 00:2x, 705 MiB short | 1176 of about 1186 units done, all BIM crates included; the readmitted pass was charged 3471 MiB because finished units were counted again |
| l | component linked and staged 2026-12-22 02:18, 0 failures | first run with both patches; three passes ended on the 120 s memory wait, each kept its finished units; packaging then waited 8 min for 60 MiB of compiler volume until an unused lane folder was moved off it |

Applied 2026-12-22 00:31 between runs; try-patience 1 pass, ledger-before-admission 1 pass, planner-broker-key 2 pass, run through `repo`:

1. `lease-gate-patience-1221.md`
2. `ledger-before-admission-1221.md`

Still to run through `repo`: the wider native build storage and lease tests.

Component sha256 `c27b54038ea903746f43eef684722c42c7a6e4a60a34e9fc9ccbbc520440912b`, 1204 units, snapshot `4046c8320b12`; `verify-bim-publication.ts` reports `current` against that snapshot. Browser scenarios are queued behind the server start.

## Browser, 2026-12-22

- The server came up on port 58310 (agent session), not 6302.
- The editor did not load: three ShellHost files import `🪪️hub-actor/🟦️.ts`, which exists in no commit, snapshot or delete record of the replica store, and arrived without it on 2026-12-21 20:58. Written new from its three callers, with fixture and test (8 pass, run with `bun test` directly; `repo test file` selects 0 tests for it because no suite covers it). The hub path itself was not exercised. If the original arrives from another machine, compare the two.
- By hand afterwards: Demo House loads in plan, 3D, section and schedule; Shift+W, Alt+S, Alt+P and W arm their tools; two clicks create `Wall 5` in plan, 3D and history; no new console errors.
- To look at: plan walls and the length label are nearly invisible on the dark canvas.

Scenario run 2 (`acceptance/run-2.log`): house-viewer, house, office, demo-edited.

- Run 2 stopped at house-viewer. Cause 1: the scripts looked for `window:<id>`, the shell now names surfaces `window:["<session>","<id>"]`; fixed in `bim-browser-smoke.ts` and `ordered-panic-stack-smoke.ts`. By hand, the Family House viewer renders fully in 3D and plan.
- Cause 2 (would have failed next): with runtime diagnostics on, the guest prints `SEMIO_ARCHIVE_DIAG` + 9 numbers every ~10 s while an archive loads, and the browser classified it as an error. `browser-bundle/🌐️wasi/🟦️.ts`, its schema, its fixture and the validator pattern fixture now know the line as debug output; 14 of 14 classification cases agree. The served copy (`preview2-shim/cli.js`) is generated and needs a server restart to pick this up.
- Plan colours: fixed dark ink on a theme-coloured canvas (`🖌️render/🗺️plan`), see `plan-ink-1222.md`.
- 2026-12-22: the running instance's preview2 shim was regenerated in place with the repo's own `ensurePreview2ShimVendorAt` (only `cli.js` changed), because a restart would rebuild the crates other workers have changed since the snapshot.

## Scenario run 4, 2026-12-22

| Scenario | Result |
| --- | --- |
| house-viewer | passed (3D and plan, no browser errors) |
| house | failed: four editor views, IFC download and viewer all worked, but the guest grew to 324,861,952 bytes at 53 s while loading, past the 60 % ceiling of 322,122,547. Before the export (114 s), so it is the phase the ceiling covers. Analysis: `house-memory-1222.md` |
| office | browser part passed (editor, IFC export, viewer). The runner's own IFC check could not start: its python (`SEMIO_TOOL_PYTHON`) has no ifcopenshell. Run afterwards by hand with the managed environment (`.cache/b/d/m/python/environments/*/bin/python bim-ifc-oracle.py <file> office`) |
| demo-edited | failed: edit, archive export and import notice worked, then the imported document's attach was "actor-document-control.stale" and no local catalog write followed. In work: `import-attach-1222.md` |

IFC files checked with IfcOpenShell 0.8.4.post1: Office Building 60 walls, 8 slabs, 4 floors; Family House 30 walls, 15 slabs, 4 floors, both as expected. The runner now picks the managed Python itself (its 25 tests pass).

After run 4: `plan-ink-1222.patch` applied; meshes serialised one at a time (`meshes_json`, shared by editor, viewer and family preview). Neither compiled yet.

## 2026-12-22, after run 4
- demo-edited passes against the old component with the shell import fix (`import-attach-1222.md`). The script's catalog-write expectation was replaced because autosave now stores program documents; the shell fix itself was needed (stale attach told as failure, folder archive loaded over the import).
- Scenes are prepared once per window (`scene-pages-1222.md`), not compiled yet.
- Native check attempt b did not judge any code: reruns inside `repo cargo` kept the first run's memory grant and livelocked at about 364 units (`growth-grant-rerun-1222.md`, in work). Restarted with a fresh process per run.
- Still to do: native check and tests, new browser component, all four scenarios with it.
