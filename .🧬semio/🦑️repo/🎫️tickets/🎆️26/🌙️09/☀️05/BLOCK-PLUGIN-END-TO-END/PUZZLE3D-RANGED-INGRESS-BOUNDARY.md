# Puzzle3D ranged catalog ingress boundary

The live file entry is `import_snapshot` in Puzzle3D document commands; `kit:in` is `Puzzle3dPlayApp::import_media`. Both decode the complete archive with `decode_catalog_bundle`, which expands mesh data into inline URLs and is limited by the existing inline mesh budget. The registered `OriginalCatalogLoan` and `RangedCatalog` are not called from either live entry.

The ranged reader stages byte-tree pages behind `StagedPages`, then yields a manifest with canonical `semio-blob:` references. Puzzle3D's `catalog_import_operations` accepts that manifest, and its artifact byte-root collector recognizes those references. This establishes the two sides of the boundary, but does not establish page ownership: the only `StagedPages` implementations found are test sinks. Publishing the manifest without a production page holder and an atomic custody transfer would install unresolved roots. Cancellation and failed mutation preparation must roll back staged pages.

The next actual adoption requires a retained raw-media job attached to the picker/media path, funding the reader and page writes each turn, and a production page holder transferred with the catalog edit. Verify a stored GLB larger than 750,000 bytes by resolving its root to exactly the source bytes after publication, then exercise undo, cancellation, invalid input and failed publication. The existing native/browser reader proofs do not prove this live path. The current task owns Puzzle3D sources only; the required storage/publication capability crosses the framework boundary.

Repository project discovery was unavailable because the sealed graph partition is missing; blocker g1-m16-1195. The missing publication bridge is blocker g1-m16-1196.

## Host-staged handoff

The `importSnapshot` command advertises hidden optional `fileCatalog` with its single allowed value `manifest`, and hidden text `fileCatalogAssets`. For a `.puzzle-catalog.zip` the host supplies the original manifest JSON as `payload`, the marker, and a JSON object mapping canonical decimal representation ordinals to staged canonical `semio-blob:` references. Puzzle3D requires exact ordinal bindings and rejects missing, unused, duplicate or malformed mappings and original blob URLs before preparing the catalog mutation. The ordinary archive/data-URL path remains unchanged. Current and history byte-root queries enumerate these catalog references.

`ImportStaging` assembles multiple chunks, carrying the two extra arguments and requiring them to match on every chunk. The original manifest is capped at 256 KiB and at most 32 representations are admitted. Focused Cargo tests await repository capacity (blocker g1-m16-1198); no live host proof is claimed yet.

The ticket verifier `🐍️verify-puzzle3d-host-staged.py` compiled and ran the actual Puzzle3D resolver and actual framework JSON parser against its cached dependencies, exercising signed zero, valid root substitution and malformed, duplicate, missing, unused and forged mappings. Its independent Python ZIP and GLB oracle also passed. The added full editor action/undo test is pending Cargo admission; the verifier does not claim that editor or browser handoff ran.
