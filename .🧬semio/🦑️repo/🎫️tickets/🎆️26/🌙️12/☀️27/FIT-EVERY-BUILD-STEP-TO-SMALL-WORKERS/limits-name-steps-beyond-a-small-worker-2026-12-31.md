# 🪜️ `repo limits --all` names the build steps beyond a small worker (31 December 2026)

A small worker is a Mac with 16 GB. One job should stay below 2,048 MB. Above 1,536 MB (the library budget of the 16 GB class) two jobs no longer fit beside a working person.

## What was blind, and since when

1. **Telemetry folder.** The policy named only `.cache/b/r/m/components/build-telemetry`, the ledger of the component builds. It does so since 29 November (commit `a3fa1c8d2c7`). The plain builds write to `.cache/b/r/m/build-telemetry`; the native broker does so since it exists (first commit `2dab52f8517`, 9 December). The components folder is not wrong by itself: component builds write there (`historyRoot` = `…/components`). On this hub it does not exist, so the check saw no measured unit at all.
2. **Native reader.** The Rust twin skips every row without `peakChargedBytes` and `pressured` (since mid-December). The native broker writes neither. The TypeScript reader accepts such rows.
3. **Nothing but compile units.** Type checks, graph helpers, relay, git reads and other steps were in no list. A carved unit is measured against its raised budget, so it was not named either.

The installed native `repo` answers `repo limits` itself only while the policy file equals its built-in one (`⌨️command/🦀️.rs`: `document(...) != policy()` returns `None`). After landing the TypeScript path runs until the next native release.

## The stage

`~/.local/share/semio/limits-name-steps-beyond-a-small-worker-stage` (below `🚧️limits`):

- `🔣️.json`: `telemetry.directories` (both ledgers), new `steps` block (2,048 MB, the reason, the two guard and gate file names). The 1,536 figure is not written again: it is `memory.ceilingMegabytes`, which a test holds equal to the class budget.
- `🪜️steps/🟦️.ts` (new): the sources are the telemetry ledgers, the guard's alarm log, `lastAlarms` of every published `memory.json`, and the learned classes of the capacity gate.
- `🟦️.ts`, `⌨️command/🟦️.ts`, `🧬️schema/🔣️.json`, `📖️texts/🔣️.json` (EN and DE): row kind `step` and field `stepSources`. Only `--all` names steps. No new flag.
- `🪜️steps/🧪️tests`: cases in JSON with a schema, a Python oracle, the TypeScript test.

Row: name, kind of step, MB, the figure exceeded, times seen, last time, duration where measured, source. Above 1,536 MB `near` ("two do not fit beside a person"), above 2,048 MB `over` ("too large for one job"). Order: MB times duration; guard alarms carry no duration and follow, by MB. A missing or unreadable source and torn lines are reported; the report then never says that nothing was found.

Behaviour to know:

- `--all` exits 1 while any step is over.
- Reading the plain ledger also feeds the existing `memory` and `predict` rows. The land gate compares predictions before and after a change; with real history it can refuse a unit it did not see before.
- Step rows are not cut by the 200-row limit.

## What it says on this hub today

Run by hand, read only, from the stage text at 05:15: 48 steps, 34 over and 14 near. Sources: host ledger read, components ledger missing, guard log, fleet records and learned classes read. MB / seconds / times / last (UTC).

Compile units (telemetry of this hub only):

| MB | s | times | step |
|---|---|---|---|
| 2925 | 55 | 1 | semio_s_plugin_flow_brep_component |
| 2534 | 122 | 2 | semio_s_artifact_stdio_binary_editor |
| 2281 | 217 | 2 | semio_s_artifact_stdio_txt_tests |
| 2200 | 307 | 9 | semio_plugin_actor_input_wire |
| 2170 | 315 | 5 | semio_plugin_actor_input_decoder |
| 2009 (near) | 586 | 1 | semio_s_artifact_energy_model_snapshot_state |
| 1911 to 1552 (near) | 37 to 61 | | flow_flow_model, flow bim / dictionary / primitive / list components, semio_framework_kernel |

Operations (learned classes):

| MB | s | times | class |
|---|---|---|---|
| 8192 | 1 | 9 / 8 / 3 | slice:graph, slice:graph/kind:closure, slice:graph/efa1a36268f5 |
| 5783 | 269 | 16 | gate-typecheck |
| 4878 | 86 | 6 | gate-typecheck-small |
| 4115 | 10060 | 1 | run, run:build, run:build:@semio-tech/semio-tech-play:build |
| 4049 | 22 | 16 | command:tooling-publication-stopped |
| 3101 | 245 | 16 | typecheck-loaded-beyond |
| 2474, 2390, 2360 | 30, 1, 53 | | test-file:build-workspace-laws, slice:graph/1b203593e958, test-file:storage-graph |
| 2036, 2024, 1540 (near) | 1858, 6, 1 | | cargo:check, test-file:stage-wait, slice:graph/3f08bbea4d32 |

The exact 8,192 MB with 1 s of the graph slices looks like a booked figure, not a measured one. I did not check that.

Guard alarms (this hub and published records; no duration):

| MB | times | step |
|---|---|---|
| 6016, 4172 | 3, 1 | script: `bun …/⚡️cache/implementation/421345dbf2f90e64/…` |
| 5770, 4210, 3385 | 1, 2, 2 | tsc: `bun test … .l/3f08/pool-0, pool-1, s/repo-3` |
| 5000 (g1-m18, 03:59) | 1 | pool-child: graph inference `…/📥️inference/📦️project-node` |
| 4295 | 2 | script: relay (`📜️script.ts relay --peers …`) |
| 2908 to 2082 | 2 to 5 | units actor_input_wire, draw_member_decode, actor_input_decoder, stdio_binary_editor, hub_draw_viewer_app; wire also 2659 on g1-m17 |
| 2849 | 7 | foreign-git-read |
| 2378 | 1 | tsc with `--max-old-space-size=9000` from a ticket |
| 2341 (g1-m03) | 3 | script of the ticket PLANT-STAFFAGE-THROUGH-THE-SEASONS |
| 1892 to 1687 (near) | 1 to 3 | dwg snapshot entities, gismap viewer, actor_input_decoder (g1-m21), draw editor app |

## The native part: not compiled

`~/.local/share/semio/limits-name-steps-beyond-a-small-worker-native-CHECK-ONLY-stage` holds only Rust: the reader takes both ledgers and rows without the two fields, `⌨️command/🪜️steps/🦀️.rs` is the twin of the step check. It is **not compiled and not tested**. Two checks were started in slot 0; both were ended by the coordinator for memory before the crate was reached (the second was still walking the tree).

Until it lands, the two differ: the Rust source on live still reads `telemetry.directory`, which the new policy no longer has. The installed binary is safe (it steps aside). A native build made from live between the two landings would include the new policy, answer itself, and see no telemetry and no steps. So the native stage must compile and land before any native release.

## `history.rs` (not touched)

`🎟️admission/🏔️ceiling/history.rs` reads the unit peak for the compile admission (`peak_megabytes`, used through `mod history` of the ceiling). `history_files()` names only `components/build-telemetry/…`, and its row schema asks for `peakChargedBytes` and `pressured`. So it sees component builds but no plain native unit: the admission books those without their measured peak. A fix would add the plain ledger and accept the broker's row shape. That changes what admission books, so it is a native stage of its own and your decision.

## Landing

1. TypeScript stage: `landing-renews-tools.py` 1 (renews the tools: needs a window). `restarts-services.py`: restarts `cache`. `stage-reach.py`: STOP, `native 2` (`🔣️.json`, `📖️texts/🔣️.json` are inputs of the native program), and it asks for more than one landing step.
2. Then the native stage, after a compile and the native test `⌨️command/🧪️tests` with an executable.

Roll back: the landing keeps the former texts; the rollback stage of `repo land` restores them. The new files are removed with it. No data format or store is changed.

## Tests

__TESTS__
