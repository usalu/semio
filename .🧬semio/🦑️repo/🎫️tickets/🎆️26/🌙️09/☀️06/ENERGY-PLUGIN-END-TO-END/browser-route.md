# Energy editor: browser route (state 2026-12-23 10:36, paused before the first build)

No component build, server or browser has been started. Nothing below the "Commands" heading has run yet, so there are no test results, durations or measurements.

## Prepared
- `.claude/launch.json`: entry `energy-react` (`repo ./📜️script.ts dev playground energy react prototype`, port 6106, from the generated playground registry; wgpu is 6206). It builds from the live tree.
- `serve-energy-frozen.ts`: serves from one captured copy (`--source-cut`, or `--reuse <digest>`). Logs and `digest.txt` go to `.cache/energy-frozen`. It holds every existing checkout snapshot while it runs.
- `unit-lookup-preload.ts`: unit cache workaround for BIM blocker g1-m15-392, loaded by the serve script.
- `acceptance/`: `run.ts`, `lib.ts`, one file per scenario in `scenarios/` (boot, examples, tree and 3D selection, edit/undo/redo/reload, cancel and annual runs for BESTEST 600 and 900, export/import, German/English and keyboard, console errors). Timings and memory are recorded by the same run.

## Commands (not yet run)
```sh
T='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END'
repo tools exec --light bun -- "$T/serve-energy-frozen.ts"                 # port 6106
repo tools exec --light bun -- "$T/serve-energy-frozen.ts" --reuse <digest>
repo tools exec --light bun -- "$T/acceptance/run.ts"                      # all scenarios
repo tools exec --light bun -- "$T/acceptance/run.ts" run exchange         # by name part; boot and console always run
```
Report: `$T/🗑️generated/acceptance/report.md`, `report.json` and screenshots.

## Verified so far
- All new TypeScript files bundle.
- The preload loads and patches the unit store (`lookupUnitV1`); the effect on hit rate is BIM's measurement, not repeated here.
- The headless Chromium of the repo exists (`.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright`, revision 1248).

## Found by reading (not run)
- A repo source capture prunes checkout snapshots beyond 3 retained, under 20 GiB free or above 8 GiB total, unless a live process holds them: `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts:434` and `:588` (`pruneCheckoutBaseV1`). Four BIM snapshots exist, so an unguarded capture can delete them.
- Unit cache lookup compares a variable its entries record as absent: `…/⚡️caching/🦀️cargo/🗃️unit-cache/💾️store/🟦️.ts:249`.
- `serve-energy-react.sh`, `activate-energy-react.sh`, `describe-energy.sh` of ticket 26/09/16 are stale; the two files above replace them.

## Risks for the first run
- The build image `~/.l/3f08/x/p-16c1dec9/m` had 4 to 5 GiB free, shared with BIM; BIM's script requires 6 GiB for its component build.
- Host disk fell from 30 to 24 GiB free while waiting. Below 20 GiB the repository's pruning gets more aggressive.
- The selectors in `acceptance/` come from reading the shell and editor sources; expect corrections on the first run, above all menu, settings, run state and export/import.
- A capture freezes the tree but does not repair a half-arrived or half-edited source set; take it after the 10:03 lock regeneration and when the energy workspace compiles.
