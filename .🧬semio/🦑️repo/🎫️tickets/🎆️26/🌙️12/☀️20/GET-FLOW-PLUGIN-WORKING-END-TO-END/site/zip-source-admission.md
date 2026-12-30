# ZIP source admission repair

The held cut `627d1d9be9a3` failed source admission because its ZIP parent declared absent directory and entry children. Its ZIP parent and the live parent have SHA-256 `93a1c83cbec2612c17e87ab806f964be1762051252202f81787fe4f7bc53f585`.

The exact enrolled g1-m21 versions were restored only after verifying the live importing and inflater owners against that peer. The directory child is also identical on g1-m20. The restored files are:

- `🧰️framework/🔨️modules/🗜️deflate/🎒️zip/📑️directory/🦀️.rs`: `f6082ae9ec0381785672048c98e664b8c83d5df4c86b97ff7a38eeb4e5902e38`.
- `🧰️framework/🔨️modules/🗜️deflate/🎒️zip/🚰️entry/🦀️.rs`: `42586586e4c738e3e012e57613c9356ee9a92a991eb094cb576dc8ff60a5b803`.
- `🧰️framework/🔨️modules/🗜️deflate/🎒️zip/📑️directory/🔎️range/🦀️.rs`: `00191cd4f1bbcb6c45a7e1f2a34e36da699a9448ba44a7ed78d96b112d2ec00f`.

The parent, deflate root, inflate state and inflater all matched g1-m21 exactly before installation. g1-m20 has a different entry with funded-history methods and different inflater and state owners; those additions were not mixed into the current g1-m21-matching closure. The first source-reader run found the missing transitive range child and that exact same-peer child was subsequently installed after verifying its directory parent.

Validation: the actual `readRustSourceClosureV1` owner read the deflate crate root successfully with 14 files, including all three restored children, under both normalized WASIP2 (`wasm32`, `wasi`, `p2`, wasm family, 32-bit) and browser wasm (`wasm32`, `unknown`, wasm family, 32-bit) cfgs, run `20261228T111554156Z-97559-spl9rt`. This checks source module resolution, not Rust type checking or actual compilation; the release owner must verify the fresh cut. No frozen snapshot or compiler cache was modified.


## Funded history API drift

The later cut `28411fdced35` captured the g1-m20-style entry SHA `93b7954d0ff174754019ea53d798f378e0d81c915ebc412f9f0aa30347d06df6` without its funded inflater/state API. Scanning 15,097 Rust files found a current real ZIP test calling this API, so rolling back the entry alone would remove authored behavior. Fresh g1-m20 and g1-m21 mesh reads did not return during this repair.

The live inflater now quotes the existing exact retained-history reservation and one work unit. It checks the original grant and work before allocation, rejects an occupied original marker, charges the original work receipt, and records the real allocation extent including an allocation failure. It calls the existing retained reservation instead of creating another buffer. The state owner exports the typed work/allocation failure. The original ZIP entry was retained. At inspection the state SHA was `fefa03e47299c81d39df1530e782df70d78d98eab93654ad77320d5fcd8248f7` and inflater SHA `bb7f1455619b84959c75bcf89bbde71f7a6381e87a083b8098edf63940187ed1`.

The authentic source reader resolved the complete deflate root for WASIP2 and browser cfgs (20261228T135139041Z-41367-kbmjjd); this is not Rust type checking. The independent SQLite-backed neutral funding fixture passed five grant combinations (20261228T135217286Z-43005-04q1lf), and the existing actual ZIP test `deflated_zip_history_reservation_uses_original_funding_marker` specifies marker behavior. That Rust test and the new implementation were not executed here; the release owner must verify the compiler and actual effect behavior.
