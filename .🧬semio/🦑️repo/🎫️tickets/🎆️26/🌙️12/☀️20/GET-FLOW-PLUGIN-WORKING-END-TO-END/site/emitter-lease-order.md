# Descriptor emitter lease ordering

The real descriptor run waited for the emitter singleton while the captured native Cargo recipe lease was still held, and the hold-and-wait policy refused the wait (`20261227T095000070Z-48165-9uillp`). The publisher callback is inside the native artifact capture scope, so releasing the registry fetch before publication was insufficient to release the recipe.

Publication now tries the singleton with the established nonblocking lease option under the capture. If busy, it completes capture without publishing, exits the recipe scope, waits for the singleton and rechecks the publication outside that scope; it rebuilds only if the peer left the requested emitter stale. The normal publication still runs under singleton custody and rechecks original compiler evidence. The singleton is not held over registry fetch or compilation, and lock ordering policy is unchanged.

A neutral contention fixture covers a peer publishing and a peer leaving the emitter stale. The old implementation failed by waiting inside the recipe (`20261227T095303855Z-63987-wegh13`); the focused suite passes 22 tests and 144 assertions with an independent SQLite fixture oracle (`20261227T095433357Z-67746-2gyq5c`). The contention test uses controlled ports rather than two real processes; the already-running descriptor cut predates the fix and remains its own integration proof. No duplicate build was launched.

## Corrected-cut retry (13:03 UTC)

In `browser-descriptors-corrected-store-retry.log`, the first `semio-plugin-describe` Cargo pass reports provenance seal, source digest consumption and capture stage, then waits for `tools:descriptor-emitter:release:darwin`, reads the shared emitter artifact, and starts another Cargo invocation in the same q0cdca3 lane. This ordering matches the implemented deferred publication branch in `🖨️describe/🛠️emitter/🥾️prerequisite/🟦️.ts`: a busy nonblocking singleton attempt ends the capture, waits outside the recipe, inspects the peer publication, and repeats if it is not fresh. The inspection result itself is not printed; the exact peer and whether its tool was stale or unreadable are not established. The prior capture staging line is not evidence of a published durable emitter or authority to recover its temporary bytes.

At `20261227T130344004Z-96911-vmr3wu` the shared emitter artifact receipt still had mtime 12:10:34 UTC. No matching current-cut published artifact was established. The active owner retains custody; no build, extraction or process mutation was performed.
