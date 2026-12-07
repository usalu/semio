# 🔎️ Interpreter Fixed Budgets Audit

Read-only audit of fixed microsecond and millisecond budgets, slices, deadlines and ceilings that would starve or expire when plugin guests run on the owned interpreter (about 40 M fuel per second, about 4 s per turn).

Conversion at 40 M fuel/s: 1 ms = 40 k fuel, 2 ms = 80 k, 4 ms = 160 k, 8 ms = 320 k.

Path bases (repo root `/Users/ueli/Documents/semio`):
- `P` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/`
- `J` = `🧰️framework/🔨️modules/🧵️job/`
- `M` = `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/`

Scope: searched `P`, `J`, `A` (`🧰️framework/🔨️modules/🎭️actor/`) and `M` for `_US`, `_MS`, `micros`, `from_millis`, `from_secs`, `deadline`, `slice`, `budget`, `should_yield` and numeric literals. The `scaled_step_budget_us` helper lives in the trace crate (outside scope) and is used at `P/⚛️reactor/🔄️turn/⏱️quiet-slice-turn/🦀️.rs:16`. `archive_maintenance_slice_us` is defined at `P/⚛️reactor/🔄️turn/⏱️quiet-slice-turn/🦀️.rs:15`.

## Findings

| Risk | Location | Value | What it bounds | Scaled to turn or fuel | Reason |
|---|---|---|---|---|---|
| High | `P/⏯️tool-run/⏱️limits-and-job-slot/🦀️.rs:8` | `TOOL_RUN_TURN_WALL_US = 4_000` | Tool-run turn wall (`turn_wall_us`), `P/⏯️tool-run/📒️driver-and-ledger/🦀️.rs:33` | No | 4 ms is about 160 k fuel, far under one interpreter turn of about 4 s. |
| High | `P/⏪️time-travel/⏱️limits-and-outcomes/🦀️.rs:7` | `TIME_TRAVEL_TURN_WALL_US = 4_000` | Reprojection turn `ReplayTurnBudget::wall` (`:18`) and driver turn deadline (`:214`) | No | Replay turns expire mid-work on the interpreter. |
| High | `J/🕰️clock-identity-and-budget/🦀️.rs:189` | `INTERACTIVE_LANE_WALL_US = 1_000` | Interactive lane wall grant, paired with `INTERACTIVE_LANE_FUEL = 2_000_000` (`:191`) | No | Wall binds at 40 k fuel, so the 50 ms fuel grant is never reached. |
| High | `J/🕰️clock-identity-and-budget/🦀️.rs:193` | `USER_VISIBLE_LANE_WALL_US = 2_000` | User-visible lane wall, fuel sibling `6_000_000` (`:195`) | No | Wall binds at 80 k fuel, starving user-visible steps. Also feeds `JOB_STEP_ATTEMPT_WALL_US`. |
| High | `P/👷️job/🦀️.rs:239` | `INTERACTIVE_TURN_WORKER_WALL_US = 4_000` | Interactive worker pump stop, compared at `P/🧵️instance/🧾️typed-operations/📥️staging/♻️retirement/🦀️.rs:155` and `:199`, `…/📬️publication/🏃️mounted-run-and-pump/🦀️.rs:270`, `…/🔁️stall-witness-and-unit-advance/🦀️.rs:65`, `P/🧵️instance/👷️jobs/📥️staging/🧾️typed-operations/🦀️.rs:73` | No | Workers yield after 4 ms, so typed-operation publication never finishes on the interpreter. |
| High | `P/⚛️reactor/🏃️runtime/🧰️ops/🧾️typed-operations/🦀️.rs:220` | `TYPED_OPERATION_SLICE_MS = 8` | Silent typed-operation slice deadline, `slice_deadline_us` at `:256-257` | No | Capped by turn deadline; 8 ms is 320 k fuel. |
| High | `P/⚛️reactor/🔄️turn/🧊️cold-pair-loads-and-process-pool/🦀️.rs:162` | `PROCESS_POOL_WALL_MS = 2` | Process-pool turn deadline, `Duration::from_millis` at `:176` | No | 2 ms is 80 k fuel; cold-pair and pool work will not progress. |
| High | `P/⚛️reactor/🏃️runtime/📥️staging/♻️reactor-lifecycle/🧯️cleanup-pumps/🦀️.rs:183` | literal `2_000` (us) in `finished_us - started_us >= 2_000` | Cleanup pump completion threshold | No (literal) | Hard-coded threshold, bypasses the scaled helper. Not read in full; confirm its meaning. |
| High | `P/🧵️instance/👷️jobs/📥️staging/🧵️instance-root/🦀️.rs:189` | `PRESENCE_TTL_MS = 4_000` | Presence TTL sent at `:177` | No | Equals one interpreter turn (about 4 s), so presence expires between turns. |
| High | `P/⚛️reactor/🔄️turn/🧯️retirement-drivers-and-turn-limits/🦀️.rs:127` | `MEASURED_GUEST_TURN_COST_MS = 13` | Measured cost of one guest turn, used for admission | No | Calibrated on compiled guests; interpreter turns are about 4 s. |
| High | `P/⚛️reactor/🔄️turn/🧯️retirement-drivers-and-turn-limits/🦀️.rs:120` | `REACTOR_TURN_EXECUTOR_HOLD_MS = 8` | Executor slice in `run_until_deadline` (`:150-151`) | No | 8 ms slice; the same budget the `MEASURED_GUEST_TURN_COST_MS` relation assumes. |
| High | `P/🖥️host/🌀️shard-loop-registry-and-pump/🦀️.rs:363` | `JOB_STEP_ATTEMPT_WALL_US = INTERACTIVE_STEP_CEILING_US - 2_000` | Guest job step attempt wall | No | Derived from a fixed trace ceiling; expires on interpreter steps. |
| Medium | `P/⚛️reactor/🏃️runtime/📦️instances/🚪️opening/🦀️.rs:163` | `RUNTIME_CLOSE_INNER_GRANT_US = 2_000` | Runtime close grant, scaled at `:167` | Yes, when a clock exists | Fixed fallback only without a clock; otherwise scaled. |
| Medium | `J/🕰️clock-identity-and-budget/🦀️.rs:201` | `MAINTENANCE_LANE_WALL_US = 4_000` | Maintenance lane wall, and mounted worker slice (doc at `P/👷️job/🦀️.rs:238`) | No | Worker sessions get 4 ms; paired fuel is 80 M. |
| Medium | `J/🕰️clock-identity-and-budget/🦀️.rs:197` and `:199` | `BACKGROUND_LANE_WALL_US = 4_000`, `BACKGROUND_LANE_FUEL = 20_000_000` | Background lane wall | No | Wall binds at 160 k fuel, well under the 500 s fuel grant. |
| Medium | `J/🕰️clock-identity-and-budget/🪜️stride/🦀️.rs:21` | `TARGET_READ_INTERVAL_US = 512` | Clock read stride | No | Fine-grained; clock reads cost time on the interpreter. |
| Medium | `P/🪜️maintenance-ladder/📥️staging/🚦️archive-stall-policy/🦀️.rs:10` | `DOCUMENT_ARCHIVE_WAIT_CEILING_US = 30_000_000` | Archive wait ceiling, `archive_wait_expired` at `P/🪜️…/🦀️.rs:31` | No | 30 s stall verdict; slow turns can count as stalls. |
| Medium | `P/🗃️document/🗄️document-archive-load/🦀️.rs:290` | `STALL_WAIT_TICK_US = 1_000` | Tick added per unchanged-progress poll (`:312`) | No | Stall ticks accrue per poll, so slow polls escalate stalls faster. |
| Medium | `P/🗃️document/🧰️store-replacement-initializer-and-retirement/🦀️.rs:9` | `STORE_INITIALIZER_WORKER_IDLE_CEILING_US = 30_000_000` | Idle ceiling for initializer worker | No | Idle-dead verdict; interpreter scheduling latency may trigger it. |
| Medium | `P/🖥️host/⚡️effects/🆔️actor-registries-and-envelope-injector/🦀️.rs:134` and `P/🖥️host/📥️imports/🦀️.rs:268` | `LANE_DEADLINE_CEILING_MS = [2_000, 5_000, 30_000, 120_000]` | Per-lane deadline ceilings | No | Shorter lanes (2 s) are below one-turn-scale work on interpreter. |
| Medium | `P/👷️job/🦀️.rs:396` | `AGENT_LANE_PREVIEW_WALL_US = 2_000_000` | Agent lane preview wall (`AGENT_LANE_PREVIEW_TURNS` also bounds it) | No | 2 s preview cannot fit a 4 s interpreter turn. |
| Medium | `P/🖥️host/🧬️component-codec/🦀️.rs:15` | `GUEST_CODEC_BUDGET` (`Budget` struct with `deadline_us`) | Codec pack schema hash and print mirror | No | Deadline value not extracted; verify it against interpreter codec cost. |
| Medium | `P/🏠️workspace/📨️plugin-artifact-channel/💰️budgets-and-limits/🦀️.rs:123`, `:130`, `:137` (under `M`) | `COMMAND_RESUME_WALL_BUDGET = 60 s`, `DOCUMENT_LOAD_WALL_BUDGET = 150 s`, `INSTANCE_OPEN_WALL_BUDGET = 210 s` | Command resume, document load and instance open | No | Large documents load through the interpreter at 40 M fuel/s; 150 s may expire. |
| Medium | `M/🖥️ui/🪢️shell-command-dispatch/🦀️.rs:30` | `SHELL_COMMAND_TIMEOUT_MS = 4_000` | Shell command timeout | No | Equals one interpreter turn if awaited inside a guest turn. |
| Low | `P/🧠️interpreter/🏃️runtime/🧮️owned-constants-and-codec-origin/🦀️.rs:16` | `OWNED_SLICE_DEADLINE_MS = 8` | Owned slice deadline | No | Only defined and re-exported in this crate; no live use found. |
| Low | `P/🧠️interpreter/🏃️runtime/📣️host-replies-wasi-and-channel-faults/🦀️.rs:165` | `OWNED_CHANNEL_VERSION_DEADLINE_MS = 5_000` | Channel version operation deadline | Fuel-bound (`OWNED_CHANNEL_VERSION_FUEL = 1_000_000`, about 25 ms) | Fuel binds first. |
| Low | `P/🖨️describe/🛂️descriptor-emission/🦀️.rs:277`, `:280` | `DESCRIBE_FUEL_BUDGET = 32_000_000_000`, `DESCRIBE_DEADLINE_MS = 1_800_000` | Descriptor emission | Fuel-bound | 32 G fuel is about 800 s, under the 30 min deadline. |
| Low | `P/🖥️host/🎭️guest-runtime/🏠️wasmtime-host-state-and-wit-hosts/🦀️.rs:105` | `GUEST_JOB_WATCHDOG_MS = 30_000` | Wasmtime epoch watchdog | No | Wasmtime-only; owned interpreter path does not arm it. |
| Low | `P/🧠️interpreter/🏃️runtime/🧮️owned-constants-and-codec-origin/🦀️.rs:24` | `OWNED_CODEC_ORIGIN_WAIT_POLL = 50 ms` | Codec origin wait poll | No | Poll interval only. |
| Low | `P/⚛️reactor/🔄️turn/⏱️quiet-slice-turn/🦀️.rs:5` | `QUIET_TURN_SLICE_US = 8_000` | Quiet step slice | Yes, `scaled_step_budget_us` at `:16` and `archive_maintenance_slice_us` at `:15` | Already scaled to the turn. |
| Low | `P/⏪️time-travel/⏱️limits-and-outcomes/🦀️.rs:23` | `TIME_TRAVEL_PROGRESS_REFRESH_MS = 100` | Progress refresh | No | Coarse UI refresh. |
| Low | `M/🏠️workspace/🔗️remote/📏️binding-limits/🦀️.rs:18`, `:92`, `:102`, `:107` | `HUB_BINDING_OPERATION_TIMEOUT_MS = 10_000`, `HUB_COMPONENT_STREAM_ALLOWANCE_MS = 60_000`, `HUB_COMPONENT_STREAM_RETRY_MS = 1_000`, `HUB_COMPONENT_PROGRESS_KEEPALIVE_MS = 2_000` | Host hub binding and stream budgets | No | Host-side network I/O, not guest compute. |
| Low | `M/💡️inference/💼️jobs/📡️hub-wire/🦀️.rs:110` | `INFERENCE_JOB_MAX_LIFETIME_MS = 120_000` | Inference job lifetime | No | Host-side. |
| Low | `M/🛡️policy/🙋️approval-coordinator/🦀️.rs:15`, `:96` | `SHELL_APPROVAL_TIMEOUT_MS = 120_000`, `SHELL_ATTACH_GRACE_MS = 35_000` | Human approval wait | No | Human-paced, host-side. |
| Low | `M/🚚️transport/🙋️elicitation/🦀️.rs:126` | `ELICITATION_TIMEOUT_MS = 120_000` | Elicitation timeout | No | Human-paced, host-side. |
| Low | `M/🚚️transport/🔁️http-transport-state/🦀️.rs:47`, `:51` | `HTTP_SLOWLORIS_MS = 15_000`, `BRIDGE_OPENING_DEADLINE_MS = 10_000` | Transport timeouts | No | Host transport. |
| Low | `M/🐚️channel/🦀️.rs:233`, `:239` | `SHELL_APP_COMMAND_TIMEOUT_MS = 60_000`, `SHELL_INSTANCE_WAIT_MS = 10_000` | Shell app command and instance wait | No | Host-side, generous. |
| Low | `M/🎫️handles/🦀️.rs:249` | `IDEMPOTENCY_TTL_MS = 24 h` | Idempotency TTL | No | Long-lived, host-side. |
| Low | `M/🛰️rendezvous/🦀️.rs:128` | `SESSION_RECORD_MAX_AGE_MS = 12 h` | Session record age | No | Long-lived, host-side. |
| Low | `A/💼️job/📨️publication/🧪️tests/🦀️.rs:23`, `:319` | `BRIDGE_NOW_US = Some(10)`, `PROGRESS_NOW_US = Some(0)` | Test clocks | No | Test-only. |
| Low | `P/⚛️reactor/💼️jobs/🏛️reserved/🧪️tests/🦀️.rs:54` | `RESERVED_DEADLINE = 1_000_000` | Test deadline | No | Test-only. |

## Notes

- No fixed budget is currently scaled to fuel except the ones listed as scaled above. Every high-risk entry is wall-clock only, or wall-bound with a fuel sibling that the wall binds first.
- `archive_maintenance_slice_us` and `scaled_step_budget_us` are the only scaled helpers found in scope. The trace crate's `scaled_step_budget_us` implementation was not audited.
- Fuel conversions assume the 40 M fuel/s figure from the request. The 4 s turn figure is also from the request, not measured here.
- Items marked "not read in full" or "verify" need a follow-up read before changing code.
