# Ordered Diff Schema

The two ordered-diff test failures in run `20261220T105956171Z-13296-b3k1ux` occurred before exercising ordered behavior: Ajv rejected the neutral fixture because `diagnosticSlots` gained four explicit paid phases and 32 turns while its schema still forbade `phases` and required 24. The retained diagnostic close path records the per-target and per-binding phases. Updated the schema to require the exact phase list and 32 turns; the fixture and SQL assertion were unchanged.

`repo tools exec --light bun -- test ./🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🔺️diff/🪢️sequence/🧪️tests/🟦️.ts` passed all four cases, 85 assertions, run `20261220T110031243Z-14120-fw49ub`.
