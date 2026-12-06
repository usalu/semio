# Fleet Stream Source Envelope

The maintained strict physical source audit ran without compiling against the previously resolved 382-unit Windows MSVC x64, Linux ARM64 musl, and macOS ARM64 graphs, their per-unit compiler cfg and generated output maps in `🗑️generated/nx-emission-envelope`. Current root lock SHA-256 `ada0ca3b8326998a9a646571093c3ba37497b4c1f139530620e423e9eaeb0178` matches the graph baseline. This is a live-source preflight, not a sealed-source or target compilation proof.

| CLI library | Files / 192 | Bytes / 3,145,728 | Active lines / 18,500 | Result |
| --- | ---: | ---: | ---: | --- |
| Windows MSVC | 194 | 2,901,237 | 18,537 | fail: files and lines |
| Linux musl | 192 | 2,892,994 | 18,304 | pass |
| macOS | 192 | 2,892,880 | 18,425 | pass |

Against the previous extracted Windows baseline (191 files, 2,871,694 bytes, 18,411 active lines), three newly traversed physical files are stream Rust (7,244 bytes, 122 active lines), session JSON (1,771 bytes), and checkout schema JSON (20,329 bytes). Other concurrent changes account for the remainder of the observed delta. Linux and macOS now have no file headroom. Raw strict receipts remain in `🗑️generated/nx-emission-envelope/{windows,linux,macos}-fleet-stream-audit.json`. Results precede the planned extraction of the stream actor to its own crate.

## After extraction

Fresh offline locked Cargo unit graphs and per-unit compiler cfg were derived without compilation after the fleet-output crate extraction. All 383 selected first-party source envelopes pass on each target, with no missing generated files. The root lock digest was checked before and after each run: `911487e7999f2750fad48570d66e7c096954325135103d698ef7b85be9bd625b`. Graph sizes are 435 units Windows and 438 each Linux and macOS.

| CLI library | Files / 192 | Bytes / 3,145,728 | Active lines / 18,500 |
| --- | ---: | ---: | ---: |
| Windows MSVC | 191 | 2,871,790 | 18,412 |
| Linux musl | 189 | 2,863,547 | 18,179 |
| macOS | 189 | 2,863,433 | 18,300 |

The extracted `semio-framework-repo-fleet-output` library contains the three stream Rust/session/checkout-schema inputs: Windows observed 3 files, 29,426 bytes, 123 active lines against 32 files, 262,144 bytes and 4,000 lines. Fresh graphs, cfg, audited physical receipts and stderr are in `🗑️generated/fleet-stream-envelope-extracted`. This is source-envelope admission only, not Windows execution or compilation.
