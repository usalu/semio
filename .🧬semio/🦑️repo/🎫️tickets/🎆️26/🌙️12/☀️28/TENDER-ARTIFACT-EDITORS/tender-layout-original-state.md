# Resumable Layout original-source phase

`semio_tendering::LayoutOriginalState` now validates the optional embedded `s.tender.layout.original` field without allocating or retaining a borrow. A `LayoutOriginalFieldSource` supplies stable identity, count and bounded indexed field projection. The owner must retain the exact immutable source until the state and any loan are retired; a pointer/identity check alone does not establish custody. `birth_bytes()` and `birth_work()` quote fixed state storage and source projection. `next_work()` quotes the next productive minimum: two units while scanning fields and three while checking original hex, or one for a terminal check. `advance_paid` invokes the caller's charge callback before each source projection and each validated byte; the caller settles the charge receipt even if the callback refuses after earlier work. `advance` is the synchronous, infallible-charge façade over the same implementation.

The state persists field index, duplicate detection and `PdfOriginalHexState` frontier. It rejects duplicate or malformed field shape, empty, odd, oversized, uppercase or invalid hex, source substitution and cancellation. It returns an index or original-text loan only after completion; the caller must fund the documented source/field projection before these lookups. The existing checked `embedded_tender_checked` path and `layout_original_hex` now use the same state through a serde JSON field projection. This phase validates only the optional original file field; it does not prove the embedded Tender identity, visible edits, layout bindings, retained allocation ownership, or a full controlled PDF import.

Language-neutral cases live in `✏️s/🔌️plugins/📑️tender/🧪️tests/native-layout-original-fields.json`; the Rust state and an independent Ajv JSON Schema test consume the same 11 vectors. Rust coverage also exercises insufficient grants, charge refusal before field access, interrupted hex cancellation, source substitution and sticky refusal. The full standalone Tender crate passed 42/42 with the pinned native fallback, single job, offline and locked. The independent Ajv test passed 1/1 with Node's TypeScript stripping. The official `repo test-file` was queued on host capacity and was canceled before it launched; the permitted native fallback supplied the result. `repo limits` reported nothing near or over for the touched Rust and TypeScript files. The targeted Cargo target was released after the run.

From the ticket root:

```sh
NATIVE_TYPES_TARGET="$PWD/🗑️generated/native-types/hub" CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 sh native-types-cargo.sh test -j1 --offline --locked --manifest-path '/Users/ueli/Documents/semio/✏️s/🔌️plugins/📑️tender/🗿️artifacts/tendering/📦️packages/🦀️rust/Cargo.toml' --quiet
```

From the workspace root:

```sh
node --test --experimental-strip-types '✏️s/🔌️plugins/📑️tender/🧪️tests/native-layout-original-fields.test.ts'
```
