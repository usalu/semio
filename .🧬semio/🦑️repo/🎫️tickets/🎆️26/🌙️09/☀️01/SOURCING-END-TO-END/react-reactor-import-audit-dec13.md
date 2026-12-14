# React Reactor Import Audit — December 13

The managed `react-factory-contract-3840-dec13` owner reports one first compiler error: E0432 in `semio_plugin_reactor_app`, line 62, for `semio_plugin_job::{HostProgress, HostReceipt}`. Native agent owns that repair. Nearby imports include the job crate's wire and typed operation items; the current summary records no independent diagnostic against them. Absence of a reported first error is not proof they compile.

At the last observation the owner was still running, with 654 units compiled and 598 reused. The owner log did not contain individual Cargo compiler-artifact records or a detailed component log path. Therefore neither the previous factory/app fix nor declaration emission can be independently certified from this summary; the actual settled watcher and detailed Cargo records are required. No build or production edit was performed.

The canonical Rust/TS wire implementation is `🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/📨️host-receipt`; the ShellHost `⚡️host-effects/🟦️.ts` produces encoded receipts and progress. Existing plugin `⏳️operation-progress/🧪️tests/🟦️.ts` validates schema and byte envelopes, and retained mounted tests exercise exact token, monotonic progress and receipt ownership. These are live contracts, so dropping the types is not a valid repair.
