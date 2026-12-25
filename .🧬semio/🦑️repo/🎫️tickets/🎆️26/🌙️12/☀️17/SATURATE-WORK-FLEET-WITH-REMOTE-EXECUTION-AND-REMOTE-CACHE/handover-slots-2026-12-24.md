# Handover: filling the slots, 2026-12-24 (halted on the user's word)

## Stages (`~/.local/share/semio/<name>-stage`)

State at the halt: none has landed, all bases match live except where said. "Queued" = the landing session (`local_72918970…`) was told; queued messages are not confirmed read.

| stage | files | what | check state |
|---|---|---|---|
| `narrow-recheck` | 16 | a later landing round repeats only the gates and tests whose inputs changed; shadow run for 10 landings | type check 0 errors, 89 land tests pass. Ready, queued |
| `named-queue-wait` | 4 | a named remote operation waits in its worker's queue; a missing replica cut is waited for | type check 0 new errors; folder 70 pass, 7 fail (same 7 on live). Ready, queued |
| `suite-law-deadline` | 14 | test runs no longer capture each other's output; receiver deadlines scale with load; suite-law may overlap again | type check: 10 errors, the same 10 without the stage. Large land test file and Rust gate not run. Queued; may need a rebase after `narrow-recheck` |
| `fleet-status-reds` | 3 | stale tests | fleet-status 53/0, target-platform 8/0 on copies; not type checked. Queued |
| `repo-tooling-reds` | 9 | stale tooling tests | green on copies; not type checked. Queued |
| `fleet-status-promotion-row` | 8 | promotion cause on the worker row | TypeScript test 2/0, **Rust never compiled: not green**, not handed over. Type check: 2 errors in an untouched file, not compared with live. Shares files with `guard-status` and `health-refused` |
| `land-status` | 6 | running landing in `land status` | not compiled, 2 bases stale |

`cargo-check-floor`: not built.

## Refusals

[offload-saturation-refusals-2026-12-24.md](offload-saturation-refusals-2026-12-24.md). These are named asks of one probe on the hub, not all fleet traffic.

| reason | 23rd ~21:40 (140) | 24th ~06:50-07:45 (120) |
|---|---|---|
| memory (headroom, memory, physical) | 84 | 33 |
| scheduler status withheld (credential hold) | 0 | 40 |
| no registration | 4 | 15 |
| replica cut missing | 5 | 10 |
| queue timeout | 6 | 10 |
| not serving | 23 | 1 |

Paired probes (live client beside the staged one): 06:55-07:45, `queue` 10 of 80 live, 0 of 61 staged. 07:46-08:16, mostly inside the hold (64 asks each side); outside it `queue` 9 of 20 live, 0 of 4 staged. The second pair was stopped with little usable data. **The replica cut wait has no measured effect yet.** The credential hold (blocker `g1-server-1373`) is open: holds are keyed by request kind, not by server.

## Memory floors

- `cargo check` asks 6144 MB, remote `cargo build` 2048 MB (wasm only), a worker keeps 3276 MB free. No worker has had 9.4 GB available, so no check is ever admitted.
- Measured peaks on the hub (cold/warm): part21 232/185 MB, pptx 466/306 MB (that workspace fails with E0716). Only small workspaces, so **no new value is justified**. Still to measure: `wav`, `en1993` and a large workspace ([offload-saturation-cargo-peaks-2026-12-24.md](offload-saturation-cargo-peaks-2026-12-24.md)).
- The grant supervisor does not end a run that exceeds its grant (256 MB grant, 1500 MB held, survived). The warden cancels only under critical pressure. Lowering the floor therefore has no clean stop.

## Rust checks on workers

No verdict yet. Call, from the repository root:

```bash
STAGE_CARGO_MEGABYTES=3584 bun ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/offload-saturation-stage-cargo-remote.ts" <stage> <crate-folder>
```

It calls `cargo build`, which the workers reject for a native crate ("Unknown or repeated repository Cargo launch option: build"). It becomes useful only when switched to `cargo check` with a floor that workers can admit. It has no `cargo test`.

## Demand

[offload-saturation-demand-2026-12-24.md](offload-saturation-demand-2026-12-24.md): slots are not the limit; queued work does not fit the free workers (memory admission, readiness), and demand alone would not fill about 80 idle cores. Reds: [offload-saturation-reds-2026-12-24.md](offload-saturation-reds-2026-12-24.md).

## Next step

1. Land the two ready stages (`narrow-recheck`, `named-queue-wait`), then the tests-only ones.
2. Measure `cargo check` peaks of large workspaces, decide what stops a run above its grant, then set the floor and switch the script.
3. Repeat the paired probe for the replica cut.
