# Store Retirement Control Owner

Both stock native and Note captured the same E0433 in `semio-os-store-text-io`: its recovery trait referenced the loan crate directly without declaring it. The already-declared `semio-framework-value` facade re-exports the exact `NativeRetirementDecodeControl` from that loan owner through `native_decoding`. The store now uses that existing type path, without changing its manifest or lock; retirement control remains the identical type.

A focused pinned Bun regression failed on the old path, then passed one test and four assertions, checking the manifest dependency and both re-exports with a SQLite comparison. The actual Rust compile remains the end-to-end verification.

Separately, test-only `semio-os-space-testing-sqlite-native-caller` imports the loan owner's `NativeDecodeWithRetirement` trait, which the existing facades do not re-export. Its manifest needs the direct path dependency `semio-framework-value-native-decoding-loan` to `🔨️modules/🌱️value/🛬️decode/♻️retirement/🔁️loan/📦️packages/🦀️rust`, followed by normal owned lock reconciliation. This unrelated change is deferred until the active native and Note publications settle; no manifest or lock was changed for it.
