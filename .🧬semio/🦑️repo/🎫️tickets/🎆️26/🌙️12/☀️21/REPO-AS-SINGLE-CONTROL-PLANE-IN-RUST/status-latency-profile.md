# Status verb latency profile (2026-12-21, host load average 9–10, `/Volumes/semio-store` is a real NFS mount)

Measured with the installed sealed binary; per-reader numbers from `repo fleet status --json --section=sources` (`milliseconds` per source).

## fleet status

| view | warm time | what it is |
| --- | --- | --- |
| `--json` summary | 0.46–0.51 s | readers run concurrently; the 11 interactive readers are cut at the 0.4 s budget |
| text summary | 3.5–5.5 s | **the same readers plus two sequential tails run after the readers**: `hosts::lines` (totals of the machines) and `running::lines` |
| `--detail` / `--section` | 5 s | no interactive budget; readers wait for the 5 s reader timeout |

Per-reader (detail view, ms): backlog 5000 (timeout), broken 5000 (timeout), workers 5000 (timeout), memory 3500–4000, health 2350–4360, fleet 2040–2350 (signed cache probe to the NFS host, 192.168.178.70:6090), sealed 250, capacity 117, storage 32, bazel 26, leases 16–20, offload 4–14, scheduler 10, generation 0, cas 1–2 (refuses: cas status policy of this checkout differs from the sealed native one), rates > budget.

Cause: every slow reader walks the NFS fleet store (`v1/origins/*`, 21–23 origins, about 27 ms per origin file over NFS, so 0.5 s sequentially for host records alone) on a CPU-saturated host. Readers themselves are already concurrent and bounded (`collection.rs`); no subprocesses are spawned. The text summary was the outlier because `hosts::lines` read every origin's `host.json` one at a time after the readers finished (about 0.5 s on a quiet NFS, up to 3 s under load), and `read_bounded` adds the store gate.

## capacity status, scheduler status, leases status

The native Rust handlers exist (`🌡️host-capacity/⌨️command`, `🗓️scheduler/⌨️command`, `🔒️leases/⌨️command`) but each starts with an authority check that the on-disk schemas and policy equal the ones compiled into the binary (`scheduler::supports`, `leases::authority`, the warden schema compare). The tree is being edited concurrently (warden schemas, `host-capacity` sources are modified), so the sealed binary refuses and the verb falls through to the bun build runtime: observed `The live build tool cannot load (Export named 'hostWardenStateFreshV1' ...); starting the stored generation`, a bun spawn plus `codesign` plus TypeScript load = 1.3–2.0 s (scheduler), 1.1–1.6 s (leases, 18 s once under load), 2.3–4.0 s (capacity, which also spawns a machine sampler child). With a binary built from the current tree the native path is taken (`scheduler status` and `leases status` read local files only).

So these three are not slow code: they are a sealed-binary/tree drift fallback. The fix is a reinstall of a generation matching the tree (explicitly out of scope here); the structural follow-up is to make read-only status verbs verify only the schemas they actually read.

## Changes

1. `fleet status` text summary: `running::lines` and `hosts::lines` now start before the readers and are collected only until the interactive budget (`Tails`), so they overlap the readers and add no time of their own; a tail that misses the budget is left out instead of delaying the output.
2. `hosts::records`: host records are read by 8 concurrent workers instead of one by one, results ordered by origin.
