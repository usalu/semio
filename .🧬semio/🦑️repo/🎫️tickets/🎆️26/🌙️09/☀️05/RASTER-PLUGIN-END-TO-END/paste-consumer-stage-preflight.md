# Paste Consumer Stage Preflight

The changed call in `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📋️clipboard/📌️paste/🦀️.rs` is compiled by package `semio-s-artifact-raster-raster-editor`: its manifest selects `✏️editor/🦀️.rs`, which declares `📋️clipboard/🦀️.rs`, which declares `📌️paste/🦀️.rs`. The editor manifest depends on the ingress and editor-commands crates. Its workspace is `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml`. The successful C2 metadata check selected only `semio-s-artifact-raster-raster-import-ingress`; it cannot typecheck this paste call site.

The existing `clipboard-png-text-candidate.ts` constructs the compatible four-file bundle and checks original hashes/unique anchors. Syntax-only in-memory run `20261213T200825138Z-25487-803x3f` succeeded, yielding candidate hashes:

- PNG decoder: `b74bc4137fef2c21d11e681b28437ce1671282ec9ff9262555ad1d839487c2bf`.
- Raster ingress including the text fixture: `5d45d9e0447dc61b9339163cc0667695850c517d6777b27e5f869d8820d95f49`.
- Raster localized notices: `47676a7ce590aba1db2c6ddeefdc2157551c93d155b399132eb3f21827462d09`.
- Paste call site: `79fd6fd8b81d55978fb4ada11570012581806e916b94db1a14eec3069dc2db02`.

For a short `🗑️generated/cp` stage, checked absolute destinations have 176, 246, 245 and 239 UTF-16 code units respectively; short `.s` atomic siblings have 172, 242, 241 and 235. Their UTF-8 full-path byte counts are 226, 324, 323 and 317; individual filesystem name components remain shorter than 256 bytes. Use the existing C2 short-sibling/base-hash/`repo land checkout` recipe for all four; do not copy source into a tracked ticket path. Stage preparation has not been run.

Once prepared and capacity is available, a focused product-consumer check is:

`repo stage cargo <ticket>/🗑️generated/cp --store=shared --configuration=prototype --capture=<ticket>/🗑️generated/cp-capture.json -- check --frozen --manifest-path ✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml -p semio-s-artifact-raster-raster-editor --lib`

Inspect capture exit, requested package and source-path identity, plus companion `.receipt.json`. Inputs in the receipt are indexed through `strings`; require actual non-null file hashes corresponding to all four candidate bytes before asserting a source-bound result. The previous successful C2 metadata receipt had zero unit input records and zero witnesses, so status zero alone is not such proof. If capture lacks these hashes, independently hash the actual retained overlay while it is under valid owner custody and do not claim a receipt-bound source identity without a supported witness. This check is not execution of clipboard, cancellation, UI localization, or APNG acceptance. No build, browser or stage mutation was run.
