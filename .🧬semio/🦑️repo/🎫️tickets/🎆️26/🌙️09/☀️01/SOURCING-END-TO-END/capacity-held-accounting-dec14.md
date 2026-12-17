# Held-by-other-applications accounting, 2026-12-14

## Where the message comes from
- `errors.memoryUnreachable` in `host-capacity/🧬️schema/🔣️.json` (`{foreign} MB of it held by other applications`).
- TS: `hostPossibleMegabytesV1` (`⛓️hold-and-wait`), called by the gate (`🎫️gate/🟦️.ts`). Rust twin: `notice::unreachable` called by `policy::pick` (`🎫️gate/🚪️selection`).
- `foreign = total - min(available + ours, total)`, `possible = drained - floor` within the budget share. `available` is the sample (`📡️sampling`, TS `parseDarwinCountersV1` and Rust `🍎️darwin/🦀️.rs`, then `reduceHostSampleV1` / `reduce`).

## Is reclaimable memory misclassified as held?
No. Both probes already count `free + max(inactive + speculative, file-backed + purgeable)`; the Rust indices were checked against `vm_statistics64` (free minus speculative, inactive, speculative, purgeable, external page count). The compressor is not added to available (its physical pages are already out of free), and swap is never added, so nothing is double counted. Live check on this machine: `vm_stat` gives 2.8 GB of free+inactive+speculative, `repo capacity status` says 3008 MB: consistent.

## What was wrong
1. The sample withholds the compressor reclaim share (`memory.compressedReclaimBasisPoints`, 50 percent) whenever the pressure is not normal. That is right for admitting work now. The permanent refusal `memoryUnreachable` ("even if every run of ours ended") judged on that withheld reading, so a transient warn/critical pressure (kernel level, swap, backing share) counted a few GB of compressed memory as held forever, although the kernel itself reported 62 percent free. Fix: the settled reach adds the withheld share back (also capped by the budget share), TS and Rust.
2. `kern.memorystatus_level` (what `memory_pressure` prints) stays a possible oracle for a later, larger change; not used, to keep the 2026-12-06 panic guard intact (admission still sees the conservative sample).

## `--light`
Not a bypass by design: it only exempts identity queries (`lightExempt`: `cargo --version`, `rustc -vV`), frozen-lock queries (`tool-query`) and tools of mode none/inherit, and bounds the wait for `tool-query`/`tool-format`. `--light cargo -- check` is a real build and is still metered under operation `cargo`; verified `--light cargo -- --version` runs. The help text "for short queries" is accurate for the exempt set only; not changed.

## Tests
- New shared vectors: `🧪️tests/🫧️withheld-reclaim/` (`🧫️fixtures/🔣️.json`, Python oracle `🐍️.py`, TS `🟦️.ts`, Rust test in `notice.rs`).

## Incident note
While editing `notice.rs` a slicing script of mine cut the middle of the file; it was rebuilt from git HEAD plus the live-only parts (lane/charge, minimum-wait need) and the minimum-wait test; review `git diff` of that file.
