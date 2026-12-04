# Native limits reports for source-only inventories

The operations catalogue now registers a native `repo limits` handler for complete source checks with no Rust or Cargo obligations. It covers explicit source paths, non-Cargo directories and source-only workspaces using `--all`. Rust files, Cargo manifests and directories that could contribute an owning crate continue through the existing full checker, including lock resolution, derive analysis, compile-unit closures and memory predictions. `--watch` continues through the resident owner.

The native report reuses the bounded physical inventory, authored limit and debug policies, bilingual text catalogue and closed report schema. It reports line counts and script diagnostics, preserves strict and usage exit codes, and puts diagnostics on stderr for JSON commands. It counts current telemetry keys from the local checkout and memory records from the fleet store under the existing bounded store authority. Fleet reads use four or fewer scoped readers and parse bounded buffered records. Compile-unit peak counts still reflect the union of both sources.

## Verification

- Three public process cases passed 24 assertions, including output conformance against the retained TypeScript command and Ajv. The neutral corpus covers script markers and debugger statements, Unicode and CRLF, duplicate and overlapping paths, line thresholds, selected and expired telemetry keys, a second source of fleet peaks, localized text, strict exit codes, outside or missing input diagnostics, skipped generated paths and the 200-row report cap. A process interrupted during telemetry inspection returned 130 with empty stdout.
- The active macOS checkout returned identical native and TypeScript JSON on each matched timing pair. The initial Rust implementation read the remote publications one byte at a time through the JSON reader. The final implementation uses buffered, bounded reads.
- The existing limits and inventory suite passed 56 tests with 954 assertions, including the original Cargo lock, Rust source, derive, crate closure and watch tests. The CLI cross-checks passed for ARM64 Linux musl and x86-64 Windows GNU. The earlier real Linux guest verified the shared physical inventory; direct limits presentation was exercised on macOS.

## Active checkout latency

| Peak sources | Native Rust median | TypeScript median |
| --- | ---: | ---: |
| Configured fleet and local telemetry | 113.7 ms | 330.8 ms |
| Local telemetry with an empty fleet override | 8.3 ms | 148.6 ms |

Each row uses six interleaved calls for one explicitly named TypeScript source in the active checkout. The fleet store had 17 visible origins and 16 memory records during the investigation. The parity comparison covered the full report on every pair. The earlier byte-at-a-time reader measured 514.0 ms native versus 265.6 ms TypeScript under its initial workload.
