# Row 12: parametric runs

`A` = `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any`

## What the user does

Pick up to three inputs, type the values of each, start. The document as it is runs first (baseline), then every
combination, one at a time through the existing `energySimulation` tool run. Progress shows finished runs and the
share of the current one; cancel stops the queue. Results appear in the existing run comparison: baseline as the
current column, one column and one difference column per variant.

## The document is never mutated

A variation is applied to the numerical `Model` the run job captures from its base snapshot, a private copy that
dies with the job. No mutation is emitted, nothing enters history, undo or replication. Applying variations to the
snapshot instead would need the store's apply capability and would put trial values one call from the document.

## State

| State | Class | Where |
| --- | --- | --- |
| Axes as typed, sort, chosen run | persisted local-only | `ResultsViewState` of the window |
| Queue and its figures, as its event journal | persisted local-only | `ResultsViewState.parametric_journal` |
| Which window holds the normal run back | persisted local-only | `EnergyModelConfig.parametric_hold` |
| Kept comparison | unchanged | results window config |

The journal cannot be ephemeral: the job factory reads it from the starting window's config
(`ToolRunJobRequest.window_config`); it has no window transient.

## Variants, manual runs and edits

- Variants run on their own tool `energyParametricRun` (job of the energy simulation, `Freeze`/`Resume`), so they
  have their own lane and every window that reads `energySimulation` ignores them. Each variant run is dismissed once
  read; the last normal results are then the window's view again.
- Each variant result carries `VariantTag{queue, round, entry}` in its step log; a normal run carries none. Only the
  tag of the current entry makes a run count, never its run number.
- While the queue runs, a normal run's job refuses with the reason and the simulation window says so and offers to
  cancel. A plugin cannot grey the framework's start button. Losing the hold cancels the queue.
- No mutation is emitted. After an edit the run in progress finishes, the queue ends `superseded` and offers
  "Continue with the changed model" (the baseline runs again, then what had not run; earlier variants stay, marked,
  outside the comparison) or "Discard these runs". Applying is refused while the queue is active.
- Only a failed or cancelled baseline ends the queue on its own; a run that never appears within 30 s fails.

## Variation (`A/🧵️simulation-session/🎛️variation`)

| Parameter | Target | Unit | Admitted |
| --- | --- | --- | --- |
| `materialThickness` | one material | m | 0 < v ≤ 2 |
| `materialConductivity` | one material | W/(m·K) | 0 < v ≤ 500 |
| `windowUValue` | one window or all | W/(m²·K) | 0 < v ≤ 10 |
| `windowShgc` | one window or all | – | 0 ≤ v ≤ 1 |
| `northAxis` | none | ° | -360 ≤ v ≤ 360 |
| `infiltrationRate` | one or all | 1/h | 0 ≤ v ≤ 50 |
| `lightingPower` | one or all | W/m² | 0 ≤ v ≤ 200 |
| `equipmentPower` | one or all | W/m² | 0 ≤ v ≤ 500 |

Only inputs the engine honours are offered. A choice that would change nothing is refused, not run: a window whose
optics come from a glazing construction, an infiltration object whose method is not scheduled air changes.
Setpoints are left out: they are schedules, and shifting one schedule shared by several users needs its own rule.

Limits: 1 to 3 axes, 1 to 8 distinct finite values each, no two axes on the same input of the same entity, at most
16 runs including the baseline. Expansion is the full product, the last axis fastest; run 0 is the empty variation.

## Queue (`A/🧵️simulation-session/🚦️run-queue`)

CQRS: command methods (`start`, `observe`, `cancel`, `skip`, `supersede`, `continue_with`, `discard`, `beat`,
`resume`) read the state and return events; `apply` alone changes it.

| Event | Cause |
| --- | --- |
| `Queued` | start: plan, base revision, queue number |
| `Requested { index }` | the next run is to be started |
| `Dispatched { index, attempt }` | one driver beat while the start is wanted |
| `Bound { index, run }` | a run carrying this entry's tag appeared |
| `Advanced` | its progress |
| `Completed { index, outcome }` | complete and read |
| `Failed { index, reason }` | faulted, unreadable or never started |
| `Cancelled { index }` | one entry cancelled by the user |
| `Resumed { index }` | "Continue if stalled" |
| `Continued { base_revision }` | go on with the changed model |
| `Discarded { queue }` | forget an ended queue |
| `Ended { end }` | finished, cancelled, superseded, baseline failed |

## Comparison (`A/✏️editor/📊️results/🆚️parametric`)

Status table (every run), ranked table (every finished run × all 13 figures, sortable by each in both directions,
unavailable figures last) and the existing `comparison_table` of the baseline against the three best ranked. A finished
run can also be kept into the window's existing kept runs.

## Completion trigger: verdict (by reading, nothing run)

**Possible without any framework change. Row 12 is not blocked by the framework** (its feature mount is still unwritten).

`F` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`.

| Question | Finding |
| --- | --- |
| May the job port carry the effect? | Yes. `dispatch` queues any `Effect` (`F/📜️declaration/⏯️tool-run/🦀️.rs:136`; only `LoadOperationDocument` is held back, :158-164). |
| Does it leave the guest? | Yes. `drain_tool_run_port` moves it to the effect outbox (`F/⏯️tool-run/🧵️instance/🚀️action-dispatch-and-start/🦀️.rs:210-219`) at the start of every driver turn (`…/👀️generation-watch-and-turn-driver/🦀️.rs:122`); queued effects count as pending work even on a complete run (`F/⏯️tool-run/🔁️refold-finalize-and-entry/🦀️.rs:286-288`). Law: `F/🧪️tests/🔬️tool-run-part-1/🔌️integration-seams/🦀️.rs:249`. Precedent in production code: `commit-fill` in wfc (`🖼️bitmap/…/🌡️fill/🦀️.rs:718`). |
| Does the shell perform it? | Yes. React: `🏛️ShellHost/⚡️host-effects/🟦️.ts:218` → `🔁️dispatch-media-and-extension-effects/🟦️.ts:18-47`, with `delayMs` (`🛠️ShellHelpers/🎞️media-import/🟦️.ts:107-118`); framework verbs go through `handleAction` (`🔩️plumbing/🚀️effect-dispatch/🟦️.ts:77-85`). Native: `🐚️Shell/…/⚙️settings-and-dock-persistence/🦀️.rs:242`. |
| May the job start the next run itself (`toolRunStart`)? | **No, not reliably.** A start while the lane's run is not terminal is refused `Busy` (`🧰️framework/🔨️modules/⏯️tool-run/🚦️lifecycle/🦀️.rs:364-369`), nothing retries, and the job pushes before the ledger has folded its own `Complete`. The job also cannot read the published figures. |

Design (no run-job change, replaces proposal 3 above):

1. `advance-parametric-run` is an editor command. While the queue is active it returns `Effect::DispatchAction { advance-parametric-run, delayMs: 500 }` (self-arm, like `flowEvalTick`). `start` arms it once.
2. Each turn it reads `ArtifactView::original_tool_run` and the queue, applies `observe`, and, when `requested()` is set and the last run is terminal, also returns `DispatchAction { toolRunStart, { toolId: energySimulation, windowId } }`.
3. `windowId` must be the one of the first run: the lane of a read-only run is (tool, window), so another window opens a second run beside it instead of replacing it.
4. A typed publication pops `emit.effects` from the end (`…/📬️typed-operation-unit/🦀️.rs:607`): do not rely on the order of the two effects; the delay separates them.
5. Self-arming also ends the queue when the run is aborted or faults, where the job is closed without a further step.

A push from the job at settle time (before `EnergyRunAction::Settled` returns, `🧵️run-job/🦀️.rs:576`) would only save the poll delay and still needs the re-arm, so it is not used.

Implemented as written (`A/✏️editor/🔁️parametric-reduce`, `📊️results/🆚️parametric/🚂️driver`), with the own tool of
"Variants, manual runs and edits". Read in the framework: read-only runs auto-finalize, a window's run view is the
latest read-only run started from it (`original_view_for`), `toolRunDismiss` removes a terminal run.

Unchecked: the list under "Prove first" in `wave-b.md` "Row 12", and that the shell's follow-up owner stays current
over a long queue (a session switch drops it; "Continue if stalled" restarts it).
