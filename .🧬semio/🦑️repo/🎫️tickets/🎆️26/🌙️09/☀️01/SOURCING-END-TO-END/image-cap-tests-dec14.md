# Image cap tests (2026-12-14)

## Cause
The budget tests, the fixture corpus, the Python oracle and the Rust mirror `image_cap_bytes` had drifted: they claimed per-platform image caps for linux (128 GiB) and win32 (64 GiB). The source of truth, the shard schema (`native-build/image/shard/schema`, `maximumImageBytes` has only `darwin: 2^35`; its own test asserts cap 0 = no limit for linux/win32), and the TS implementation (`imageCapBytesV1` -> `Infinity`) declare a limit for darwin only. The code was right; the tests and the Rust mirror were stale.

## Fix
- Fixtures: linux/win32 corpus rows now `capBytes: null`, `oversize: false` (ids `linux-large-unlimited`, `windows-large-unlimited`).
- Test file: oracle limits are `{darwin: 2^35}`, the Python growth model uses `limits.get(platform, inf)`, the linux oversize expectation is `[false,false]`, docstring updated.
- Rust mirror `elastic/🦀️.rs`: only darwin has a cap, other platforms `None`; its Rust test asserts `None` for win32 and linux.
- Policy `state.needBytes` untouched.

## Files
- budget/🧪️tests/🧫️fixtures/🔣️.json
- budget/🧪️tests/🟦️.ts
- budget/📐️elastic/🦀️.rs
- budget/📐️elastic/🧪️tests/🦀️.rs

## Results
- `repo test-file` on the budget test: 28 pass, 0 fail.
- `repo test-rust` for `semio-framework-repo-cache-elastic`: not verified. First waited on memory capacity, then cargo refused ("Cargo runs only through the native repo binary"), so no Rust test ran.
