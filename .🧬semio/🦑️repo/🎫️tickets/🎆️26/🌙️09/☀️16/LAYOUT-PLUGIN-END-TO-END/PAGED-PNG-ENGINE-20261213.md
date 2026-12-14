# Paged PNG engine admission

The common image decoder now accepts the existing owned PagedBytes PNG source, and Layout exposes a source-bound admission for PNG and PDF fidelity rendering. The source remains in its controlled retirement owner when admission is refused. This is an engine capability, not a mounted Store session.

PNG paged birth now costs 9 work units; the enclosing image admission costs 10. Palette and alpha use offsets into the decoder-owned immutable PNG source, with no palette allocation or initialization. Each indexed pixel charges five work units before reading its selected RGB and optional transparency byte. The owner fixture uses a 64-unit birth grant. The Layout neutral fixture adds a valid 5,000-byte ancillary PNG chunk to an existing image to exercise a 5,086-byte encoded source. Its Rust test attempts the real candidate admission with 64 units and compares the resulting PNG and PDF against the fidelity reference. Python standard-library zlib verified fixture chunk CRCs and decompression.

Changed engine files: pixels PNG decoder and its tests; pixels image decoder; Layout faithful-primitives and drawing-read; Layout fidelity Rust test and paged-png.json.

Validation: rustfmt --check parsed these Rust files but returned 1 for formatting differences. Cargo and the fixture tests were not run because the required dependency image is unavailable. The new palette representation retains no allocations. Existing decoded raster and row buffers still use contiguous Vec allocations and their capacity accounting remains outside this palette change. Decoded raster storage remains contiguous. Broker/session retirement and actual app source wiring remain separate prerequisites.

A Node standard-library zlib oracle independently matched the neutral indexed fixtures at bit depths 1, 2, 4 and 8. The PNG owner test now checks that four work units make no indexed pixel progress and five admit one pixel, then compares against the existing third-party png crate oracle. The owner test has not run.
