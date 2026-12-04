# Bounded Native Receipt Probe

The selected existing fixture was `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🚚️window-resource/🧪️tests/🦀️.rs`, containing three tests. Its crate, `semio-ui-contract-window-resource`, declares no dependencies. `repo test-file --json --dry-run` selected its single local `cargo-test` library route and `cargo test -p semio-ui-contract-window-resource --lib`.

One normal `repo test-file --json` attempt requested the internal snapshot-terminal channel, with a 150-second external bound. The owned command exited 130 after the bound. Fresh snapshot capture reported 177,602 files copied in 113.05 seconds, followed by a pinned tool notice. No Cargo test start, result JSON, provisional receipt or terminal envelope was observed before cancellation. The external verifier therefore could not be run and the real receipt chain is not verified. The bound was not extended and no second run or Process build was started.

`run-receipt-probe.py` records the one invocation and `verify-receipt-probe.py` is the prepared independent consumer. Generated logs and incomplete output from this attempt were removed after this audit; no other generated directory or live watcher was changed. Existing cache/offload/resource coverage and platform-attestation limitations remain.
