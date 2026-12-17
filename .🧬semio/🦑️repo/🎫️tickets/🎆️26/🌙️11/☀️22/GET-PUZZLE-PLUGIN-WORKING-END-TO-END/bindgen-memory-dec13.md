# wasm-bindgen memory of the Puzzle core: forecast against measurement (draft for the coordinator)

Worker rule: no shared build code was changed. Everything below that changes code is a proposal.

## Facts

Measured (by the coordinator, from the guard and the chain log):
- Input: `core13/semio_hub_puzzle_component.wasm`, 174 996 228 bytes = 167 MiB (about 140 MB code, 22.6 MB names, 2.4 MB debug).
- The bindgen process of the chain, with a 5700 MB grant, was cancelled by the memory guard at 6239 MB resident; with a 6200 MB grant it ran to "Finished browser bindings" and then received 143 (log `🗑️generated/brw13-bindgen.log`, outer run `20261213T010331376Z-3365931-rw61ye`, exit 1). Output: `semio_puzzle_bg.wasm` 162 232 245 bytes, valid.
- Peak: more than 6239 MB. The true peak of the finished run is NOT available: the inner `repo capacity run --memory=6200 -- wasm-bindgen ...` left no `run.json` under `.cache/f/runs` (only the outer python run is recorded, state failed, exit 1), and the unit ledger of `~/.cache/semio/host-capacity` holds no bindgen row. Read it from the guard record of that moment if it is kept; otherwise the figure to quote is "above 6239 MB (guard reading)".
- The ticket tool `stage-managed-bindgen.py` stages the pinned CLI with the driver's reduced-memory Walrus, so even this peak is that of the reduced-memory generator, not of the stock tool.

Read (code):
- Forecast: `baseMegabytes + megabytesPerInputMegabyte * inputMiB` = 512 + 24 * 167 = about 4520 MB (`🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🛠️post-link/🧬️schema/🔣️.json` line 12, formula in `🛠️post-link/🟦️.ts` lines 26 to 29).
- Cap: `Math.min(budget, ...)` with `budget = workerClassOfPolicyV1(policy).postLinkMegabytes`, which is 2048 for the 16g class (`🏗️native-build/🎟️admission/🏔️ceiling/🧬️schema/🔣️.json` line 19). So the cold grant of this step is 2048 MB, not 4520 MB.
- Stage memory (`🧩️component-pass/🧮️stage-memory/🟦️.ts`, docstring) knows the same: wasm-opt held 4123 MB for a 105 MB core and its schema row says 4128 MB, so the "uncapped" estimate is used there, the cap only in the admission path.
- wasm-opt does not run for the Puzzle component (`🌎️hub/🧩️compositions/🧩️puzzle/🧩️component/📦️packages/🦀️rust/Cargo.toml` lines 23 to 28, and `--no-opt` in prototype mode, `🕸️wasm-build/🟦️.ts` line 184). `bindgen.args` is `[]` (`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🕸️wasm/🔣️policy/🟦️.ts` line 87).

## Consequence

The official step is first admitted with at most 2048 MB (cap) while it needs more than 6239 MB. The guard sees a process far above its grant under swap pressure and cancels it (the "danger" rule: resident plus owned swap above the grant). The official run therefore dies at its first attempt, and learns its peak only if the peak is recorded before the cancel; the chain that restarted at 6200 MB shows that the step itself can finish.

## Smallest fix (proposal, not applied)

1. Raise the per-MiB factor of wasm-bindgen from 24 to 38: 512 + 38 * 167 = 6858 MB for this core, above the measured 6239 MB, still about 36 MB per MiB for larger cores. File and line: `🛠️post-link/🧬️schema/🔣️.json` line 12 (`megabytesPerInputMegabyte`).
2. Take the cap for tools out of the cold forecast, or make it the host's reachable budget: `🛠️post-link/🟦️.ts` line 28 `budget` uses `postLinkMegabytes` (2048) while the class has `finalMegabytes` 4096; a link-class tool of this size needs a class value of at least 7000 MB (capacity clamp rule of the repo is at most 7000 MB). File and line: `🏔️ceiling/🧬️schema/🔣️.json` line 19 and the `Math.min(budget, ...)` in `🛠️post-link/🟦️.ts` line 29. Without it, change 1 has no effect.
3. Tests: next to `🛠️post-link/🧪️tests/🟦️.ts` a case that a 167 MiB input yields at least 6239 MB and no more than the clamp of 7000 MB.
4. Optional, reduces the need: `--remove-name-section` in `bindgen.args` (22.6 MB of names less to parse); costs readable wasm stack traces.

The 143 after "Finished browser bindings" is the scheduler or guard ending the process while it writes its end state; it is not an error of the core.

## Same kind of finding: `@semio-tech/framework-rs:generate` (13 December, 03:08 and 03:17)

The host memory warden cancelled `bun ./script.ts generate` (pid 3860318) inside the official Puzzle build. It held 2276 MB, 1201 MB above its grant of 1075 MB, with the swap in use at its danger ceiling. The declared reservation is too small for this target, so the scheduler starts other work next to it and the warden then picks it as the largest process over its grant. Proposal for the coordinator: reserve what the target really uses (about 2400 MB).

It happened in both passes of the run (about 03:08 and at 03:17), so the whole build failed after 43 minutes. Second point for the coordinator: after the second failure Nx went on with unrelated tasks and the build reported nothing until the end; and the message says "none of its failed tasks printed anything of its own", although the log has `error: Framework Cargo stopped: exit SIGTERM`.

## The browser core compile starves next to free memory (13 December, 04:05)

Seen on `repo run @semio-tech/puzzle-plugin:wasm --parallel=1` (`🗑️generated/off13b-build.log`), nothing else of this ticket running:

- CPU 93 to 95 % idle, 8.5 GB of memory available, no swapping, yet units wait up to 60 s each.
- `SEMIO_HOST_CAPACITY_PLAN` of the run: `jobs 1, memoryMegabytes 2048, fixedMegabytes 1434`, so roughly 600 MB are left for units (log: budgets of 448 and 683 MB).
- A unit asks for a larger grant (`cargo-growth`, 1314 MB), gets it after 0 to 1 s, and then the queue reports: "1314 MB of the compile memory of this machine are held by exclusive units and the other processes of the build, the 0 running unit(s) hold 0 MB". My reading, not proven: the growth granted to this very unit counts as foreign load, so it blocks its own start until a timeout.
- Effect: about 20 units a minute, so a core of about 1300 units takes roughly an hour.

Proposal for the coordinator: count a `cargo-growth` grant towards the unit it was granted for; and size the plan of a single large wasm task by what the machine can give, not by `--parallel`.

## Official run of 13 December, 06:24: cancelled in the bindings step

- The browser core compiled completely (148 min). wasm-bindgen was admitted with the capped 2048 MB, and the guard cancelled the process group at 8666 MB (swap at its danger ceiling, 110 MB free). This confirms the forecast above: the official target cannot finish on a 16 GB worker under the present cap.
- The run then reported "A task failed because its inputs were edited while it ran" and began a second pass. No product source was changed after the start (checked by modification time from 03:25); the real cause was the guard.
- The saved core went through the same step with a proper 6200 MB reservation in under a minute (`🗑️generated/browser-linked-13b/package`). The wrapper ends with 143 after "Finished browser bindings", as before; the module is complete and loads.

## Function names are more than half of the package

| | core | package | names in the package | code |
| --- | --- | --- | --- | --- |
| own build, 02:06 | 175.0 MB | 162.2 MB | 19.7 MB | 132.1 MB |
| official build, 06:24 | 291.6 MB | 337.4 MB | 194.0 MB | 132.9 MB |

Measured with `wasm-sections.py`. The code is the same size, so the official profile carries much longer symbol names. The bindings step has to parse them all, which probably explains part of its memory need (not measured). `--remove-name-section`, or shorter symbol names in the profile, would more than halve the package.
