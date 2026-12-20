# WFC3D Preview Restoration

Browser run 20261220T211520670Z-96143-j90rn7 produced E0063 in the WFC3D preview decoder. Current source had reverted to the older short wire and literal. Restored strict decoding of all six frame metadata fields and resolved each live delta through its run-specific fold. Restored the existing revision-chained instance lane, editor lane propagation and the viewer-compatible three-argument renderer.

Four test-only old literals were corrected; the codec round trip now carries non-default delta metadata. Two existing native tests of chained lane projection and whole-run merge were restored. An independent SQLite fold over the language-neutral fixture plus production source-contract checks passed (20261220T221454154Z-47885-nzyokp); it does not execute Rust. Scoped limits reports zero over and warns WFC3D host tests are at 3860/4000 active lines and 243194/262144 bytes. No native build was started.
