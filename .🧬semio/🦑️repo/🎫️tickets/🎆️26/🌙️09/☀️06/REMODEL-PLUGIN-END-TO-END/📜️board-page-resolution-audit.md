# Board page resolution mismatch

Both live source and `/Users/ueli/.l/3f08/c/1aab29ee62af` export `BoardPageResolution` through scene-plane and scene, but the board source defines no such type. It also lacks `page_resolution` and `browse` fields, which live Trinity and Puzzle producers already use; the TypeScript board host consumes `pageResolution`. Removing the exports or adding only a placeholder type would leave known consumer failures and break pagination. A safe correction requires completing the actual board payload contract and its wire, defaults, and consumers, beyond the requested narrow stale-re-export repair. No source was changed and no build was started.

## Live reconciliation

A concurrent author restored the Rust BoardPageResolution owner, browse and page_resolution fields, serialization and value conversion. TypeScript now declares the same fields. The typed catalog lacked `generation: u32` and `selectionAction: ?text`; these were added to match the current owner. A language-neutral fixture independently checked with Ajv exercises valid values, missing generation and u32 bounds; the focused contract check passed 1 test / 12 assertions after reproducing the missing-field failure. Puzzle constructor omissions are being handled independently. Frozen native 471 remains on its earlier source; no Cargo build was started here.
