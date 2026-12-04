# Integrated current-source debug validation

The pinned macOS ARM64 Cargo prototype finished in 27.89 seconds with one compiler job. It reused the ticket's `entry` target, with `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_INCREMENTAL=0`, `--offline`, the shared `Cargo.lock` under `--locked` and the July 20 nightly. The recovery seed started the Python runner through the existing guarded tool path. Cargo ran from `/tmp` using the absolute production manifest and the ticket's cached registry. The exact executable was cloned into a digest-named directory and hashed there and in the original Cargo target.

Candidate SHA-256 `9c2ae30042c36cefcdca5f68eb136b9ec0098acb3b9ec87340aeb8d1f4f68929`. The prototype used the active checkout. It is a diagnostic binary and carries no immutable-source release receipt. The sole canonical optimized release build remained queued.

## Exact candidate checks

| Check | Result |
| --- | --- |
| Public CAS status from a separate working directory via `--repo` | Native-handler profile, private physical volume and receipt parity, exact JSON fields, English and German, role priority and expiry, malformed receipts, argument refusals |
| Public guarded Bun | Exact selected test and no-match result matched direct Bun, with the guarded native route recorded in both profiles |
| Build-route inventory | All 33 declared routes agreed across public CLI, German invocation, Ajv and official MCP client |
| Command help | 7 tests, 344 assertions |
| Build query projection | 2 tests, 41 assertions, including output from outside the checkout |
| Graph channel | 6 tests, 110 assertions, including cancellation before partial output |
| Tool dispatch | Public registered tool dispatch contract passed |
| MCP cases | English/German CLI and asynchronous MCP cases agreed |
| Official MCP SDK | 78 advertised tools, 71 build tools, asynchronous task events and result |
| Live tool inventory | 32 checks passed, including edited, malformed and absent registry |

The subsequent fleet help catalogue change is outside this exact build. On the next ordinary link, verify both `repo --lang=en fleet --help` and `repo --lang=de fleet --help` advertise `rates, broken, health, findings, sources` under `--section`.

Pinned cache and CAS library metadata also compiled for Linux ARM64 musl and Windows x64 GNU after the source split. A fresh MSVC Windows unit graph with pinned compiler configurations kept the cache and CAS units inside all unchanged source-envelope limits. See [native CAS status](native-cas-status.md).

## Fleet worker follow-up

After the fleet worker report interface landed, a single serial prototype attempt reused the same Cargo target and was terminated before Cargo emitted output. The previous binary digest remained unchanged. The enforcing warden reported a swap-free danger hold, 315–342 MiB effective swap room, an 819 MiB danger threshold, a 2,457 MiB resume threshold and zero reachable capacity. Physical free space fell below 850 MiB during the observation. No second compiler or canonical release request was started.

The current fleet worker report leaf passed exact English and German JSON/text against the retained TypeScript renderer in its private fixture, with 909 assertions. The public gate is `verify-public-worker-report.mjs`, which first verifies both languages' `fleet status --help` and then confirms that an ordinary public worker request profiles the native report. The previously frozen binary fails the new help check because it predates the authored catalogue correction. The current-source integrated worker and help checks await a new link.
