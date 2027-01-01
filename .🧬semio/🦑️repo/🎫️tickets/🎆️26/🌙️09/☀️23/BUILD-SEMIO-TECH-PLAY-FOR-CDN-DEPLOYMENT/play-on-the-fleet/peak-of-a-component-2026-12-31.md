# ⚖️ A described component names the measured peak of its final step (31 December 2026)

Stage `~/.local/share/semio/a-described-component-names-its-peak-stage`, 6 files, all below `🧳️carried-source/🧰️artifact-tool/`; sum e518e769216d9c793fa7a779ee6342e29810762a68634ee8cc0ab29775fe62a1. Written by a Sonnet worker, read by play-on-the-fleet and by remote-exec (no objection once tests and types are green). Not landed.

- The runner reads the build broker's unit ledger on the worker, `.cache/b/r/m/build-telemetry/units-<platform>-<arch>.jsonl` below the Rust partition, through `telemetryPathV1` and `repositoryCachePartitionRootDataV1`. On the hub these give exactly the place where the file was.
- `component.link`: `{megabytes, chargedMegabytes?, pressured?, seconds, target, profile}`; only for units that started AND ended within this component build. No row (restored from the cache, no file, broken file): no field, one line in English and German, the job stays green.
- The native ledger records neither charged peak nor pressure (`🛰️broker/🦀️.rs`, `Observation`). The two TypeScript readers of the ledger therefore drop its rows as an older shape; so the runner reads them against its own closed schema.
- Two builds of the same package at the same time on one machine cannot be told apart: the rows hold no run or lane.

Checked: model and vectors agree, files parse, path and row form against the saved real ledger of the hub. Not run: TypeScript tests (queued), types, a real job.
**Unit:** megabytes of 1,048,576 bytes, as bookings and predictions count (changed on remote-exec's advice; the first text had 1,000,000).

**What the peak is (remote-exec):** the unit's runner reaps the compiler with `wait4` and takes `ru_maxrss` (`native-build/admission/🦀️.rs`, `reap`; read). As known of macOS that is the largest single process among compiler and linker, not their sum (not tried). So the true need can be higher; keep the broker's margin of 1.15 for bookings. Better number, a second step: the broker samples the whole process tree into `units-….tree-<slot>.json` (`broker/🌲️tree-observation/🦀️.rs`); the slots are few and get overwritten.
Roll back: restore the bases; nothing on disk changes form.

## Real peaks of the release, 1 January 2027 (profile lean: opt-level s, 16 units, no LTO; wasm32-wasip2)

| Last step of | MB | Mac | How known |
|---|---|---|---|
| mathematical | 4,676 | g1-m10 | remote-exec, from the job |
| stdio-binary | 4,187 | | remote-exec, from the job |
| library `semio_hub_stdio_media` | about 3,330 | g1-m22 | computed from the 3,834 it is booked with, margin 1.15 |

So the 1,590 MB of 26 December hold only for small flow extensions. A Mac that has measured three libraries of this profile books an unknown one with 1.15 times their median: 3,996 MB on g1-m10 at 02:17.
