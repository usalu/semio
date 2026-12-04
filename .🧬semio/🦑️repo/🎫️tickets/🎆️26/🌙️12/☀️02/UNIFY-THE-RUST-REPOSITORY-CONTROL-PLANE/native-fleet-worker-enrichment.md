# Native Fleet Worker Enrichment

## Public workers output

The installed Rust launcher now routes four parts of `repo fleet status --section=workers` through the same bounded Rust process that already reads worker readiness and recent results. The native process observes disk usage, replica access, published hostname conflicts, and fresh graph mapping queues. The public command keeps the standard selection, English and German language resolution, row shape and origin filtering. Worker details are streamed with typed frames, so a client can retain complete observations before a later source reaches its deadline. Requesting one origin restricts the detailed record reads to that origin while still checking published hostname conflicts against the fleet.

The Rust reader opens the admitted fleet store through the shared physical workspace. The same descriptor check holds the returned bytes and modification time. A stale mapping cannot borrow the timestamp of a later replacement. An access notice must name the physical origin used to read it. Host labels remain descriptive. The change does not treat hostname, disk or mapping observations as worker credentials.

Three readers still use the retained TypeScript owner. Replica tree attestation and freshness keep their existing verifier and native view/journal workers. The warden memory section still merges local state with remote mirrors. The last collection result remains the existing read-only display projection. Fleet status aggregation and rendering also continue in the TypeScript runtime. No remote operations or write permissions moved in this change.

## Verification

The macOS arm64 debug binary `9f23527f8c73328cf39a20fd9558a9a9555d8c97f45188d7fd0dea606fb673f4` linked successfully on the pinned July 20 Rust nightly. The final loaded source and this exact binary passed seven tests and 92 expectations. The neutral fixture compares the new native path with the retained implementation, and Ajv independently validates the frames against the authored schema. It verifies a valid disk report, hostname conflicts including the group server, origin-scoped details, wrong-origin access rejection, expired mapping rejection, leaf symlink refusal, incremental publication and cancellation. The same fixture shows that collection data still joins successfully through its current owner and a malformed collection record stays absent.

Two public process cases exercise standard English JSON and German origin-scoped JSON. They match after excluding the independent wall clocks and verify the actual `tool.fleet.workers.native-enrichment` path. The earlier readiness suite also verifies a slow output pipe terminates cleanly at the watchdog, unavailable inputs and partial bounded scans.

Three alternating live headless pairs returned the same 18 origins and liveness counts. Both paths observed 18 hostname, 17 disk and one mapping record per sample. A transient memory mirror count varied in one row between live samples. Live median wall time went from about 930 to 887 ms with overlapping ranges. On the populated fixture the native process incurred additional startup overhead. The evidence supports route and output parity without a stable overall speedup claim.

The Windows MSVC source envelope passes with 190 CLI files and 18,483 active lines including the pinned generated assets. The fleet leaf is 18 files, 2,091 active lines and 230,704 source bytes. This check covers source admission; public runtime verification is macOS. A follow-up collection migration was deferred when the host warden cancelled subsequent Cargo attempts during critical swap pressure. The working tree includes only the verified four-field native stage.
