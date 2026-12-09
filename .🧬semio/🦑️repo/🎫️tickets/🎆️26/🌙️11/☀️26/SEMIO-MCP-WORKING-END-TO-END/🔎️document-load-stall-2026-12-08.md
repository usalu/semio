# 🔎️ Document Load Stall (2026-12-08): `artifact_export` of a fresh note

## Symptom

`artifact_export` (and `action_prepare` after validate/snapshot) of a fresh `s.note.note` answers `BUDGET_EXCEEDED ... (N polls in ~215 s, last status ...)`. Two different last statuses were seen:

| Flow | Last status | Meaning |
| --- | --- | --- |
| `artifact_create`, `artifact_export` (fresh guest, my probe `stall-1`) | `Pending 0/1` after 18 polls (222 s) | the archive unit never ran its first step (`Pending -> Running` happens in the first line of `advance_document_archive_load`) |
| e2e flow, `action_prepare` after validate/snapshot | `Running 117/119`, guest fault after 33.6 s: "archive unit stayed starved on items", `phase=DecodeParent`, history owner `phase4/kind0/frames=true` (still decoding), trail `24p` x about 48, then `24S` | the decoder is NOT finished: it is mid-decode and progressing |

## Findings (evidence)

1. The Dec 6 diagnosis "decoder finished (owner taken) but never closes" is not what today's fault shows: owner is `phase4` with `frames=true` (reading the next frame), `ready=false`. `RetainedHistoryDecode::step_traced` already ends in `closed = true` / `Ready` whenever the owner is taken and the recipient is empty, and the ladder tests `a_decoder_with_its_owner_taken_and_its_recipient_empty_answers_ready_on_its_next_step` and `a_recipient_close_the_pass_cannot_fund_ends_blocked_and_settles_on_a_later_pass` cover it. So the missing close transition is not the live blocker.
2. `S` in the trail is the archive gate (`archive_gate`): the archive unit is `Starved` once the pass loan has fewer than `DOCUMENT_ARCHIVE_STEP_MINIMUM_ITEMS` (16) items left. A pass starts with 64 items, runs about 48 one-item decoder steps (`24p`), and ends starved by design; the next pass starts fresh. It is the normal end of a productive pass, but the ladder then sets `archive_waited = true` and the pass-end observation counts it as a wait.
3. Real cadence: the load advances in bursts (48/49 at poll 5, 97/98 at poll 10, 117 at poll 15 on Dec 6), i.e. one ladder pass per about 5 host polls, and one poll costs 6 to 10 s and about 300 to 400 M interpreter fuel (probe `stall-1`: 306 M per poll, only about 55 k of the guest's cooperative fuel inside the ladder). The guest's no-progress ceiling is wall time on the load's `completed` count (`ArchiveStallTracker::observe_poll`, 30 s). Five polls between two bursts exceed 30 s, so the ceiling fires on a load that does progress.
4. Host walls: `DOCUMENT_LOAD_WALL_BUDGET` 150 s plus `COMMAND_RESUME_WALL_BUDGET` 60 s fit only about 20 to 26 interpreted polls, so even without the stall fault the load needs roughly 3 passes x 5 polls x 7 s = 100 s for the parent decode alone, before hydration.

(more below as the profile and fixes land)

## Instrument added (host-side, no guest rebuild)

`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧠️interpreter/🏗️instance/▶️invocation/🦀️.rs`: opt-in `SEMIO_GUEST_PROFILE=1` sampler (`mod profile`). It attributes the instructions admitted between two interpreter loop turns to the function on top of the frame stack and prints `[guest-profile] <n> instructions: f<index>=<count> ...` to stderr every 200 M instructions. Resolve indices with the wasm name section (`🐍️wasm-find.py` style). Purpose: find what burns about 300 M interpreter instructions per poll turn while the ladder uses about 55 k cooperative fuel (the ladder trail shows `f=99.9 M` of 100 M left).

## State when this note was written

- Probes `stall-1` and `stall-2` (fresh `artifact_create`, `artifact_export`) both ended `BUDGET_EXCEEDED` with `Pending 0/1`; traces in `🗑️generated/stall-err-1.txt`, `stall-err-2.txt` (`SEMIO_LOAD_TRACE=1`). `stall-2` did not print profile lines because the launcher reused the previously built native server: the host binary has to be rebuilt first.
- `repo run @semio-tech/framework-os-mcp-rs:build` (log `🗑️generated/mcp-build-prof.txt`) was queued behind the shared graph-slice worker pool (1 slot) for over an hour.
- Next steps once the binary exists: `NATIVE_BINARY=<built semio-os-mcp> NATIVE_ENV=<env json> SEMIO_GUEST_PROFILE=1 SEMIO_LOAD_TRACE=1 PROBE_STDERR=... python3 🐍️probe-flow.py 🧪️flow-note-export-stall.jsonl 3000`, map the hottest `f<index>`, then fix: (a) the hot per-turn cost; (b) make the 30 s no-progress ceiling count polls as well as wall time (it keys on the load's completed count, which moves once per ladder pass, i.e. once per about 5 interpreted polls); (c) repeat the cleanup pump within a turn until the turn deadline instead of the scaled 1/16 slice.

## Generic, not note-specific (coordinator, 13:20)

`artifact_create s.stdio.txt` ok (40 s), then `artifact_export` answers `BUDGET_EXCEEDED` after 225 s, 27 polls, last status `Pending 0/1`. Same signature as the note, so the cause is in the shared guest archive-load path or in the interpreter cost per poll (about 300 M fuel and 6 to 10 s per poll with the ladder using about 55 k cooperative fuel), not in a component. The profiler above targets exactly that cost; it needs the host build (`🗑️generated/mcp-build-prof.txt`, still queued on the graph-slice pool at 13:22). Open question the profile must answer: why a fresh guest stays `Pending` for 18 to 27 polls when on Dec 6 it left `Pending` after 4.

## Hypothesis: memory work proportional to the grant (checked statically, 13:30)

- The interpreter does NOT run `memory.fill`/`memory.copy` as byte loops: `burst/🦀️.rs` (opcode `0xfc` 10/11) calls the host `copy_within` / `fill` in one go (chunks up to `WORK_CHUNK_BYTES`), and the non-burst path (`💾️memory/🦀️.rs`, `OriginalMemoryWork::Copy/Fill`) does the same per chunk. Their fuel is `2 + ceil(bytes / 64)` (`WORK_BYTES_PER_UNIT = 64`), so one 128 MiB fill is about 2 M fuel, not 300 M. 300 M fuel per poll would need about 19 GB of bulk memory work per turn, so bulk memory is not the hot cost.
- A guest-side byte loop (hand-written zeroing or scanning in guest code, 1 to 3 instructions per byte) could still produce 300 M, but a grep of `plugin` and the framework modules for `vec![0; <grant/capacity/loan>]`, `resize(<grant..>)` and `with_capacity(<maximum_capacity/copy/release>)` finds nothing on the turn path (only unrelated filesystem and UI code). So the grant-sized-scratch hypothesis has no static support; the `SEMIO_GUEST_PROFILE` run is still the decisive check.

## Hypothesis: spin-wait until the per-turn fuel or deadline is exhausted (checked on the probe trace, 13:38)

Refuted by the data in `🗑️generated/stall-err-1.txt`. The execution fuel of consecutive poll turns is:

`305.97 M, 305.99 M, 305.94 M, 305.97 M` (polls 1 to 5), then from poll 6 on `397.63 M, 397.15 M, 397.42 M, 397.52 M, 397.75 M, 397.36 M, 397.86 M, 397.19 M, 397.46 M, (703.6 M: two turns), 397.52 M, 397.90 M, 397.60 M`.

- It is constant to 0.01 % while the wall time of the same polls varies from 5 s to 15 s. A spin that runs until a fuel or deadline budget is exhausted would be capped at the budget (the host policy has `turnExecutionFuel` 1 M and `maximumTurnMicroseconds` 2 s per step) or would vary with the wall clock; this does neither. The guest settles every turn (`settled`, not `more-work`), so it does return control when it has nothing to do.
- So each poll runs a fixed, deterministic amount of interpreted work: about 306 M instructions, rising by a fixed +91.5 M from poll 6 on (a one-time change of what a turn does, e.g. a state the load enters after about 5 turns). That points at work proportional to a fixed size (a table, buffer or ledger of fixed extent walked once per turn, about 2.3 instructions per byte of 134 MB, or a fixed iteration count), not at wait-polling.
- The wall time per poll (5 to 15 s) is the interpreter time of those 306 to 397 M instructions (about 40 to 60 M/s) plus the host post-turn capture; the deterministic count is the lever.
- `SEMIO_GUEST_PROFILE` will name the function; the +91.5 M step at poll 6 helps: diff the profile of polls 1 to 5 against polls 6 on.

## Static candidates for the fixed per-turn cost

See [🔎️per-turn-fixed-cost-candidates.md](🔎️per-turn-fixed-cost-candidates.md): idle retirement loops in `drive_turn_retirement` and the cleanup pumps, the 42-position quote scans of `maintenance_ladder_unit_step`, and the unconditional `trail(format!)` ring. The probe trace constrains them: the cost is constant to 0.01 % per turn (so a fixed iteration count or fixed-extent scan, as in the retirement loops' 256/4096 limits, fits; a data-dependent cost does not) and steps by +91.5 M at poll 6 (the trail ring fills at 64 entries, but the ladder trail was empty while the load was `Pending`, so it fits only if the pass already runs; check against the profile). The decisive measurement is the per-function profile (`SEMIO_GUEST_PROFILE=1`) of polls 1 to 5 against poll 6 on.

## Profile result (probe `stall-3`, published server with the sampler, 14:40)

Files: `🗑️generated/stall-err-3.txt` (61 `[guest-profile]` lines, about 12 G instructions), tools `🐍️profile-names.py`, `🐍️function-strings.py`, `🐍️callers.py` (the guest is the 125 MB core module of `component-models/6d8a.../88a4.../📦️component.wasm`, extracted at offset 11935; 285 259 defined functions, no name section, 5-byte padded call operands).

- The profile is flat and the same during `artifact_create` (before polling) and during the `Pending 0/1` polls: top self cost 13 to 15 % in one 489-byte function, then 5 to 10 % each in about 12 small functions (60 to 520 bytes), a long tail beyond.
- Their panic and diagnostic strings name the code: `original native decoder ... source/parent/caller`, `owned original reply ... source receiver`, `native receiving original type, field or phase`, `Source JSON lost its original frontier` / `Source JSON work reached its effect ceiling`, `native JSON projection field, mode or backing is absent`, `original effect/work ... grant`, `native template ... Work`, `JobPollCodec`. That is the generic paid original-ownership decode/receiving machinery of the framework (JSON receiver + effect/work ledgers), not the note plugin's History decoder, the maintenance ladder, UI retirement or memory zeroing.
- So the fixed 306 M per turn is a JSON/value receive-and-project path run on every turn (likely the host's per-poll input JSON, `GuestPollSessionInput`, and the guest's output JSON), with per-byte or per-node metered cost. The stack-depth sampler (now compiled into the next host build) attributes the same instructions to the 8 outermost callers to name the entry point.
