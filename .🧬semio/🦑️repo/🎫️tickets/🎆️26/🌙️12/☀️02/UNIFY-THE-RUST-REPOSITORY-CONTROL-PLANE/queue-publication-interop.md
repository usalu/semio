# Queue publication interoperation — 4 December 2026

The actual JavaScript queued lease API provisioned a private native-fixed-image resource and its canonical claim namespace on macOS. A separate process ran the maintained Rust lease-reader-interop example with --register. The ticket fixture verify-queue-publication-interop.ts passed with exit 0.

The Rust-published ticket contained the canonical reported name and exact version 1 shared-cohort payload with the Rust process PID. The independently opened canonical claim database contained the expected resource identity, and an independent SQLite BEGIN EXCLUSIVE was blocked by the live Rust claim. A real JavaScript exclusive waiter observed waiting behind the Rust ticket while Rust deliberately held no data lock. After the Rust process closed normally, its ticket and claim disappeared and the JavaScript writer acquired the lease.

The fixture then held a real SQLite exclusive transaction on the original retirement catalog and separately on the claims-directory admission database. In each case Rust refused and the original queue contents remained unchanged. This establishes interoperable queue publication and withdrawal on this macOS host. The registered example does not yet acquire the protected data lock; the test does not claim complete Rust admission, fairness, crash cleanup, or whole-image Store custody. Linux and Windows queue interoperation remain untested.

The tested maintained example SHA-256 was 5f3600e4432a4734b83079ea7055f27e1f5862c5be518ad6d8a77c2d5c4cd568; the fixture SHA-256 was 05f830b0569731208afa09cdae8cf8bd32b8bbfcb0bec2156a8fa61eb265753a. Private generated fixture state was removed after the run.
