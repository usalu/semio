# Bounded Tender semantic equality

`semio_tendering::TenderEqualityCursor` compares the actual Tender and Item fields without copying either value. It binds the addresses of two immutable source owners, quotes fixed birth storage/work and the next minimum work, and uses `advance_paid` to charge before source projections and each compared byte block. It returns `None` while pending and `Some(equal)` when complete; changed-source and cancellation refusals are sticky. The caller must retain both original sources unchanged and settle the charge receipt even when the callback refuses after previous work. Pointer identity does not establish custody.

The existing `read_layout_revision_checked` now uses this cursor for embedded-versus-current Tender equality, with checkpoints between bounded turns. It preserves derived `PartialEq` behavior for all fields, including optional presence, float NaN, signed zero, vector lengths and string bytes. The cursor allocates no collections and imposes no item-count cap. It proves equality only; it is not a full resumable Layout import or a mounted PDF action.

The shared `native-tender-equality.json` fixture covers 23 field cases. The actual standalone Tender crate passed 48/48 offline/locked, including shared vectors, optional-field absence, pause/refusal inside a string, substitution, cancellation, NaN and signed zero. An independent lodash deep-equality test passed the same JSON-compatible cases. The fixture does not attempt to validate NaN through JSON; that behavior is checked natively.

An optimized native microbenchmark compiles the actual cursor module with minimal equivalent Tender/Item structs. Its 1 MiB equal-title probe reported derived equality 2.05 ms and cursor 3.64 ms over 100 comparisons (~1.8×); a 100-row probe reported 1.82 ms and 3.85 ms over 1,000 comparisons (~2.1×, about 2 µs additional per document). These are isolated synthetic probes, not a full editor benchmark. The cursor charges and loads complete 64-byte or 16-byte words before comparing, with per-byte tails. Performance parity has not been demonstrated.

From the ticket root:

```sh
NATIVE_TYPES_TARGET="$PWD/🗑️generated/native-types/hub" CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 sh native-types-cargo.sh test -j1 --offline --locked --manifest-path '/Users/ueli/Documents/semio/✏️s/🔌️plugins/📑️tender/🗿️artifacts/tendering/📦️packages/🦀️rust/Cargo.toml' --quiet
```

From the workspace root: `node --test --experimental-strip-types '✏️s/🔌️plugins/📑️tender/🧪️tests/native-tender-equality.test.ts'`.
