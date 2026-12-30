# Original image decode pixel credits

Two concurrent 8,000 × 5,000 original decodes each passed the 67,108,864-pixel check because only already-decoded cached originals were counted. The mounted regression reproduced two decode starts where only one should have been admitted (red run `20261230T054754389Z-89543-ak0ivv`).

The session now reserves pixel credits before starting an original decode and counts those reservations alongside retained originals. An image that exceeds the whole budget is treated as an invalid original. An image that fits the whole budget but not the currently available credits is deferred, not marked failed; it is reconsidered when cached originals are released or a pending reservation is released without admission. A successfully decoded original transfers the reservation to the cache without retrying deferred work because no credits became free. The policy does not evict other visible originals: a deferred image can remain deferred while those originals occupy its needed credits.

Cancellation requests removal of the pending image source, but retains credits until its decode promise actually settles. This prevents a cancelled but still-live browser decode from overlapping new work beyond the budget. A decoder which never settles after source removal retains its reservation until it does; no artificial early release is claimed. Stale and detached completions cannot install the original. Existing image paint revision and retained bounds remain in place.

Focused mounted session tests passed 8/8 (run `20261230T055028797Z-39881-14zavd`), covering overlapping decode admission, delayed cancellation settlement and retry, retained-full no-retry behavior, detach/stale settlement, decode failure and existing original custody cases. Tests use controlled mock image decodes and a neutral numeric fixture, not real browser memory measurements.

Command: `repo tools exec --light vitest -- run --maxWorkers 1 --config .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/draw-original-cap-vitest-dec29.mjs --configLoader native`.
