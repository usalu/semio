# Frozen table source recovery

The active WGPU table-model and retained tree core both matched the caller bytes on g1-m11 and g1-m16. The four frozen-column and frozen-column-origin Rust source/test files were recovered from g1-m11 after g1-m16 and other matching peers confirmed absence; the SHA-256 receipts were checked and targets created exclusively. The same rule recovered the frozen-row-clip source/test and the three referenced TSV fixtures.

Production and test source closures of `semio-ui-wgpu-layout` and `semio-ui-retained-tree-tree` passed under normalized WASI cfg after recovery. Test closures contain 15 and 24 total inputs respectively. This is source closure verification, not Rust compilation or behavioral validation. The recovery command and exact file digests are recorded in the associated repo run output; no existing source or lock was modified.

## Table pointer event owner

Recovered `table-pointer-route.rs`, `table-pointer.rs`, `table-pointer-test.rs` and `table-pointer.tsv` from g1-m11 under the matching live event parent SHA-256 `e1de1700e1e4aa2f70b4b1bca8056a4a85ab7fa59b1507bc200643fd177bc9d0`. Matching-parent peers g1-m16 and g1-m17 reported the files absent. The verified source digests are recorded in repo run `20261227T081031175Z-5580-ajw100`. The `semio-ui-wgpu-events` normalized WASI production census and test source closure both pass; the test closure has 16 inputs. No Rust compilation was run for this recovery.

## Independent table-pointer fixture oracle

`table-pointer-sqlite-oracle.ts` reads the exact recovered TSV and the public 192-pixel track-width contract. An independent SQLite recursive interval join reproduced all 11 fixture rows: ltr-first, ltr-second, ltr-third, ltr-actions, ltr-before, rtl-first, rtl-second, rtl-actions, edge, ltr-boundary and rtl-boundary. It also rejected a NaN bound as SQLite NULL and a zero-width row. Repo run `20261227T083644837Z-15928-e2vgs4` passed. This validates the fixture’s finite geometry mapping independently; it does not execute Rust or establish renderer hit testing, row action routing, frozen-band behavior, or UI integration.

## Static cross-crate API audit (27 December)

No concrete symbol or type mismatch was established in the restored table owners. The WGPU layout facade publicly mounts `table` and reexports `column_frame`; retained text paint passes the expected seven geometry, index, and direction arguments. The retained tree mounts its frozen column and row clip helpers within their parent module. Events mounts its pointer route and geometry owners as siblings, and their `pub(super)` router methods and types are visible to pointer dispatch and overlay siblings.

The pointer route calls `document_table` and `document_table_row`, both public and explicitly reexported by mounted layout; events and mounted layout both import `UiTree` through the same retained-tree facade and `NodeId` from the same arena package. The tree methods used by the route are public. Contract `TableBandAxis` and table properties are exported and their parameter and field types match the route calls. This is a focused source-level audit, not a Rust typecheck or runtime verification. No production source was changed for this audit.
