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
