# BIM Browser Wasm Size

The served prototype module tied to source cut `62431105116a` publishes a 212,981,199-byte component and a 212,893,919-byte primary transpiled core. The component SHA-256 is `98b1785887ec584e111d2c0371552b0358eec1cbb49fb4c85aeaf7865f6ff82b`. This is the component verified by the browser acceptance runner.

Streaming section inspection in `20261210T015326217Z-65856-1pehki` verified both binary headers and all section bounds. The primary core contains 195,450,514 bytes of code (91.81% of file bytes) and 15,804,855 bytes of data. Its only custom section is 92 bytes of producer metadata. Both adapter cores total 1,689 bytes. Stripping the existing custom metadata would have negligible effect.

A second bounded scan in `20261210T015340650Z-69780-9x1ck8` verified the full code section contains 590,025 bodies.

| Body bytes | Count | Body bytes total |
| --- | ---: | ---: |
| Below 128 | 321,632 | 14,838,425 |
| 128 to 1,023 | 228,090 | 84,069,069 |
| 1,024 to 8,191 | 39,717 | 85,028,362 |
| 8,192 to 65,535 | 575 | 8,886,179 |
| At least 65,536 | 11 | 1,769,880 |

A function-size outlier carve alone cannot account for most bytes. For future measurements, use an admitted, isolated linker map or bounded per-crate code-size samples before changing domain boundaries. Compare emitted code bytes, component link peak, browser compile peak, and the same nine behavior scenarios. The stripped artifact does not map bodies to Rust crates, and binary size is not a measurement of Chromium or compiler memory.
