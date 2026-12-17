# dp1 coordinator guard check

At 06:23 UTC both `.cache/dp1/stage.json` base hashes matched current local bytes. The established snapshot verifier read coordinator snapshot `1797043018788-000000-g1-server` with unchanged inode/size/mtime and 19 cursors. The established bounded journal reader covered each of 19 captured heads from those cursors; every end matched head segment and byte offset. These are point-in-time heads and can advance.

For `🏛️ShellHost/🔎️command-bar/🔸️command/🟦️.tsx`, stage/local and snapshot all have SHA-256 `57b2ef92c422b7b9f2ebd454b29975903ead043d199a166cdbf2ef1b1fe986fc`; there was no later exact-path event through captured heads.

For sibling `🔶️scope/🟦️.tsx`, stage/local are `909aba8b51a2009ae4912c081c498e8ff40ed9b6533d56519094aef7ce0dd1a1`; snapshot was `0fd11398f80313122088a6ada4be065eefe7db81f29a185f242a19f08ea77378`. The tail contains a g1-m13 put to `909aba8b…` at HLC `1797048316235-000237-g1-m13` based on `0fd11398…`, followed by g1-server put back to `0fd11398…` at `1797049986524-000000-g1-server` based on `909aba8b…`. The latter blob was read and verified against its SHA-256 and 17,509-byte length. Relative to the later peer blob, the local guarded base removes `programHistoryKeyV1`, the committed example sequence computation and the `commitSequence` prop/dependency. This is a material peer-base discrepancy requiring preservation and reconciliation, not evidence that current local equals latest peer.

Scope and full bounded journal are in `🗑️generated/performance-dec10/dp1-peer-scope-0622.json` and `dp1-peer-journal-0622.json`. The reader also reports its built-in unrelated Rust prefixes; exact-path results above filter those out. No candidate or live source was applied or changed.
