# Terminal refusals on the browser path (a3749 areas)

Judged by reading; no row was reproduced unless it says so. Paths are under `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/`. `R/` = `⚛️reactor/`, `TR/` = `⏯️tool-run/`. Proposed: **wait** (keep the owner, retry next turn), **split** (publish in pages), **command** (real limit: fail that one operation, tell the user, keep the actor), **invariant** (programming error, stays terminal).

## Can happen in normal use

| # | file:line | condition | error text | why it can happen | proposed |
| - | --- | --- | --- | --- | --- |
| 1 | `TR/📒️driver-and-ledger` `retain_original_receipt` | effects above the opening quote, depth 0, slot occupied | ToolRun original receipt has no unchanged granted transport slot | seen live (synthetic-orbit, dense stereo) | **fixed**: slot covers what was posted |
| 2 | `R/🔄️turn/🩹️reconcile-drive-and-publication-receipts/🦀️.rs:180` | receipt slot > remaining, without a receiving scope | original publication receipt exceeds its producer or remaining caller authority | a quote taken in another turn slice than the collector's | wait (post the progress, never compare a quote to live credit) |
| 3 | `R/🏃️runtime/🧰️ops/🧾️typed-operations/🦀️.rs:132` | interaction receipt > grant or > remaining | original interaction receipt exceeds its caller grant | remaining is read after the same turn spent credit | wait (same rule as row 1) |
| 4 | `TR/🧵️instance/👀️generation-watch-and-turn-driver/🦀️.rs:132` | unposted receipt > live credit at the end of the drive | job child receipt exceeds original remaining retained grant | a helper funded against an earlier snapshot | wait: fund against live `cx.retained_grant()` at the effect |
| 5 | `TR/🧵️instance/📤️publication-and-member-refresh/🦀️.rs:50` | publication floor > turn ceiling | original ToolRun publication needs … at once, but no turn grants more than … | one publication item larger than a whole turn (large mesh/op) | split; else command (fault the run) |
| 6 | same `:112` | digest does not advance in an untouched turn | original ToolRun publication digest does not move in a fresh turn | same as 5 | split; else command |
| 7 | `TR/📒️driver-and-ledger/🦀️.rs` `retire_step` | retirement demand > turn ceiling | tool run retirement needs … but no turn grants more than … | one retained owner (result backing) larger than a turn's release/copy | split the backing; else command |
| 8 | `TR/🎞️tick/🎮️operations/🦀️.rs:247,252` | native close demand or fuel > ceiling / quote refused | native retirement close needs … / work quote was refused | same as 7; 252 also when the turn's fuel is already spent | 247 command, 252 wait |
| 9 | `TR/🎞️tick/🎮️operations/🦀️.rs:18` | construction not funded | original tool construction is not funded | turn credit spent before construction | wait |
| 10 | `TR/🎞️tick/🎮️operations/🦀️.rs:140` | provisional ops > `TOOL_RUN_PROVISIONAL_OPS_MAX` | original run operation count exceeds its declared bound | a long reconstruction with many ticks | command (fault the run with the bound) |
| 11 | `TR/👥️member-owners-and-visitors/🦀️.rs:326`, `TR/🧵️instance/📤️…:251`, `TR/🧵️instance/🧹️…:49` | member-run emission not mounted | … requires genuinely granted typed operation decoding / admits their unchanged full grant | every member-store run that finalizes with ops | command until the issuer exists |
| 12 | `🪟️window/🦀️.rs:524,618,822` | lanes/trace need more nodes or bytes than one body holds | scene-resource.metadata-capacity | large mesh beside a full trace (seen live: blank Model window) | split (page lanes); trace reservation landed |
| 13 | `🪟️window/🦀️.rs:912` | body exceeds fixed node/child capacity | ui.fixed-capacity | long lists in a panel (Tasks, Attempts) | split (paged tree) |
| 14 | `🪟️window/🫧️transient/🦀️.rs:747` | transient snapshot > publication envelope | … exceeds its retained publication envelope | view state growing with the data set | command |
| 15 | `R/🔄️turn/📨️event-dispatch/🦀️.rs:80,202` | dirty-surface / dirty-intent table full | ui.dirty-surface-capacity, ui.dirty-intent-capacity | a burst of UI events with many panels | wait (keep the event, apply backpressure) |
| 16 | `R/🔄️turn/🎨️dirty-surface-render/🦀️.rs:53,103` | deferred render ring full | fixed dirty surface deferred authority saturated / ui.dirty-surface-deferred-capacity | many large surfaces waiting for credit | wait (coalesce by surface) |
| 17 | `R/🔄️turn/📨️event-dispatch/🦀️.rs:165` | extension request slots full | original extension request slots are full | concurrent extension calls | wait |
| 18 | `R/🏃️runtime/🧰️ops/📄️document/🦀️.rs:369` | binding slots full | plugin.document-backbone.binding-capacity | many open documents | command |
| 19 | `R/🔄️turn/📥️receiving/staged.rs:38` | wire > staging limit | staging.resource-limit | importing a large image/video in one wire | split (page the upload); else command |
| 20 | `R/🔄️turn/📥️receiving/📦️completed/🦀️.rs:43` | host answer > input ceiling | original answer exceeds the declared input ceiling | large file read answered in one piece | split; else command |
| 21 | `🎞️media/📤️structured/🦀️.rs:25`, `…/🔤️json/🦀️.rs:143` | export > caller byte limit | media exceeds its bounded output size / controlled JSON output exceeds caller limit | exporting a textured mesh | command |
| 22 | `🎞️media/📤️structured/🔤️json/🦀️.rs:141` | next phase not fundable | structured JSON cannot fund its next source phase | turn credit spent | wait |
| 23 | `🎞️media/🛫️intrinsic/🦀️.rs:29` | frontier > receiving grant | intrinsic media frontier exceeds original receiving grant | large media value | split; else command |
| 24 | `🎞️media/📤️snapshot/🦀️.rs:63,70` | snapshot > output ceiling / page allocation refused | native snapshot prefix exceeds output authority / Pack output page allocation refused | large document; memory pressure | 63 command, 70 wait then command |

## Already non-terminal (no change)

`R/🔄️turn/📬️task-resumes-and-wire-effects` (timer and job-render capacity: shell fault effect), `R/🔄️turn/🧵️spawned-jobs` (job.queue-full answered to the job), `R/🔄️turn/🎨️dirty-surface-render:96` (deferred), patch over the turn byte budget (returns to its slot), `🏃️runtime/🔄️exchange` invocation-result capacity (dispatch fault frame).

## Stays terminal (invariants)

Depth/size arithmetic overflows, "requires its funded terminal close" owner states, `shares a fixed-page turn` (host protocol breach), wire-shape limits in `🛡️wire-limits` (host bug; command when the action body is user data, `:334`, `:383`, `:393`).

## Does the whole actor have to stop?

No, not for most of these. Today:

- The guest returns `OriginalTurnFailure`; the component bridge (`component-bridge-source`, `poll`) marks every `semantic` refusal as `isTerminalPollError`, and the shard worker posts `trap`, so the host terminates the actor.
- The same bridge does **not** poison its original source for a `semantic` (or authority `work-limit`) refusal: the receipt is accounted and the next call would be admitted. The terminal marking is a policy, not a necessity of that layer.

What must not happen is catching it at the top of the turn: effects, frames and UI patches collected so far are dropped with the failed turn, and a half-advanced owner stays mounted. The clean boundary is one level down, where the owner of the operation is known:

| Failure domain | Where to catch | What the user gets | What exists |
| --- | --- | --- | --- |
| Tool run | `drive_tool_run_turn`, around `drive_selected_tool_run` / `refold_tool_run` | run state Faulted with a Danger step carrying the reason; provisional ops discarded by the normal abort | `fault_tool_run(run, generation)`, Faulted panel |
| Command / typed operation | the operation owner in `advance_typed_operation_publication_turn` | that operation answers `fault`; owner retires under funded turns | command ingress `fault` answer, dispatch fault frames |
| Surface render | reconcile | that surface shows the render fault | `take_render_fault`, `shell_fault_effect` |
| Media export/import | the export/import job | job fails with the reason | job fault bytes |

Rule for a shared helper: a refusal is either `Wait` (nothing was mutated; keep the owner), `Fail(domain)` (retire this owner, emit one fault with a stable code and en/de text, continue the turn) or `Trap` (`context_refusal`/`receipt_refusal` set, or `InvariantViolated` from custody). Posted progress stays accounted in all three. A `Wait` that repeats without progress in untouched turns must become `Fail`, as `COMMAND_STALLED` already does, so nothing spins. The stable code (for example `turn.demand-exceeds-turn`, `turn.declared-bound`) is what the shell translates; guest prose stays diagnostic only.

Limits of this inventory: found by pattern search plus reading of the listed lines, not by exhaustive control-flow analysis; presence and checkpoint paths in `TR/` showed no capacity refusal of their own.

## Implemented (containment)

- `🧰️framework/🔨️modules/🧵️job/🚧️turn-verdict/`: `turn_verdict` (wait while the need fits a whole turn and fewer than 64 idle turns passed), `TurnRefusal`, `TurnPatience`, `contained_fault`.
- Typed operations: a publication or worker failure that `contained_fault` accepts becomes that operation's fault page. Before, only a failure that had spent nothing was contained.
- Tool runs: a stepping run faults with reason `turnRefusedStep` (0xFF04, en/de); a finalizing run closes its publication and returns to complete.
- Shell: the four `turn.*` codes have en/de notices (`🛠️ShellHelpers/🏷️labels/🚧️turn-refusal/`), used by command fault notices and window faults.
- Surface render faults were already contained (`ui.surface-render`).

A failure stays terminal when a receipt, context or work settlement was refused, when a value refusal is `invariantViolated`, or when its primary still holds native owners.

Not done:
- Media export/import jobs have no containment of their own yet ("Try again").
- No injected-failure law drives a mounted plugin: neither "only that run/command fails and the next one works" nor the absence of leaked ownership is proven.
- Rows 2, 3, 7, 9 and 14–18 keep their old behaviour (they do not pass through these two containment points). `turn_verdict` has no production caller from a3749 yet.

## Verification

| Command | Result |
| --- | --- |
| `sh T/🐍️turn-verdict-law.sh <contain.py> semio-plugin-instance-typed-ops semio-plugin-tool-run-turns` (in `~/.rb/rm`): job law `turn_refusal`, then `cargo check` of both crates | 2 passed, 0 failed; check exit 0 |
| `bun test` turn-verdict law (ajv, sqlite oracle) and tool-run conformance | pass |
| `repo test-file` turn-refusal-notice and window-fault suites (Vitest) | 2 passed and 14 passed |

The Rust reserved-reason label law of `semio-framework-tool-run` was not run (its fixture is updated in live, not in `~/.rb/rm`).

## Second round (live only, not compiled: no cargo during the component build)

**Construction refusals by kind.** Yes, need/limit refusals can be told apart from invariant breaks. The causes keep their `ValueRefusalKind`; the generic sites discarded it and raised `InvariantViolated`. They now raise `OriginalConstructionAdmission::failure_refusal` (first cause kind, all cause messages): steps `born`, supersession, completed replay, replay initialization, Store genesis, saved window, inference source, typing edit, clipboard metadata/effect/fault scope, wire admission. A native child cause without a kind stays `InvariantViolated`. A second call after the failure was already taken still answers `InvariantViolated`.

**Containment.**
- Command, media, configuration and window-load ingress failures: `scoped_command_refusal` uses `contained_fault` instead of `plain_refusal`.
- Surface render: a contained render failure cancels that panel's grant and raises a shell fault; the turn continues.
- Row 4: the driver posts a held receipt only when it fits the open credit; otherwise its collector takes it.
- Row 7: retirement over a whole turn goes through `turn_verdict`, marks the run, keeps the owner and stops attempting; close still fails.
- Row 9: unfunded construction waits; construction over a whole turn fails through `turn_verdict`.

**Injection switch.** Page: `localStorage.SEMIO_FAULT_INJECTION="tool-run:<toolId>,command:<commandId>,surface:<surfaceKey>,media:<port>"`, then reload. `*` matches any owner. Each entry fires once. It reaches the guest like the diagnostics switch (worker URL, `wasi:cli/environment`).

**Open.** Mounted law written for tool runs only (`🔬️tool-run-part-1/💉️injected-failure`); command, surface and media mounted laws are missing. Media domain errors (`MediaArtifactError`) still end terminal. Rows 5, 6, 8, 10–13 are not on `turn_verdict`. Full cause text for terminal invariant traps other than construction is not done.

**To land.** `🐍️containment-2.py <tree>` re-applies the Rust string edits to `~/.rb/rm` (not yet the new `💉️injection` folder, which must be copied).
