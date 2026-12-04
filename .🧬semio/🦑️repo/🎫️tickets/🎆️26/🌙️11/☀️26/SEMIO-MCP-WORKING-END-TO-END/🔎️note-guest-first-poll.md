# 🔎️ Note guest: why `action_prepare` spins ~8.4e9 fuel without settling

## Result of the probe (this session, `e2e-note-41`, flow `scratchpad/flow-short-41.jsonl`, stdout `note41-probe.jsonl`)

The currently published server (21:54 binary, with the canonical fault decoder) no longer reports the opaque `BUDGET_EXCEEDED ... poll stage=0`. After 171 s `action_prepare framework.createAlternative` answers the guest's own typed stall fault:

`document archive load made no progress for 30634871us (ceiling 30000000us): its history decoder owner never answered (owner: decoder) [grant=... items 1045390, copy 266038832 ... archive_target=Some((1,1)) waits_for_host=false [archive op=1 state=Pending phase=DecodeParent ... demand=Ok(RetirementDemand{0,0,0,depth 1}) funded=Some(true)]]; phase=DecodeParent stage=0 members_done=0 state=Pending`

## Findings (certain)

- Host/guest ABI is not the problem: create, open, instance open, command admission and status polls all work with note build 37; the guest answers its own typed faults.
- It is not a decoder or a starved axis: the quote is funded on every axis (axis is absent from the fault, the generic "owner never answered" cause was chosen) and the grant is ample.
- The load never started: `state=Pending`. The only place that moves `Pending -> Running` is the first line of `advance_document_archive_load` (`🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs`), reached only through the maintenance ladder (`drive_document_archive_original`). In more than 30 s of guest time that unit step never executed once.
- The fault was raised by the host-status backstop (`poll_document_archive_load` -> `observe_poll`, `🧵️instance/🔌️plugin-app-impl/🦀️.rs`), i.e. the status polls themselves arrive, but the ladder does not hand the archive unit a step.
- The execution fuel (36 M/s, 8.36 G in 234 s) is the interpreter running whole guest turns, not an infinite loop in one poll.

## Structural facts that bound progress (static)

- Each host status poll is a command turn (`idle_ingress == false`); `drive_turn_retirement` then runs exactly ONE live-cleanup ladder pass per turn (extra pumps need `idle_ingress` and the 8 ms `QUIET_TURN_SLICE_US`, `⚛️reactor/🔄️turn/⏱️quiet-slice-turn`), and `plugin_step_live_cleanup` rotates over instances. One pass returns at its first unit with non-empty progress.
- So a load needs (unit steps x instances) host round trips; on the interpreter a turn costs seconds (about 70 M to 400 M fuel), while the 30 s `DOCUMENT_ARCHIVE_WAIT_CEILING_US` and the host walls were sized for compiled guests. Which unit starves the archive step (an earlier unit that always reports progress, instance rotation, or pure turn cost) is NOT yet determined; the next probes decide it.

## Instrumentation added (not yet measured)

1. Host (`🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/📨️plugin-artifact-channel`): with env `SEMIO_LOAD_TRACE=1` the host prints `[load-trace]` per guest turn (`🔁️exchange-turns`: wall ms, settled/more-work, poll stage, execution fuel) and per status poll (`📂️documents-and-backbone`: elapsed, state, completed/total, fuel). Gives turns per second and fuel per turn.
2. Guest (`🧵️instance/📥️staging/🪜️maintenance-ladder/🦀️.rs`): a bounded ring of the last 64 ladder decisions (`L f=<fuel> y=<yield> i=<items>`, then `<unit>S|D|U<axis>|e|p|w|b|c` per visited unit: starved, deferred, unfunded, empty, progress, awaiting, blocked, complete), appended with the first silent gate (`gate=... fuel= now_us= deadline_us=`), `fuel` and `deadline_exceeded` to the stall fault's diagnostic. Requires a note component rebuild.

## Runs in flight (scratchpad `/private/tmp/claude-501/-Users-ueli-Documents-semio/4d57f306-97c4-4893-9e53-966f952c2c99/scratchpad`)

- `mcp-rebuild2.N.txt`: `repo run @semio-tech/framework-os-mcp-rs:build` (host trace). First attempt died on a peer's `taskArgumentSchema.definitions.GitObservation.const` tool error; restarted.
- `note-rebuild.N.txt`: `repo run semio-hub-note-component:component:prototype` via `🐚️run-until-settled.sh` (guest trail). Both were queued behind a foreign graph-slice read (pid 84599) at the time of writing.

## Next steps once both finish

1. `SEMIO_LOAD_TRACE=1 PROBE_STDERR=$S/note42-err.txt python3 🐍️probe-flow.py $S/flow-short-42.jsonl 3000` (new artifactId): read turn timing and the ladder trail in the fault.
2. Fix on the side the trail names. Likely options: (a) pump the funded archive unit repeatedly inside one turn bounded by the turn deadline instead of the 8 ms quiet slice and instead of requiring `idle_ingress`; (b) scale `DOCUMENT_ARCHIVE_WAIT_CEILING_US` / host walls to turn cost; (c) fix an early unit that never yields its pass. Then rerun prepare, invoke, undo/redo and the full `flow-note-40.jsonl` with a new artifactId.
