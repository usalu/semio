# Streaming the native tool inventory

The CLI formerly resolved every tool, built a vector of JSON rows and serialized a complete output string before writing to stdout. Text output also built a vector and joined it. The native route now emits registry entries in order. The JSON serializer uses a bounded output buffer and retains one resolved row at a time. Text output flushes the heading and each row. When a consumer closes the pipe, the CLI returns success and stops visiting rows as soon as the writer observes the closure. Selection and language errors still precede any output.

The closed-writer test was red against the previous collection strategy because it visited all three fixture entries before observing the broken pipe. Its streaming counterpart passed, along with 17 other CLI tool tests. A separate SQLite/Python oracle checked Unicode output and downstream closure against the same neutral fixture.

The final macOS debug CLI was `799562d4aabc429e1afd9d6f21140ef8118b1b004bf8cd52cc1e41dd12b41de2`. Against the preceding frozen CLI, the complete English and German text and JSON outputs were byte-identical. Four modes each received seven alternating closed-pipe samples per binary and five time-to-first-byte samples per binary. Every closed-pipe invocation exited zero and wrote no diagnostic.

| Language and output | Bytes | Previous / new first byte (ms) | Previous / new closed pipe exit (ms) |
|---|---:|---:|---:|
| en text | 4762 | 25.99 / 16.36 | 27.00 / 16.90 |
| en JSON | 59760 | 23.46 / 13.77 | 19.23 / 13.01 |
| de text | 4770 | 18.43 / 11.11 | 19.56 / 11.60 |
| de JSON | 59760 | 32.75 / 18.78 | 34.67 / 15.54 |

These are medians on a busy macOS host. They establish the measured change on this workload. The five-case inventory layout comparison, six bilingual registry operations, four alias invocations, eight Cargo TOML inputs and full live pin parity also passed. Strict macOS, Linux and Windows locked source-envelope checks passed. The Windows CLI has 18,492 observed lines against its 18,500 limit. Further command migrations are being assigned to their Rust domain libraries.
