# Native Registered Tool Capture

## Baseline and scope

The frozen `df8a4c15012a` CLI used Bun to execute every ordinary structured Git and Tar capture. Four actual public invocations returned successful JSON receipt version 1. English Tar took 394.06 ms and Git 219.15 ms. German Tar took 254.09 ms and Git 221.89 ms. These are isolated samples. The exact executable hash, outputs and boot markers are recorded in `🗑️generated/routes/tools-capture-public-before.json`.

The selected increment is ordinary `tools exec --capture-tool-v1` for current registered capacity-free tools under the existing native executable, environment, cwd and workspace checks. Only this scope can reuse the direct child owner. The existing captured route also serves managed Go and other compiler callers. Those still need their existing capacity/toolchain owner, including its grant and compiler-specific environment. Rustup delegation remains with the existing owner. The shared capture contract should govern stream bounds, the optional declared probe, the JSON receipt and the timeout.

The retained CLI returns status 1 and empty stdout when a probe fails, including when a tool has no declared probe; its German diagnostic contains the authored tool failure text after run-log notices. A successful child with a nonzero exit is still a valid capture receipt, so the public command returns 0. No second CLI link was started for the audit.

## Implementation

The CLI reuses the native registered tool resolver, authorized environment and working directory, physical source check and owned child. The capture schema owns the probe deadline, stream limits and output contract. The existing capture library owns optional probe selection, typed child outcomes and JSON encoding. The physical child stops when either stream exceeds its own bound. Probe refusal suppresses the requested invocation, while interrupt settlement drains the owned process tree before discarding the receipt. Ordinary heavy, managed-toolchain and unsupported scopes continue through their existing owner.

The compiled native CLI used SHA-256 `bd2bfc884217af32c7e1009c7954f9c1dd7aa5d39dc263ce7b1e9b28ff7b657e`. Real Git and Tar receipts matched the prior public binary byte for byte in English and German. The Git fixture preserved spaced, empty and Unicode operands, separate streams, and child exit 7. Both whole-output and first-line registry probes worked through the public entry. Wrong probe, overflow on each stream and mixed capture/light refusal produced no receipt. During a live Git command the German progress line appeared, SIGINT produced exit 130 with empty stdout in 87.42 ms, and the fixture child was reaped.

## Verification

The native domain test passed seven neutral vectors, also reproduced independently with Ajv and ECMAScript text rules. The target-aware physical source audit passed macOS ARM64, Linux ARM64 and Windows x64. The CLI had 18,434, 18,313 and 18,492 active lines respectively with an 18,500-line ceiling. This gate checked source on Linux and Windows. All public runtime results are macOS.

Seven order-alternated warm pairs per row ran the same public `--version` capture with exact output and one discarded warmup per executable. The median wall times were:

| Tool and locale | Retained | Native |
| --- | ---: | ---: |
| Git EN | 241.22 ms | 23.92 ms |
| Git DE | 268.52 ms | 22.02 ms |
| Tar EN | 275.31 ms | 19.98 ms |
| Tar DE | 512.22 ms | 38.73 ms |

The first functional pair contained a 971.59 ms native English Tar sample and a 276.38 ms retained sample. The separate warm series above included every measurement after warmup and retains the range and trial order.

`native-registered-tool-capture-materials.txt` identifies the eight authored files. `verify-public-tool-capture.py` and `verify-tool-capture-schema.mjs` reproduce the proofs. The exact subject, material hashes, public receipt and latency measurements are recorded under `🗑️generated/routes`.
