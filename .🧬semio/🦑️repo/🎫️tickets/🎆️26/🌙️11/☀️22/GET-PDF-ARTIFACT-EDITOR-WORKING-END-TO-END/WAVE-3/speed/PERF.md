# Where the time goes on the static site (old PDF modules)

**State: the CPU profile was not taken.** Another lane's sweep queue (`queue-old-modules.sh`) held the one browser from about 20:15 to after 23:00. No save, page turn or boot has been profiled, no cause of the 38.8 s save is established, and nothing was changed.

## Measured

| What | Value | How |
|---|---|---|
| Save, 3 pages 20 KB / 120 pages | 38.8 s / 40.8 s | existing `sweep-timings` run (`t-small.log`, `t-large.log`), not repeated |
| Open, first page, page turn, zoom, edit (small) | 5.7 s, 6.5 s, 1.18 s, 0.52 s, 0.55 s | same run |
| Renderer resident memory after boot, before a file | 1445 MB | same run |
| `stdio-pdf` core | 42 MB gzip, 297 MB wasm; inflate 653 ms, compile 335 ms | `perf-core-compile.mjs`, Node 24 (not Chromium) |
| `stdio` core | 45 MB gzip, 237 MB wasm; inflate 506 ms, compile 213 ms | same |
| Staged module profile | `prototype`, Cargo dev profile (`opt-level = 0`), no name section | `🧾️receipt.json`, wasm section table |

## What follows, and what does not

- **Boot:** the two cores are 534 MB of unoptimised wasm, inflated and compiled from gzip on every load, about 1.7 s of work in Node before any instance exists. A release-profile module is the obvious lever; its size and speed here were not measured.
- **Guest compute** runs unoptimised. How much of the 38.8 s it is, is unknown.
- **Save is nearly independent of document size**, which points at a fixed wait. Candidates from reading only, none confirmed:
  - `OPERATION_SETTLE_WATCHDOG_MS = 30_000` (`ShellHost/🏁️operation-settle/🟦️.ts:22`), waited out when a completion frame never arrives (`🚀️program-dispatch/🟦️.ts:110`, `createOperationSettleV1().wait`). 30 s plus about 9 s of work would fit.
  - The command continuation back-off in `PluginRuntime/🚚️handle-turn-drive/🟦️.ts` (25 to 250 ms per turn once the guest is not `more-work`, or after 15 s of quiet).
- The earlier 54.6 s on the dev server predates persistence, so persistence alone is unlikely.

## To finish (about 3 minutes of one idle browser)

```sh
sh "$T/perf-wait-run.sh" perf-first                      # waits for 15 s without a sweep, then records
python3 "$T/perf-read.py" "$T/🗑️generated/perf-first" save pageTurn boot
```

`perf-profile.ts` traces every renderer thread over boot, open, two page turns, zoom, edit and save; counts the window's message traffic; records the save's download-event time beside the file-written time (the harness check) and the `semio.media.export.actor` measures. `perf-read.py` prints CPU by owner and function per phase and thread, installed timers, and the longest gaps with no renderer task together with what ended them; a fixed wait shows there. Both are unrun. Neither records the store worker's storage calls separately.

For function names inside wasm, the staged cores carry none; the report will attribute by module only unless a core is rebuilt with names.

## Update 23:40: the export poll

Supersedes "the CPU profile was not taken" for the save: the coordinator ran `perf-profile.ts`. Save 33.8 s, fixed in the live tree (fixed 10 ms pause per poll) to 4.6 s, download event at 4.5 s.

**What remains (measured, `perf-fast/perf.json`):** 2856 polls, 4059 ms awaiting them (1.42 ms each), 5753 guest turns (two per poll), 7 pages of delivery in 21 ms.

**Why a poll does so little (read, not profiled):** one `PollMediaExport` advances the export job by exactly one step (`drive_owned_media_export`, one `pump_one_for_interactive_turn`, `🔌️plugin/🧵️instance/📄️docs/📥️staging/🖼️render/🦀️.rs:235`), and one step of the PDF save job emits one small unit (`PdfGraphSaveJob::step_turn`, `PdfSaveProducer::advance`). Every other step only retires the previous outcome. The TypeScript worker forwards turns and knows nothing of commands, so it cannot batch polls.

**`4-media-export-turn-budget.patch`** (framework `semio-plugin`, the file above): a poll repeats the step while the last one spent grant and the caller's turn neither should yield nor is cancelled. The bound is the turn's own fuel and deadline, not a new 8 ms clock. **Not compiled, not run, not measured**; whether one turn admits more than one step is the open question. Dry-run applies to the live file; no other wave-3 patch touches it.

**Also changed, live:** `ShellHost/🌉️agent-artifact-route/🟦️.ts` had the same fixed pause. It now continues at the next macrotask and spaces polls only after 250 ms without progress; `bun test` of its suite 38 pass, `checked-media-export` 30 pass under vitest.

**Not changed, cost not measured:** the worker installs a 1 s heartbeat interval per request (`shard-worker-source/🎬️actor-state-and-lanes/🟦️.ts`, `beginRequest`); `media/🚚️lifecycle/🟦️.ts` calls `performance.measure` on every progress change, a candidate for the 709 ms in `measure`.
