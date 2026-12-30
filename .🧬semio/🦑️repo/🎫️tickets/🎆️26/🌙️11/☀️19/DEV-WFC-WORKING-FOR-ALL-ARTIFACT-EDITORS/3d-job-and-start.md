# 3D job fault and slow start (27 December, static site on :8791, release core of 24 December)

Load on the machine during all measurements: 4 to 18 (cargo builds). Times only compare runs with each other.

## A. `undeclared refusal interactive-job.undecodable-fault: job-session.terminal-fault`

### Cause of "undecodable" (read, proven by a failing then passing test)
- `🧰️framework/🔨️modules/🧵️job/📬️outcome/👷️worker/🦀️.rs:4`: the native worker's prepared fault is the bare bytes `job-session.terminal-fault`, not Fault JSON.
- `PluginRuntime/📬️typed-result/🟦️.ts` (`typedOperationFaultError`): every payload that was not Fault JSON became `interactive-job.undecodable-fault`, and no table declared either code.

### Fix
- The decoder keeps a bare dotted code as the fault's code (`BARE_FAULT_CODE`).
- `job-session.terminal-fault` is declared with English and German words: TypeScript table `🎠️kernel/🏷️notice-labels`, Rust mirror `🎠️kernel/📜️history/🦀️.rs`, fixture, schema prefix `job-session`.
- Test `📬️typed-result/worker-fault.test.ts` reads the code from the job's own fixture. Red before (`undecodable`), green after (2 pass). Fixture equals TypeScript table and passes its Ajv schema (checked by script).

### Why the worker stopped (read in `serve2`; not reproduced)
- In `serve2`, `👷️worker/🎟️authority/🦀️.rs` sets `fault_pending` only for (a) a quarantine: 4 consecutive callbacks over 8 ms wall time, or a clock fault (about line 285), (b) step sequence overflow. In practice (a).
- The live tree adds a third path: a refused turn (`🧰️mounted-and-batch-sessions/🦀️.rs:37`, `refuse_original_turn`). Not in the served build as far as `serve2` shows it.
- Not reproduced: 4 solves (load up to 18), 47/47 each time, no console error. So which job was stopped, and why it was reported next to a finished solve, is unproven. Inferred: a wall-clock quarantine under load, possibly of another operation than the solve.
- Refuted hypothesis: the stale `callback_verdict` counted again on receive-only turns. `receive_outcome` never returns `Ok(false)`, so it cannot be counted more than once.
- To find it next time: `localStorage.SEMIO_RUNTIME_DIAGNOSTICS = "1"` prints `worker quarantine at {site}/{stage}: ...` and, in newer builds, `worker job fault cause`.

## B. Empty view after opening `/grid3d/`, `/wfc3d/`

Not reproduced at more than 20 s. Measured in an own browser tab (Apple M4, ANGLE Metal):

| Run | Scene on screen |
| --- | --- |
| `/grid3d/`, `/wfc3d/`, warm package cache | visible in the screenshot about 3 to 4 s after navigation |
| `/grid3d/`, package cache cleared | canvases at about 5 s |

- Cold grid3d: progress notice "Preparing the program" (50 MB download, 340.8 MB unpacked) until about 2.4 s; "Opening example" toast after it; at about 5 s a screenshot shows the shell with empty windows and no toast.
- After the shell mounts: first guest refresh 0.55 s to 1.9 s, first patch install and paint about 1 s under load (`semio.hop.*` measures). No long task over 100 ms was seen.
- 3D against 2D, alternating runs: `grid2d` first refresh 554 and 1425 ms, `grid3d` 1480 and 1314 ms; first paint 200/683 ms against 654/642 ms. The spread between runs of one editor is as large as between editors. No 3D-only cause was measured; shader compile inside the first paint is inferred only.
- Missing loading notice: the served build has only the small toast. The live tree already has a full cover with progress and cancel while an example opens (`🏛️ShellHost/🔎️command-bar/🔶️scope/🟦️.tsx`, `documentSwitchesV1.begin`, `DocumentSwitchCoverV1`), which `serve2` lacks. Unproven: whether that cover stays until the first scene paint (it ends when the example action resolves).
- No source change for B.
- Not tested: a hidden tab (throttled frames) as the cause of the 20 s observation.

## Files changed (live)
`3d-job-and-start.patch` holds the same change for `serve2` (6 files; `patch -p1 --dry-run` is clean). Nothing in `serve2` was edited.

## Checks not run
- `repo test-file` could not run the test: first `Cannot find module '@semio-tech/ui-contract/colour/spaces'` for the existing `fault-notices.test.ts` in the replica, then a capacity timeout (exit 75). The new test was run with the cached bun runtime directly.
- Rust was not compiled (cargo owned by another agent); the Rust change is one table row.
- Effect on the served site needs a new shell build.
