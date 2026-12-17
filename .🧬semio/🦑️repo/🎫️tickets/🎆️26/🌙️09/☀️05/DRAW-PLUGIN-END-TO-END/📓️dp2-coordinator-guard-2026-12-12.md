# dp2 coordinator guard check

The `.cache/dp2/stage.json` bases match current local bytes and coordinator snapshot `1797043018788-000000-g1-server`:

- `🏛️ShellHost/🔎️command-bar/🟦️.tsx`: `724bebc6a53d1e9000e276d9042f2fd8ca0f36b69ae902d961d34cbe1a9ab133`, 2,713 snapshot bytes.
- `🏛️ShellHost/🔎️command-bar/🔸️command/🟦️.tsx`: `57b2ef92c422b7b9f2ebd454b29975903ead043d199a166cdbf2ef1b1fe986fc`, 15,561 snapshot bytes.

The established verifier checked unchanged snapshot inode, size and mtime while reading its 19 checkpoints. The bounded exact-path journal scan reached all 19 captured heads at 06:24 UTC and found no subsequent put or delete for either path. No differing peer body for these paths was found to preserve. Full scope and journal are `🗑️generated/performance-dec10/dp2-peer-scope-0624.json` and `dp2-peer-journal-0624.json`; the reader also includes built-in unrelated Rust prefixes, filtered from this conclusion. Heads may advance after capture.

The dp2 guard does not touch the disputed `🔶️scope/🟦️.tsx`; its peer and local discrepancy is recorded separately in `📓️dp1-coordinator-guard-2026-12-12.md`. No live or staged source was applied or changed by this audit.
