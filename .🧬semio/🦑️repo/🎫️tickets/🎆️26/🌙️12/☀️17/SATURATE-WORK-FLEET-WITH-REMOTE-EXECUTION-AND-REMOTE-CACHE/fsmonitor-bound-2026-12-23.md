# fsmonitor bound and gate defect g1-server-1346 (2026-12-23)

## Results first

- **Why the 256 MB bound never acted:** it was not wired into anything that runs. The only caller was the TypeScript replica loop (`repo replica run` in TypeScript). Machines run the native `repo` daemon (21 Dec on the hub), and the Rust daemon has no memory bound at all (only the reaper of superseded and orphaned daemons). There is no Rust twin of the bound.
- **Not the cause:** the measure. `observeTreeMegabytesV1` reads `phys_footprint` (includes compressed pages). Measured on the fresh daemon: 29 MB, `top` 29 MB, RSS 32 MB.
- **Fix (staged):** the build agent sidecar, a TypeScript role that the native daemon starts from the live tree, checks at once and then every 5 minutes (`keepFsmonitorBoundV1`). Stage `~/.local/share/semio/disk-stage/fsmonitor-bound`.
- **Second defect found by the new real-daemon test:** with a long checkout path git binds the socket by its bare name, so the daemon could not be attributed and was never measured. The bound now falls back to the first directory with a `.git` that the daemon holds (`fsmonitorWorktreeFromDirsV1`, existed but was unused in TypeScript).
- **g1-server-1346:** the law is red on the live tree too, whatever the stage. `bun test` never emits the process `exit` event, so the test preload's scratch directory is not removed when a test run ends; and in a bare run that loads the preload, that directory is named `SEMIO_TEST_ARTIFACT_DIR`, so the birth treats it as configured and keeps it. The "private artifact directory gone afterwards" assertion therefore fails whenever the fixture run starts at the checkout root (`bunfig.toml` preload). Fix in the law: the fixture runs of this law start in the law's own folder, where no `bunfig.toml` preloads them. Stage `~/.local/share/semio/disk-stage/fsmonitor-tests` (with the preload and scratch-test files).

## Evidence for g1-server-1346

- On the live tree `repo test-file <law file>` and `bun test <law file> --test-name-pattern "a declared birth"` fail at line 42.
- After a bare run of the fixture from the repository root, the `.cache/scratch/<pid>-process-*` directory it named still exists.
- With the fix: `repo stage test` of the law file passed (16 pass, 0 fail, 162 s). Two earlier harness runs under load 45 to 58 failed first in the "actual receiver" laws (body deadline) and everything after them by cascade; those laws are not touched.
- Why it was first seen as "green on live, red in the overlay" was not established. The gate's live rerun in run `20261223T090046194Z-84788-dv8b2y` shows the same test failing by cascade.
- **Open, not fixed:** the preload scratch leak itself (left to `repo cache gc`). An `afterAll` in the preload would remove it, but that changes every test process and needs its own run.

## Changes in `fsmonitor-bound`

- New `🤝️shared-worktree/🌿️git/🧯️fsmonitor/{🟦️.ts,🧬️schema/🔣️.json}`: ports (moved out of the replica), keeper, texts en/de, `Fsmonitor` definition (moved out of the replica schema).
- `🔁️replica/🟦️.ts`, replica schema: bound removed (one owner).
- `🛰️sidecar/👷️agent/🟦️.ts`: starts the keeper.
- `🌿️git/🧪️tests/🧯️fsmonitor.ts`, fixture, Python oracle: 5 keeping vectors, a real macOS daemon test, a bare-socket-name test.

## Tests

- `🧯️fsmonitor.ts` in `repo stage test`: 6 pass, 0 fail (includes a real daemon stopped by the keeper).
- The agent, replica and keeper modules import from the overlay without errors.
- `fsmonitor-tests`: scratch tests 15 pass, 0 fail; law file 16 pass, 0 fail.

## Unverified

- No type check, no land, no `repo land check`.
- Not observed on any worker or on the hub: after landing, the agent restarts for the new code; the first line is `git fsmonitor daemon <pid> held <n> MB ...` in the daemon log, only when a daemon is above the bound.
- Windows: attribution works only with a single daemon on the machine; not run. Linux keeps `core.fsmonitor=false`, so the keeper returns at once.
- A machine whose agent role is off or crash-looping has no bound.
- Replica suites not run.
- The law fix was not run on Windows.
