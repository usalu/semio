# Paid Layout marker frontier

The existing checked Tender Layout reader now uses `LayoutMarkerState` for the same unpriced and simplified marker scan. It reuses the already-public `LayoutOriginalFieldSource` source projection, checks exact marker field/value shape and expected presence, and persists both the field index and a pending matching-field frontier. `birth_bytes()` and `birth_work()` quote fixed state storage and its initial identity/count projection. `next_work()` quotes one unit at a terminal/empty frontier or two for an indexed projection. `advance_paid` invokes the caller's charge callback before the source identity/count and before each question-ID or matching-field projection, returning the actual charged work; the caller must settle its charge receipt even if the callback refuses after previous work. `advance` is the synchronous, infallible-charge façade over that same state machine.

The immutable source owner and its authority remain the caller's responsibility; identity checks alone do not establish custody. The source trait now has a default narrow `question_id` projection. The serde JSON projection overrides it, so unrelated fields do not require inspecting the complete marker value. The checked reader retains a single marker scan per marker, with no story-index construction, no 1,024-item limit, and no parallel small/large paths. The phase proves marker shape and required presence only; it does not validate the rest of the Layout or mount a PDF action.

The complete standalone Tender crate passed 44/44 tests using the pinned native fallback, single job, offline and locked. Tests cover the existing nine language-neutral marker vectors, short grants, Work refusal before source access, retry after a matching ID, changed-source stickiness, cancellation, and a field lane above 1,024 entries. The independent Ajv schema checker passed the same nine shared vectors. `repo limits` reported nothing near or over for touched Rust files. The warm Hub target was released.

From the ticket root:

```sh
NATIVE_TYPES_TARGET="$PWD/🗑️generated/native-types/hub" CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 sh native-types-cargo.sh test -j1 --offline --locked --manifest-path '/Users/ueli/Documents/semio/✏️s/🔌️plugins/📑️tender/🗿️artifacts/tendering/📦️packages/🦀️rust/Cargo.toml' --quiet
```

From the workspace root:

```sh
node '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️28/TENDER-ARTIFACT-EDITORS/check-tender-layout-markers.mjs'
```
