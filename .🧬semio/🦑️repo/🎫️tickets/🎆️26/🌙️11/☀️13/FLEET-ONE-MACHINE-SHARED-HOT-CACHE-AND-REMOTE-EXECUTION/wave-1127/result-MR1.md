# MR1 (wave 1206): why `repo stage test` said "no machine has managed tool rust"

## Cause (reproduced)
- Rust is installed and pinned correctly here: `repo tools verify rust` in the live checkout answers `ok nightly-2026-07-20` (exit 0, 13 s). No capability record, advertiser or fleet matcher is involved: a test file that declares `managed: ["rust"]` (every `.rs` test, runner `cargo-test`) is checked by `machineTestFileNeedsPortsV1` (`build/🔬️test-file/🧰️needs`), which runs `repo tools verify rust` and, when that exits non-zero, `repo tools setup toolchains rust` and verify again.
- Those commands ran with `cwd` = the root of the test run, which for `repo stage test` and the land gates is the stage overlay. The `repo` launcher boots the CLI of the overlay it is started in, so the verdict depended on the staged TypeScript. On CM2i the overlay's scheduler imports a module the overlay lacks (`Cannot find module .../host-capacity/📏️decision/🏠️host/🟦️.ts`), the CLI never starts and exits 75 ("stamps moved, run the command again") after about 90 s. Exit 75 was read as "tool missing", so the setup was tried too (another ~90 s boot, same failure), then the second verify, then `not verified: no machine has managed tool rust`. Reproduced: `repo tools verify rust` in `~/.l/3f08/st-agent-308ebf` gives rc 75; the stage test of the CM2i Rust file ended with the same message. The 1455 s were mostly the cold overlay build (about 9 min) plus these boots.
- Both statuses were collapsed into one boolean: exit 1 (tool differs or missing) and any other exit (CLI unusable) looked the same.

## Fix (stage MR1a, `/Users/ueli/semio-wave-sp/1206/MR1/a`, 5 files changed, 3 new)
- `needs/🟦️.ts`: `machineTestFileNeedsPortsV1` takes `toolRoot` (folder for `repo tools ...`, default the root; conditions still read the overlay). `present` separates exit 0 (present), exit 1 (missing) and anything else (`unusable`, for example `exit 75` or `no repo binary`): it stops at once, `provision` does nothing, and `ensureTestFileNeedsV1` reports a new progress state `unusable` and marks every missing managed need unmet without a second boot. `localTestFileNeedsPortsV1` forwards `toolRoot`.
- `run/🟦️.ts`: `TestFileRunPortsV1.toolRoot`; the notice for state `unusable`.
- `📖️texts`: `run.needs-unusable` (en and de).
- `land/🔬️gates` and `land/🎭️stage-run`: `LandTestRequestV1.machineRoot`; stage test passes the live checkout, the land gates pass `input.root`, so every overlay test run asks the live checkout's `repo` for managed tools.
- No setup step was needed locally and nothing was provisioned.

## Proof
- New test `needs/🧪️tests/🔭️tool-root/🟦️.ts` with vectors `🧫️vectors.json` (7 cases) and independent Python oracle `🐍️oracle.py`: 3 pass (every vector against the oracle, tool root cwd check with 3 logged calls, no-repo fail-fast under 2 s with the en and de texts).
- Regression: `needs/🧪️tests/🟦️.ts` 17 pass (2 failed on the first draft, both fixed: cancelled provision must still throw, the placeholder `detail` only for the new key).
- `repo stage typecheck MR1a`: passed (41 files, 5 errors elsewhere not counted).
- `repo stage test MR1a` of both files: passed.

## Queue
- `MR1a` is queued right after `RL1a` (precheck OK for MR1a). Precheck reports `FV1b` as chain-conflict on `🧰️needs/🟦️.ts`: FV1b (stage-b, 12/04) is based on an older needs file than live (it lacks the progress seam and `ManagedToolProgress`), so it must be rebased after MR1a lands.

## Not verified
- The CM2i Rust test itself was not re-run to green: its overlay cannot boot its own CLI (missing import, a CM2 stage ordering problem) and MR1a is not landed, so the fix cannot be applied to that overlay. After MR1a lands, `repo stage test` of CM2i will verify rust through the live checkout; whether the Rust test then passes is open.
- Cold overlay build time (about 9 min, 47 s warm) is unchanged; no overlay-speed work here.
