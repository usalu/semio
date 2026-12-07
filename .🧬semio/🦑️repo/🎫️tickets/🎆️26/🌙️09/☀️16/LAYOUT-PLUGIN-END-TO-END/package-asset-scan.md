# Package Asset Scan

The export-sources asset boundary provides an incremental scan over a provider's original retained byte loan. `PackageAssetScan` binds the original operation and exact source projection, scans at most 256 bytes per original work action, and exposes a checked ZIP extent, SHA-256, and CRC32. Cancellation prevents further publication; `close` retires the fixed-size state. The provider must keep the original immutable source alive for ZIP replay and authenticate the document/link/blob mapping. The scan does not supply a real host blob provider or mount ZIP output.

The implementation adds only workspace edges to the repository hash and Layout export primitives packages. Neither has a reverse dependency on export-sources. The language-neutral fixture covers lengths 0, 5, 63, 64, 65 and 4097, including SHA block and scan chunk boundaries. Python's standard-library hashlib and zlib independently verified all six expected digests and CRCs. The Rust fixture exercises one-unit original work loans, denied funding, changed source, cancellation and close; it has not been compiled or run because the active workspace build must not be duplicated. `rustfmt --check` parsed both Rust files and reported formatting differences, as expected for the existing compact style; it is not a type check.

The existing export job does not yet obtain genuine linked bytes from the host or consume this scan. ZIP integration must separately check its own total archive limits, hold and replay the same source, and retire the scan on all outcomes.

## Bounded replay

`PackageAssetScan::replay_chunk` hands the future ZIP asset body writer at most 256 bytes from the same immutable owner and original operation as the completed CRC32 and SHA-256 scan. It validates source identity and requested offset first. The receiver writes inside that original work effect, uses the existing output grant, and returns a paid receipt before the caller can advance its offset. Cancellation, EOF, wrong sources and insufficient funding leave the output callback uncalled. The Rust fixture additionally exercises receiver-side budget denial. Python independently reconstructed all six chunk sequences and checked their final digests with hashlib and zlib. The full Rust test remains pending, as does wiring the genuine host provider and ZIP lifecycle.

## ZIP member handoff

`PackageAssetMember` brings together the original scan, authenticated bounded replay and existing output rope. It exposes the next ZIP write extent for rope admission, and polls the scan, local header, body and descriptor in separate work turns. The ZIP primitive independently verifies the written byte extent and CRC before issuing an entry. Its central-directory code seals the replayed entries against the original local records. The registered Package command still needs a genuine provider, stable deduplication and a retained archive-level owner for the returned entries and manifest mapping.

The new Rust fixture drives a 4,097-byte original, the three metadata entries, the content-addressed asset member and central directory under original grants. It checks the raw body, member name, CRC and total entry count and closes the output rope. Pinned rustfmt parsed the sources. The Rust fixture is still pending. Python verified the neutral replay fixtures and the ZIP primitive's independent four-member fixture.

The live Canvas Drop route stores an optional artifact reference and a render proxy. The browser FileReader paths found by audit are file-dialog and paste-image host paths. They do not authenticate the proxy on a Layout link as its original source. Selected links therefore still need a held repository or host blob identity with byte-range access under the export operation.

## Segmented source support

Package providers now lend retained owners through the framework's existing `ByteReadSource` contract. The scanner and writer borrow an existing contiguous range when available, or copy at most 256 source bytes into funded stack scratch. A short staged range fails before its scan cursor advances. The receipt includes scratch work even when the destination declines its output grant. Disk access remains in a host-side asynchronous producer, which must keep the original blob identity and verified retained pages. Layout still has no mounted Hub provider.

The Rust fixture adds successful segmented scan/replay and a missing final byte that must stop at offset 4,096. Pinned syntax and whitespace checks passed. The six independent hashlib/zlib replay fixtures passed. Actual Rust execution and durable host wiring remain pending.
