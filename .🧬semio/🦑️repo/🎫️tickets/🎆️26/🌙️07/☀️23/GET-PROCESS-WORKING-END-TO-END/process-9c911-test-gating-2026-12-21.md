# Captured Process test gating

Read-only inspection of exact held source `/Users/ueli/.l/3f08/c/9c911fe92a00` found both new fixture files present. The mutation receiving test is mounted by `🧬️mutation-decode/🦀️.rs:252–254` only under `cfg(test)`; the host Cargo manifest declares its `serde_json` dev dependency. Its `semio_framework_value::native_decoding::NativeCallFailure` path is re-exported through the captured value facade and native-owned decoder, and the diagnostic type derives `Copy`, `PartialEq` and `Eq`.

The clipboard tests are part of the explicit `process3d_production_and_clipboard` integration test target: `✏️editor/📦️packages/🦀️rust/Cargo.toml:127–129` points to `🧪️tests/🔬️unit/🧩️production-and-clipboard/🦀️.rs`, which imports `📋️clipboard/🦀️.rs`. The editor manifest declares `serde_json`; `ArtifactView::new` explicitly creates an unbound operation and `operation()` returns `Fault`, so the missing-authority test exercises its intended branch. `ClipboardError::Refused` stores the same structured diagnostic Fault.

Read-only SQLite checks against the actual captured fixture bytes passed seven receiving priority rows and the invalid clipboard seed row (`20261221T044525524Z-82632-ytcyzr`). This is not a Rust typecheck or execution of the Rust tests. No concrete new source defect was proven, no source was changed, and no build was started.
