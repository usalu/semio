# Native Channel Follow-up Errors

The captured `🗑️generated/native-after-channel-owner.err` contains one Rust diagnostic: E0428 for duplicate `ListDeltaView` definitions at `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🔺️diff/🦀️.rs:81` and `:105`. Cargo reports that `semio-framework-mutation-diff` failed due to one previous error; its other 22 diagnostics are warnings. No independent parallel error is present in this capture. Later compilation units remain unverified.

Verification: searched the complete captured output for Rust error headers and inspected the E0428 source locations. No production files were changed.
