# Retained artifact limit and streaming

A retained g1-m11 schema version raised the artifact limit from 512 MiB to 1 GiB. The live schema had lost that change; the general offload output limit already allowed 1 GiB. The retained version and original base were independently hash checked.

The schema now retains 1 GiB. Upload hashes a held file descriptor and streams bounded chunks while checking file identity and content for changes. Download streams into a unique temporary file, verifies byte count and SHA-256, then renames it into place. Unsafe upload paths are refused before content writes. Both operations accept cancellation.

Language-neutral fixtures cover five size boundaries, six download outcomes, and four upload outcomes. Controlled Bun diagnostics against the live implementation passed: runs 20261220T232941082Z-10074-vjz2gr and 20261220T232941054Z-10073-9zpz7d. The limit oracle uses SQLite. These are targeted diagnostics, not the managed project test suite; the latter, cross-platform behavior, and integration into a fresh fleet stage remain unverified. Blocker g1-m12-1088 remains open.

The content interface does not automatically retry streams, so both transfers now recreate their stream under the existing worker outage policy. Controlled run 20261220T233217070Z-21210-ns63hl passed after injecting a transient failure into each transfer. A loopback HTTP server and the real HTTP content client transferred and verified 2,097,153 bytes in run 20261220T233307754Z-24915-i3bkre. Managed suite, cross-platform behavior and integration remain unverified.

Transfer APIs also expose per-artifact phase progress for hashing, upload and download; retries restart the corresponding phase. Loopback run 20261220T233420353Z-29895-21e1se verified monotonic progress within a successful phase and its final byte count.

Controlled run 20261220T233609355Z-37656-6hjaxo verified that cancellation during a multi-chunk upload preserves the actual abort reason rather than masking it with descriptor cleanup. This was on this macOS host only.

An actual interrupted HTTP body produced a raw ECONNRESET and was not retried (run 20261220T233649788Z-40421-dovjzs). The HTTP content stream now translates non-cancellation reader failures to retryable content errors. The same loopback interruption passed in run 20261220T233704346Z-41387-5aq8bv; Ajv validated the language-neutral interruption cases and the live content implementation in 20261220T233758220Z-44854-obut4y. Managed tests remain unrun. The distinction between an internal HTTP deadline and caller cancellation, and transfer duration at the 1 GiB limit, still need explicit verification.

A simulated 100 ms HTTP transfer deadline produced a nonretryable timeout in 20261220T233820042Z-46446-hwzeqh. Stream handling now treats its own deadline as a retryable outage while preserving an explicit caller abort; the loopback deadline retry passed in 20261220T233843122Z-48059-kjhqbq and the caller-abort reason and unlocked stream passed in 20261220T233908902Z-49801-kad7ll. The existing HTTP timeout bounds each entire transfer, so a sustained transfer slower than that deadline may repeatedly restart; 1 GiB over a slow link remains unverified.
