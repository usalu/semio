# Channel version 28 source audit

The canonical `🧑‍💻dev/🔖️channel-version/📌️pin/🔣️.json` declares 28. TypeScript `🧾️app-channel/🔢️request-sequence/🟦️.ts` declares `APP_CHANNEL_VERSION = 28`, and Rust `📡️spr/🧵️channel/🦀️.rs` declares `CHANNEL_VERSION: u32 = 28`. Both execution protocol constructors in `🔌️plugin/🛂️describe/🦀️.rs` reference that Rust constant. An existing Rust fixture law reads the canonical pin and compares the wire constant. No separate numeric version literal was found in the channel-owned JSON or WIT sources.

A lightweight textual scan of direct relative imports in 28 production TypeScript files in the channel-version, describe and SPR channel owners found no missing local files (`20261227T011020941Z-89792-4yxl4k`). This is not a full parser-backed graph or binary freshness proof. No source was changed and no build was started.
