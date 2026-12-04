# Shared Slots Retirement Recovery

The Hub source snapshot `efe459d4c2b5` produced E0599 because `NativeSharedSlots::resume_original_recovery` calls `receive_original_effect_retaining_work_with` on the restricted `NativeRetirementDecodeControl`, while that captured version only had the method on `NativeDecodeControl`. Ordinary `recover_original_effect` returns a consumed poll and is not equivalent to keeping the original Work proof for separately funded receipt payout.

During the investigation, a peer added the exact method to the live retirement control at `🌱️value/🛬️decode/♻️retirement/🦀️.rs:262–270`. It delegates to the original retained-work driver under retirement funding and accounting. The shared slot already checks for pending recovery and original authority before invoking it. No duplicate method or call-site change was made by this work.

The existing schema-validated shared-owner fixture passed through managed Bun: 12 tests, 31 assertions, using SQLite as an independent oracle. It validates contract examples, not Rust compilation or the new method’s actual runtime recovery. A new Hub Cargo run using a fresh source capture must verify compilation. No Cargo build was run by this work.

Separately, the previous diagnostic fix was narrowed as requested: `Severity` is public only through its mutation owner; retained-diff uses a private import, and both Rust test modules explicitly import from the owner. Cargo manifests and locks remain untouched.
