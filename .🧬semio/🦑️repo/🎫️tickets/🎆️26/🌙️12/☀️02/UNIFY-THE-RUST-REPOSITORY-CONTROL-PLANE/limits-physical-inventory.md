# Physical inventory for repository limits

## Admission and reporting

Explicit files, directory contents and Cargo manifests use one deterministic inventory and the authored file budget. Repeated inputs and descendants already covered by an explicitly selected directory consume no additional slots. The same ordered inputs produce the same result regardless of argument order. Inventory rejects links, junctions and paths escaping the root and prunes the authored generated and cache directories. The limits command shares this inventory between source checks and crate selection, so overlapping inputs no longer trigger repeated directory walks. Crate comparison uses the accepted Rust sources and the compiler's measured closure. Cargo manifests, locks and source contents go through bounded physical file reads.

The public light command now sends its typed names-only request to a Rust worker through owned execution. The worker keeps large inventories in a bounded private sidecar and sends a small receipt. The command retires the sidecar after the inventory is consumed. The existing TypeScript implementation remains independently callable for preflight, watch and unavailable native execution. It checks cancellation and yields periodically while traversing. A cancelled public command exits 130 before writing a report. Invocations with `--json` send inventory, crate progress, missing-machine diagnostics and refusals to stderr. Stdout carries only the report.

## Verification

The shared fixture reproduced the original escape through explicit links and argument-order-dependent file cap. The test now compares Rust and TypeScript against an independent Python inventory using `os.scandir` and UTF-16 ordering. Ajv validated the native inventory sidecar, and its receipt matched the sidecar byte count. Both implementations rejected external or linked inputs and matched the cap with duplicate and overlapping arguments.

All 31 macOS inventory, file, crate and watch tests passed. The strict TypeScript check of these entry points passed. The public optimized macOS command scanned three overlapping explicit names through the native worker and produced one clean JSON report covering six files. The disconnected ARM64 Linux guest passed the native inventory fixture, including cancellation and the path boundary. Native Windows execution remains unverified. [Guest runner](run-linux-guest.py)
