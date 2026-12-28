# Neutral BRep carrier

Moved the SBRP version 1 encoder, bounded header/parser, metadata types and archive limits into the stdio Semio BRep schema crate. Block maps carrier refusals to its admission errors and retains its separate inline size limit and claim capture. The shared schema documents the wire layout and has a fixed Unicode byte fixture, consumed by a Block test through serde_json. The BRep schema receiving reexport was duplicated; the duplicate was removed and Block enables the corresponding schema feature.

The repository test-file dry-run did not return after more than 70 seconds and was cancelled; blocker g1-m16-1176 records this. Compilation, tests and release remain unverified. No CAD producer was added: the authoritative native Pack route and its publication must be verified before wiring it to the carrier.

## Direct codec verification and CAD producer seam

The ticket probe compiles the actual shared carrier source with rustc and checks the Unicode fixture, round-trip and refusal cases. Python standard-library struct independently assembles and matches the fixture. The harness stubs the unrelated retirement macro; it does not verify crate integration or release.

CAD owns typed SemioBrepSnapshot children in CadSnapshot.breps and reads them using ChildContentView::typed_read. The existing SaveCurrent plan exports an entire pane through a newly constructed kernel; SaveSelected exports spatial JSON. CadIntoBrep also rebuilds world-space geometry, scopes identifiers and declares a lossy conversion. None is an exact native child Pack file producer. An actual .sbrep command needs a selection that resolves to exactly one authorized BRep child, explicit handling or refusal of object placement, a cancellable bounded encoder and issued download. Wiring the existing geometry export to the carrier would misrepresent its fidelity.

## Streaming prefix

The shared carrier now exposes a validated bounded prefix encoder so a future retained producer can stream native Pack pages without reassembling the carrier. Its full encoder uses the same prefix; the rustc and independent struct fixture probe passes for both. The CAD action itself remains unfinished: native snapshot-to-Pack and bounded base64 output ownership and cancellation must be connected. Blocker g1-m16-1177 records this.
