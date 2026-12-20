# GIS Native Cargo Termination

The observed Cargo log ending without `Finished` or an error does not establish an exit status, signal, cancellation, or failed publication cause. The process owner remains live; its app-owned stderr pipe was not read. No repository-owned observation examined in this narrow audit establishes the terminal cause.

For component-pass builds, the repository already captures the Cargo exit and uses `cargoSilentExitV1` to add a signal-aware silent-exit diagnosis; the resulting `Native build failed` error includes a report path and captured stderr tail (`🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts`, lines 1387 and 1594). The caller-delivered error and named report are the relevant future diagnostics if this build takes that path; their availability for this particular child is not established. Do not infer a signal from a truncated log or absence of a receipt.
