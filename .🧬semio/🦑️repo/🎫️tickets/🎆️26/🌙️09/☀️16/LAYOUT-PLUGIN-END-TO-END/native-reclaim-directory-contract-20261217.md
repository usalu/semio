# Directory reclaim flow contract

The prior kick mismatch is resolved by the directory-backend retirement evidence: kick is a mounted-image block-return mechanism and current reclaim has no kick port. Removed only the unused `ReclaimKick` schema definition and the `kicks` member from `ReclaimVectors`, plus the obsolete kick sentence in the native reclaim docstring. No other unit-hash source referenced the vector definition. The separate kick module and its independent platform policy are untouched.

All existing native fixture `vectors` and `followers` rows remain. Added an independent SQLite check of their due/demand and follower outcomes in `⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/♻️auto-reclaim/🧪️tests/🟦️.ts`. The full focused suite passed 10/10, 95 assertions, including schema validation, both independent oracles, and current collector flow. No Cargo build, live GC or daemon restart ran.

Other changed paths: `🏃️process/🦀️cargo/🛤️native/🗑️unit-hashes/🧬️schema/🔣️.json` and `🏃️process/🦀️cargo/🛤️native/🗑️unit-hashes/♻️reclaim/🦀️.rs`.
