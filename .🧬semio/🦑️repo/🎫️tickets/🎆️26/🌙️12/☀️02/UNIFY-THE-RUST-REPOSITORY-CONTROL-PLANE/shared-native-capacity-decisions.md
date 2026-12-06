# Shared native host-capacity decisions

The native CLI status reader now depends on the Rust admission decision library directly. The companion tests depend on that same library. An execution coordinator can evaluate the same host sample and queue without linking the CLI. The new library exposes its JSON document type explicitly, uses the original policy and schema, and introduces no new external dependency.

All 382 complete decision documents agreed with the language-neutral fixture. This covers 55 named admission cases, 160 generated admission cases, seven named ramp cases and 160 generated ramp cases. The comparison includes every decision’s position, grant size, job count and reason. The independent recursive SQLite implementation and the retained TypeScript implementation passed the two corresponding suites with 1,230 assertions. Separate Rust tests passed for shared physical footprint, exclusive keys and idle-grant accounting. The locked Cargo check of the complete native CLI passed.

The production public writer still uses the retained admission path. Moving policy out of the CLI is one prerequisite. Live host sampling, queue custody and child retirement must agree before changing that writer.

The linked macOS development CLI (SHA-256 a8096209d7dcf8a288ec98861af3c581a158ea0048d79a89e3fe2003a44a3caf) also served all ten live public status observations across queueing, admission, competing updates, return to the original amount and retirement in English and German.
