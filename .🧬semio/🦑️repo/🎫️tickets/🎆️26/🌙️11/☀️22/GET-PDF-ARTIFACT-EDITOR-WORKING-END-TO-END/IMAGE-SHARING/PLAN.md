# 🧱️ Shared PDF image samples

`image-sharing.patch` (17 files) changes `PdfImageBody::Samples { packed: Vec<u8> }` to `PdfSampleBytes`. It passes `git apply --check`. **Nothing was compiled or run**: every type claim below comes from reading code.

`B` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base`, `M` = `B/🧬️schema/📸️snapshot/📐️model`.

## Building block
`PdfSampleBytes(ArcLease<Vec<u8>>)`, in `M/🖼️xobjects/🧱️sample-bytes/🦀️.rs`, composed from existing parts:

| Candidate | Verdict |
|---|---|
| `ArcLease<T>` / `ArcLeaseRetirement<T>` (`♻️retirement/🔗️arc-custody`) | **Used.** Arc lease with exact last-holder retirement. |
| `RetainedAlias` + `RetainedAliasCursor<T>` (as `OrderedMap` does) | **Used.** A retained clone is one alias turn, no cursor written by hand. |
| `SharedUtf8` | Template only. It is `str`-specific and has about 270 lines of own cursor. |
| `SealedShared<T>` | Rejected: no plain `Clone` (only `try_duplicate` with an effect), no mutable access. |
| `PagedBytes` | Rejected: not contiguous. |

No framework change, crate or `Cargo.toml` change. `semio-s-artifact-stdio-pdf-model-graphics` already depends on `pack`, `semio-framework-value` and `semio-framework-pack-json`.

## Why there is no with-module (verified in the derive sources)
- `NativeReceive` treats any `with` path ending in `value::bytes` as native octets and writes a `NativeOctets` (a `repr(transparent)` `Vec<u8>`) at the field's **offset**. With a different field type this is memory-unsafe. Any other `with` path is refused.
- `CanonicalJsonTree` accepts only `pack::value::bytes` or `semio_framework_value::bytes` as a custom serializer.
- So the field carries **no attribute**, and the type implements the traits, forwarding to `pack::value::bytes`.

## Traits
| Derive on the enum | What the field type provides |
|---|---|
| `Clone`, `Debug`, `PartialEq`, `Eq` | derived / forwarded to the slice; `eq` short-cuts on a shared allocation |
| `ToValue` | `bytes::to_value`, `bytes::to_value_controlled` |
| `FromValue` | `bytes::from_value`, `from_value_controlled` (also charges the Arc header), `edit_value_at_path` through `DslValue` as before |
| `CanonicalJsonTree` | `ArtifactCanonicalJsonTree` via `ArtifactCanonicalOctets` (`AsRef<[u8]>`) |
| `NativeReceive` | `NativeMappedReceiver<I, NativeOctets, Self>`, the same base64 wire |
| `RetireOwned` | implemented by forwarding to `ArcLease`. The derive **ignores** `retire_with`: that attribute only fed `FromValue::retire_decoded`, whose default (drop) is now used. |
| `RetainedClone` | `RetainedAlias` + `RetainedAliasCursor` |

## Retirement accounting
- **One holder:** cold quote = Arc allocation (`shared_retirement_allocation_bytes::<Vec<u8>>`) + vector capacity. The stepped cursor releases the header, then retires the `Vec<u8>` as a child.
- **Several holders:** cold quote `Some(0)`; the cursor drops its lease and reports 0 released bytes. The last holder pays everything.
- The step *demand* still asks for header-sized release authority while other holders exist, as `ArcLease` does everywhere.

## Files
| Area | File | Change |
|---|---|---|
| model | `M/🖼️xobjects/🧱️sample-bytes/🦀️.rs` | new type |
| model | `M/🖼️xobjects/🦀️.rs` | module wiring, field type, `packed` constructor `.into()` |
| model | `M/🖋️content-operators/📦️packages/🦀️rust/🦀️.rs` | re-export |
| model | `M/🦀️.rs` | re-export |
| import/export | `B/🔨️modules/🖋️content/🦀️.rs` | two `.into()`, inline write uses `to_vec()` |
| import | `B/🔨️modules/🖼️images/🦀️.rs` | two `.into()`, one in the in-file test |
| import | `B/🔨️modules/🖼️images/🎞️controlled/🦀️.rs` | `.into()` |
| page editor | `B/✏️editor/🖼️page/🖱️object-edits/🦀️.rs` | two `.into()` |
| page editor | `B/✏️editor/🖼️page/🧽️redaction/🦀️.rs` | `.into()` |
| page editor | `B/✏️editor/📄️document/🖼️image-authoring/🦀️.rs` | two `.into()` |
| sqlite | `B/🚪️io/🪶️sqlite/📸️snapshot/🖋️content/🦀️.rs` | read `.into()` |
| sqlite | `B/🚪️io/🪶️sqlite/📸️snapshot/🖼️resource/🦀️.rs` | read `.into()` |
| tests | `B/🚪️io/📤️export/🧪️tests/🔬️unit/🦀️.rs`, `B/✏️editor/🖼️page/🧪️tests/🔬️unit/🦀️.rs`, `…/🧊️paint-cache/🦀️.rs` | `.into()` |
| tests | `B/🔨️modules/🖼️images/🧪️tests/🔬️unit/🦀️.rs` | two new tests (testkit crate, which has the lopdf oracle) |
| tests | `…/🧪️tests/🔬️unit/🧫️fixtures/🧱️sample-sharing/🔣️.json` | new language-agnostic fixture |

## Unchanged readers (compile through `Deref<Target=[u8]>`)
| Reader | Signature relied on |
|---|---|
| `content-operators`, `xobjects::packed_samples`, redaction `samples`, sampled-alpha `strided` | `PdfPackedSamples::new(packed: &'a [u8], …)` |
| `images` lowering | `stream_bytes(bytes: &[u8])` |
| sqlite writers | `Cell::Blob(&'a [u8])` |
| `💾️native-save/🧬️graph.rs`, `🔏️proof.rs` | slice `len`, range indexing |
| `📏️layout` PDF interchange (outside the pdf folder) | slice `len`, `chunks_exact`, indexing |
| redaction test | slice `iter` |

The JSON, TypeScript, GraphQL and proto schemas are untouched and the wire values are identical.

## Open doubts (all unverified)
1. Compilation and tests.
2. Native receiving: `from_native` allocates the Arc header (about 40 bytes) outside any grant, and the mapped receiver adds one turn and one depth level. Allocation-observer or exact-grant laws over PDF receiving could fail. A fully funded version needs a hand-written receiver using `admit_shared_allocation`.
3. Laws asserting exact byte counts may move: cold retirement +header per inline body, retained clone of an image no longer copies pixels.
4. Copy-on-write through `deref_mut` allocates outside any grant. No production code edits samples in place today (found by search).
5. `M/🖼️xobjects/🦀️.rs` is registered as a Rust schema leaf; it now says `PdfSampleBytes` instead of `Vec<u8>`. I found no consumer that parses the Rust types, but did not rule it out.
6. The new tests do not drive controlled decoding, native receiving or retained-clone cursors.

## Not done
No **recorded** export bytes or digest: producing one needs a compiled exporter. The test checks the exported sample stream against the fixture with lopdf and that export is deterministic across a clone; the Pack value and JSON are checked against values independent of the new type. Byte identity of the whole file rests on the unchanged `&[u8]` input of `stream_bytes`. To close this, export the fixture images on the unpatched tree and add the digest to the fixture.

## Review and order of application (added by the session that owns the change)

- Reviewed by reading: the type composes `ArcLease` and `RetainedAliasCursor`, and the field attribute must go, as described above. Not compiled.
- Before and after comparison: `natural_file_route_exports_images_to_the_recorded_bytes` (natural-route tests) with fixture `🖼️image-export-bytes`. The fixture's `file` values are `null`, so the first run fails on purpose and prints the files written by the sources **before** this change. Record them, run again, then apply the patch. The recorded values must not be edited afterwards.
- Controlled decoding and native receiving of the new type are covered by the existing import tests (`component::controlled`, route tests), retained clone by the registered-edit tests. All of them must run after applying.
- Wait for the parent session's explicit go. Regenerate the patch if `git apply --check` fails.
