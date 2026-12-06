# Shared Rust tool resolution

The Rust framework now owns host-specific command discovery, interpreter selection, package roots, distribution pins, aliases, and sibling executables. A frontend supplies the host, bounded file reader and machine-state partition. The CLI inventory and execution paths both use this implementation. The optional Cargo feature keeps the locator out of registry-only build dependencies.

The resolver feature passed all seven framework tests. A locked macOS debug build completed in 1m55s and produced SHA-256 `0876d072e8d76b1effc7afe59bb53271cb5276af55607ebf3a33c886e3d35114`. The public comparison used the preceding frozen CLI `1234defe4a05`, seven alternating runs per binary in each of five temporary workspace layouts. All 70 launches returned the expected result and both binaries emitted identical inventory bytes in each layout.

| Workspace layout | Previous median (ms) | New median (ms) |
|---|---:|---:|
| first | 23.21 | 23.53 |
| wildcard | 23.33 | 23.06 |
| both | 23.51 | 21.45 |
| missing | 23.98 | 22.56 |
| no-via | 22.50 | 22.38 |

Timings exclude the first observation per binary and are descriptive samples taken during concurrent builds. The benefit established here is a common implementation with preserved public behavior. The same binary passed six localized live-registry checks and four real alias invocations against an independent argument-capturing process.

The locked source-envelope audits covered 405 first-party units on each of macOS and Linux, and 404 on Windows. All three had zero exceeded limits or missing generated inputs. The Windows CLI library used 18,145 observed lines against its 18,500 budget. Execution of this exact CLI was verified on macOS. The other two results measure source envelopes.

Reproduce the public comparison with the ticket’s `qualify-framework-resolver.py` after building the CLI into the verification target. Raw digest-specific receipts are under the ticket’s generated routes directory.
