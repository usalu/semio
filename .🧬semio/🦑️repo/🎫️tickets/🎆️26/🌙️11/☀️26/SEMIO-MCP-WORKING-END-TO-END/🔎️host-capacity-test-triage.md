# 🔎️ Host Capacity Test Triage

Path note: the host-capacity tests live in `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests`, not under `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity` (that tree has no `🎚️elastic-reservation` or `🧾️grant-record`). `♻️groups` is not a host-capacity test: it sits under `📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🧪️tests/♻️groups`.

## 🎚️ elastic-reservation (790 vs 786 MB): the test oracle was wrong, fixed

- Reproduced with `repo tools exec bun -- test` (the pinned uv is not provisioned here, so `repo test-file` stops before running; `repo tools setup toolchains` would download it and was not run).
- The failing case is "converged live snapshot". The Python oracle (`🐍️.py`) sums `charge - held` for every retained grant: 256 + 278 + 256 = 790. The implementation (`decideHostCapacityV1`, `retainBounded`) bounds the unrealized part of a retained graph-plan grant to `graphPlanRetainUnrealizedBasisPoints` (10 %) of what it holds once it is past its ramp plus `graphPlanRetainBoundMilliseconds`. The plan holds 2746 MB at an age of 727 s, so it counts `floor(2746 * 0.1) = 274` instead of 278, which gives 786.
- This is not the idle-grant change. The fixture has no `lowSinceMs`, so `idleHostMegabytesV1` does not apply. The retain bound is an older, separately tested rule (`🧊️retained-bound`) that the elastic oracle never modelled.
- Fix: the oracle now applies the bound to graph-plan grants. It reads both constants from the schema `Protocol` const, so there is no second copy of the numbers. The oracle docstring was updated. Result: 7 pass, 0 fail. The oracle values for all eight cases now match the implementation. Only the live-snapshot cases (2 to 5) differ, and they now give 786.

## 🧾️ grant-record (format): already green, no change needed

- `repo test-file` on `🧾️grant-record/🟦️.ts` gives 4 pass, 0 fail on the current tree. Another agent's edits are in the working tree (`🧾️grant-record/🟦️.ts` is modified and the schema is `MM`), and they resolved the format failure before this run. I made no change.

## ♻️ groups (11 authorizer relative path failures): the invocation was wrong, no defect

- `repo test-file` on `♻️groups/🟦️.ts` gives 13 pass, 0 fail (125 s).
- Under raw bun (`bun test`, run through `repo tools exec bun`) the isolated child tests fail with "Original parent Script process invocation required". The reported `Closed authorizer relative source path required` comes from the same cause. `registerIsolatedBuildTestV1` spawns children that need the issued script invocation envelope (`SCRIPT_PROCESS_INVOCATION_ENV`) and the pinned source snapshot that `repo test-file` provides. Without them the authorizer closure walk has no valid workspace-relative root.
- Raw bun is not a supported runner here (CLAUDE.md: use `repo`), so the failures are a harness-contract miss. The test already builds its own private repository and fixture roots and reads no host state, so I changed nothing.

## Files changed

- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🎚️elastic-reservation/🐍️.py`
