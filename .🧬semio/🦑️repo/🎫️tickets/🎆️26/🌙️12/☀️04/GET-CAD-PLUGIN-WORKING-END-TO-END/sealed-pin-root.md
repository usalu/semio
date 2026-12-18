# Sealed inherited pin root

In the failed CAD launch the captured front door could not adopt its original partition reader. The trampoline selects and adopts an inherited pin in `pinRoot`, but its `runSealedDoorV1` call did not pass that root. The launcher consequently substituted the source snapshot root in `SEMIO_SEALED_PARTITION_ROOT`, so the child looked for the token in a different partition database. The launch now carries the actual `pinRoot` with the token and digest.

The existing custody-order test also exposed that prior early inherited validation and drift bypass had been overwritten. Strict inherited group validation again occurs before promotion or drift, and valid inherited groups bypass the mutable drift verdict.

For source cut `f29f445adcd4`, `snapshot/🟦️.ts:744–765` maps and authenticates the snapshot's own door script, then `:811–813` launches it under Bun with the inherited environment. The frozen trampoline therefore remains the cut's version, even if a newer sealed door is promoted. That cut omits `pinRoot`; if its child interprets the snapshot root as a different store from the parent pin, adoption fails again. A new cut containing the correction is the safe route.

`repo .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/check-pin-root.ts` passed 3 tests and 19 assertions, including a real Bun child with distinct source and pin-store roots and a SQLite oracle. The previous separate source-namespace/header validation is also absent from current shared files; this patch does not claim to restore it.
