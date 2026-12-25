# Browser workstream (energy-browser)

Started 2026-12-23 19:25. No component build, server or browser run yet. Nothing below was compiled with cargo or run in a browser; "checked" means reading, `rustfmt`, Python/ajv/SQLite oracles and `tsc`.

## Ready to mount (code and mount lines written, reviewed by reading; expect compile errors)

Order and exact lines: `mount-plan.md`.

| Step | Content |
| --- | --- |
| 1, 1b | ledger layout (sizing, setpoint hours, months) and their display |
| 2, 5 | chart hover and keyboard readout; findings table |
| 3, 4 | hide/isolate zones; orthographic plan view |
| 6, 7, 8, 9 | schedule profile; multi-edit; arrange zones; library bundles |
| 11, 12 | empty-model guidance (after weather step 1c D); month selector |
| 13, 15 | parametric runs: pure parts, then feature. Prove first: re-dispatched verb keeps the results window; one verb publishes config and a host effect |
| 14 | SI/IP units (messages and command forms stay SI, `si-ip-open.md`) |

Weather carried by the model (1c), doors and row 1 are energy-editor's and energy-engine's sections of the same plan.

## Needs a compiler

| Item | What is missing |
| --- | --- |
| Compact move (`move-selection`, tag 400) | stepwise planner without the quadratic passes, `GeometryRowsPreparation`, door rows (2a). Design, targets, fixtures, oracle written. energy-browser writes the rest in its own cargo slot |
| Id-limit load test (framework store) | superseded by BIM's guard (edits stop at 7,936); left unmounted |

## Design only

| Item | Why |
| --- | --- |
| `apply-batch` (402): multi-edit, delete, bundles, match-zones | needs a new preparation category; reference payload, diff and inverse written |
| `apply-arrangement` (403): copy, array, mirror, rotate, storeys | planner and `match_zones` must first move into the mutation kernel |

## TypeScript tests run (bun 1.4.2, one at a time, 600 MB cap)

| Test | Result |
| --- | --- |
| renderer `open-with` | 12 pass |
| gesture oracle, doors gesture oracle | 5 pass, 4 pass |
| results twin, monthly | 1 pass (after fixing its Ajv import), 1 pass |
| chart readout, chart quiet (bun with a jsdom shim; vitest passed 600 MB) | 12 pass, 5 pass |
| publication twin | 1 pass (after energy-editor moved `test_effect` and I updated the stale `next_action(cx, claim)` marker) |
| renderer `media-export-and-natural-files` | does not load: shared `TiledMapHost/🔍️place-finder` imports a missing `../🔎️place-search/🟦️.ts` |

## Conditions before a build is called usable

- BIM's guard (nothing is saved that does not open) is live. The size patches do not refuse new edits, and guest save and hub outgoing edits are unchecked (`document-size-limit.md`, "Against BIM's guard").
- Until the compact mutations land, a 500-zone model takes at most 2 drag-all gestures and 16 multi-edits before the 8,192-id limit (computed, not measured).

## Acceptance suite and audits

| Item | State |
| --- | --- |
| `acceptance/` (boot, weather 05, large model 06, authoring 70–78, results/IO/UI 80–88, waves 90–98c, console 99) | `tsc --strict` clean in own files; never run; labels of unlanded features likely need correction; unlanded checks report `missing` |
| UX gap audit | `ux-gap-audit.md` |
| Playground route | read only, no TypeScript defect found; `energy-react` added to `.claude/launch.json` (port 6106) |
| Component build, browser suite, manual use, screenshots, measurements | not started, waiting for energy-main's go |

## Defects found by reading

| Defect | Owner | State |
| --- | --- | --- |
| Weather controls outside any tree section, dropped by React | energy-editor | accepted |
| Refusals, choice labels, zone table headers, German decimals, chart description, second import path, "Add id" without picker | energy-editor | accepted, reported fixed in code |
| Examples `bestest-600FF/900FF` missing from the playground list | energy-editor | renamed; check 15 entries on first serve |
| Committed energy component descriptor is stale (Dec 20) | energy-browser | regenerate after the component builds |
| Clicking a row with children also folds it (deliberate in the shared tree) | shell | judge in the browser |

## Crate source limits

`crate-limits.md` (approved per-crate rows applied): over in the build now `editor-edit` and `mut-window-layer`, `mut-model` from mount step 1c; no other crate is over in the build, xlsx included. Repeat the check after the splits.

## Handover for the next session (written 2026-12-23 about 22:40)

Read `fleet-coordination.md` first; its rules override this list. A file `.cache/energy-goal/no-cargo` means a pause: no cargo, no `repo` command, no test browser.

### 1. Before the component build

1. energy-main's go; BIM reports its link over; the energy plugin crate is green for native; lock files refreshed after the crate splits.
2. Recount the crates (only one such script at a time, about a minute per group; ten groups, then the report):

```bash
S=.cache/energy-goal/crate-count; rm -rf $S; mkdir -p $S; T='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END'; for i in 0 1 2 3 4 5 6 7 8 9; do SEMIO_LANGUAGE=en repo tools exec --light bun -- "$PWD/$T/🧭️crate-limits.ts" $i/10 "$PWD/$S" || break; done; SEMIO_LANGUAGE=en repo tools exec --light bun -- "$PWD/$T/🧭️crate-limits.ts" report "$PWD/$S"
```

   The script applies the approved `unitLimits` rows. It skips `🧬️mutations/🧭️selection` (remove that condition once its two geometry modules have moved). The run behind `crate-limits.md` used the same script.

### 2. Component build and serve

- Memory: more than 5 GB free above the 3276 MB floor, about 8.5 GB available. BIM's grants were 4929 and 5116 MB, and one build was ended by SIGTERM. Check `repo capacity status`. One component build on the machine.
- Snapshots: a capture prunes old checkout snapshots, BIM's included. `serve-energy-frozen.ts` holds every existing snapshot while it runs and serves port 6106:

```bash
T='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END'; repo tools exec --light bun -- "$T/serve-energy-frozen.ts"
```

   After a first capture, reuse it with `--reuse <digest>` (`.cache/energy-frozen/digest.txt`). For any other script that captures, first run `hold-snapshots.ts <pid>`. Without a freeze, the `energy-react` entry of `.claude/launch.json` builds the live tree.
- Do not touch BIM's snapshots, build image or server. The build image had 4–5 GiB free early in the evening; BIM's script requires 6 GiB for its component build.
- After the component builds, regenerate the stale committed descriptor: `repo run workspace:components -- describe energy`.

### 3. First acceptance run

```bash
T='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END'; repo tools exec --light bun -- "$T/acceptance/run.ts"
```

- Report: `🗑️generated/acceptance/report.md`, with screenshots. Parts run by name, for example `run.ts weather`; `00-boot` and `99-console` always run. Exit 1 = a failure, 2 = only `missing` (unmounted features).
- Never run yet: expect selector and label corrections first. Scenario `05-imported-weather.ts` runs right after boot.
- Then use the editor by hand in the built-in browser, check that 15 examples are listed, and measure (scenarios record start, edit, annual run and memory).

### 4. Open items

- Missing `TiledMapHost/🔎️place-search`: the folder exists again (energy-main took it over). Rerun renderer `media-export-and-natural-files`, which did not load before:

```bash
repo test-file --language en -- '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/💾️media-export-and-natural-files/🟦️.ts'
```

- Mounts follow `mount-plan.md`; the compact move is mine to finish in an own cargo slot (stepwise planner, `GeometryRowsPreparation`, door rows).
- BIM's document guard and id guard must be live before a build is called usable.

## Holds
- No component build until energy-main's go.
- While `.cache/energy-goal/no-cargo` exists: no cargo and no `repo` command.

## Build base changed (2026-12-24, 10:50)
The release is built from the sealed tree `~/.l/3f08/c/9fa2e6d678e2`, not from live: see `energy-tree.md`. Waiting for energy-editor's check of the crates in it.
