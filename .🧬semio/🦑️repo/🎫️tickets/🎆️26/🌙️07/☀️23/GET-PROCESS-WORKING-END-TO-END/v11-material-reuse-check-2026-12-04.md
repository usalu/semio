# V11 Material Reuse Check

Compared the passing V10 Concrete and Metal dependency receipts with the closed V11 source manifest. The V11 manifest SHA-256 matches the independently passing Wood dependency proof. Each V10 material receipt binds its own raw WASM and dep-info SHA-256 to the V10 source generation.

Both V10 artifacts include the following authored inputs whose content changed in V11.

- `🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/🎟️context/📦️return/🦀️.rs`
- `🧰️framework/🔨️modules/🧵️job/⏱️context/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/⌨️command-ingress-turn/🦀️.rs`

All 4,305 authored dependency paths of each material were present in V11. Three SHA-256 values differ for each. The old Concrete and Metal artifacts cannot establish V11 acceptance. The V11 build remains the source of the required material bytes and receipts.
