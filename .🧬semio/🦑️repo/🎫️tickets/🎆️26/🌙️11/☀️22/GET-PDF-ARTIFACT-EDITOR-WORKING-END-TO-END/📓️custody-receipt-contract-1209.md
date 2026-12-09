# PDF custody receipt contract — 2026-12-09

`capture-pdf-wasm.ts` now publishes completion and prototype fields after its admitted Cargo capture, successful compiler observation, output hash comparison, copying and retained-view recheck. It preserves the compiler observation digest. `describe-custodied-pdf.ts` and the producer share `pdf-custody.ts` for completion, digest and exact four- or six-file roster validation; the descriptor consumer continues hashing every captured file and comparing the emitted descriptor pair with the owner pair.

The four-file log observer can still supply its existing hash-only receipt. Its acceptance proves only the reported file identities and completion fields; it does not establish a retained compiler observation or source freshness. The six-file retained capture records an observation digest, but this focused contract test does not run Cargo or prove a fresh product.

`pdf-custody-cases.json` and `pdf-custody.test.ts` exercise the retained producer/consumer shape, exact roster, missing or duplicate files, completion and digest failures, against an independent SQLite query. The focused run passed 2 tests and 16 assertions. No compiler build was started by this correction.
