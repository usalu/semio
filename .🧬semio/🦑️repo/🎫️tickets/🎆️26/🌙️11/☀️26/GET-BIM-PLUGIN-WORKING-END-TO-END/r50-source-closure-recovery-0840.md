# Release source-closure recovery

R50 cleared its first graph grant, then received a 5,397 MB slice grant. It completed 25 owner checks and durably wrote 55 partial checkpoints. The slice exited 75 because the capture imported a missing Panel scope fixture. During that run, 582 tracked input files changed in the live checkout. Its slice log records a successful 55-owner partial memo. The next planner may reuse earlier owner facts after recapture and validation.

The exact six-case Panel fixture came from authenticated peer g1-m02, SHA-256 `b30b107871167cac1989f73d20711897db42c9574ef1aebb732b03763acc8b12`. All 13 Panel tests now pass (`20261228T083957062Z-23955-6e25j2`). The first run with the fixture had a duplicate DOM query because the ticket Vitest config omitted normal globals and Testing Library had no automatic cleanup. The corrected test environment isolates each panel case.

The [bounded import census](r50-missing-relative-import-census.md) identified 20 distinct additional JSON fixture paths. We recovered six whose available donor copies agreed (`20261228T083745669Z-18476-xcutf5`), then 13 authored g1-m01 fixtures whose test importers match live byte for byte (`20261228T083919124Z-22353-ymdk05`). Several peers had older or structurally different variants. The g1-m01 copies supplied newer or broader vectors for the unchanged importers. [The remaining Warden fixture](warden-handoff-fixture-0839.md) was absent on the sampled peers and was authored from the existing SQLite-backed oracle. Its full suite passed.

Exact peer recovery restored [the World3d held-input owner](world-held-input-owner-0837.md) and [the ZIP stream and viewport owners](IMPORT-RECOVERY.md). The last repeated census found the viewport as the only remaining ordinary missing import before its verified restoration from g1-m21. The ZIP package tests passed two tests and 1,111 assertions on unchanged live inputs.

The replacement release R51 started in `20261228T084017687Z-24692-46gf0z` with the same managed release target and a fresh planning capture. The native local compile and the separate fleet test remain independent.
