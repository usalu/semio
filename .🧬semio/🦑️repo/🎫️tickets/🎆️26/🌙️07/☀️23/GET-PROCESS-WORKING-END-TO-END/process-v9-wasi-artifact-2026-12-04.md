# Process V9 WASI compilation

Recorded 2026-12-04 08:07 CET. Cargo reported that the optimized `wasm-prototype` profile finished in 90 minutes and 27 seconds.

The raw Process component is 296,334,950 bytes, SHA-256 `fa61e33c8f6ebd88d09929170cd28b65dd11c94acc8c903f176ab8b64c98fb5b`. Its eight-byte WebAssembly header is the component encoding. The file stayed stable during the streamed read. Its build-start marker precedes the output and names held source `sha256:d0bfa4313d4622d42e923e24167cdc79b2b633abcceb982faf16bed2ba31866f`. Fresh Cargo dependency metadata names the held source root and contains 2,803,018 bytes.

The follow-on Robotic build output file exists. The publish controller still needs to produce the paired identity receipt. Descriptor extraction, mounted Firefox and Chromium, and the cold test continue to depend on that receipt.

An independent shell-token parse of Cargo dependency metadata found 7,903 distinct normalized paths. 7,903 are present on the held checkout, 0 are in the live cache and 0 are generated output paths. The listing contains 0 external paths and zero live authored source paths. This verifies path custody recorded by Cargo. The publisher separately verifies held manifest hashes and bundle identity.

## Robotic built and published · 09:00 CET

The optimized Robotic component build finished in 48 minutes and 59 seconds. Its raw Wasm has the component header and contains 53,813,804 bytes, SHA-256 `f59e59064eb378def5098e99ad971c9535c85bd369e012d9eabfcf665cef5869`. The actual build-start marker names the same held source as Process. The independent parse verified all 4,303 distinct normalized Robotic dependency paths exist below that held root. Both raw component identities are recorded in `🗑️generated/full-d1204-wasi-mesh-v9-raw-pair-independent.json`.

The managed publisher completed the 12-file Robotic browser bundle. The Process publisher then took its 2,560 MB grant and started artifact materialization. Activation and the paired terminal identity are pending.
