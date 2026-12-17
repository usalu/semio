# Retained guest capacity and deadline

The direct retained guest script issues a 240-second resource control before its input and provenance checks. `runRetainedBimGuestV1` then opens the retained checkout and holds both product readers before invoking `repo capacity run --memory=2048 --cpu=1 --jobs=1` for Node. Admission wait therefore consumes that deadline while the readers are held. No result or timeout is inferred from this inspection.

A supported operational retry can queue before starting that timed scope, preserving the same input environment:

```sh
repo capacity run --memory=2048 --cpu=1 --jobs=1 -- repo ./🌎️hub/🧩️compositions/🏙️bim/📦️packages/🦀️rust/📜️script.ts guest-retained-check
```

The capacity command merges the admitted handle environment into the spawned child. `withHostCapacityV1` reuses a current inherited nonexclusive grant, and the nested exact-memory command checks that the live retained reservation supplies at least 2048 MB and one CPU. Consequently the inner call should use the existing grant instead of independently queueing; this is source inspection, not an executed verification. Normal capacity admission and wardening remain in force. Admission and cancellation occur before artifact custody and before the 240-second script control begins. The script still has a finite execution deadline after admission.

Evidence: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⌨️command/🟦️.ts` lines 137–150; `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts` lines 451–475. No production code was changed or workload started for this investigation.
