# BIM Sheet outline, cropped Arrange and IFC stair checkpoint

## Release state at 11:00 UTC

- Approved r09 `20270101T045909792Z-88579-e77rvy` is live. It advanced from workspace 12 to 13 of 254 and was waiting for capacity at the bitmap Rust bridge. JCO `20270101T082219210Z-97944-yslj7k` and isolated native frame `20270101T092317487Z-20990-ghna7v` are live and waiting on host capacity.
- The corrected 110-path review is `9b1f5bbd5b0c32e7c70e5a073ecca0784f178f1278fbbf1cc3ca2c632ea4af69`. Run `20270101T105549486Z-34952-pi299a` checked frozen input preimages, inherited review entries and staged objects. The previous wait-only watcher was replaced. Its successor `20270101T105903913Z-38896-jiv6v3` is live and waiting for approved r09, with launcher pin `83c815141b0f9e519b069e97b3c83c39a4ac883edc4982632cf48b599db4989a`. Actual inspector `20270101T105903913Z-38895-nja3p4` reports `waiting-parent` for the expected input receipt.
- There is no final source, native build or sealed package receipt in the release ticket. The Pages checkout is clean and its release descriptor remains `4064e1a5e144c07498fbaa7794eed5c209fbae519c459a2f0e556d3738a1d17a`. The rehearsal used a disposable destination. Production installation uses [the guarded Pages promotion](bim-pages-promotion.ts) once the sealed candidate, automated acceptance, and completed visual verdict are available.
- Fleet status identified g1-m08 as free. Its readiness record was 354 minutes old and its disk had about 12.9 GB free. No ready replacement builder was verified. The local scheduler named crowded active swap as the current admission reason. Official bounded cache planning `20270101T105947763Z-39908-k304r4` found no eligible stale Cargo targets on its initial check and was cancelled while waiting for capacity for the rest of the dry run.

## Product and verification work

- [Sheet selection outline](bim-sheet-selection-outline-1056.md) publishes exact accessible viewport selection through the normal Canvas scene. [Independent route audit](bim-sheet-selection-outline-audit.md) traced live selected IDs, viewport granularity, serialization, renderer, paging and retained cache invalidation. The cold index still sorts and looks up every viewport synchronously. A bounded successor is being explored independently. Native compilation and actual viewport keyboard selection still require the sealed build.
- [Cropped Arrange browser scope](bim-sheet-cropped-arrange-scope.md) asserts exact selection, outward scale-handle pixels, a trusted held pointer, stable paper framing, a changed held raster region and persistence from 1:100 to 1:125 after reopen. Its fixture and synthetic oracles passed. The English and German mounted runs are pending and this scope remains outside the production release gate.
- [IFC stepped stair decoder](bim-ifc-rectangular-body-prerequisite-1055.md) is staged independently. The current reviewed importer remains selected. Independent IfcOpenShell confirmed the positive fixture and reject cases. The new quarter-turn consumer is a separate draft awaiting final review, native compilation and a mounted test.
- [Pane document query ownership](bim-pane-document-query-turn.md) captures actual query turns and proves the close fence waits, rejects a changed binding and fails safely on cancellation. The disabled 268-path successor review is `2902cb49025dd9f28efa06d332398191811a8aae21b6b301be16ccdd3c97bd3e`. Production provider activation still needs the actual native terminal path, roster and complete census.

## Recorded checks

- `20270101T105821188Z-37938-d3nps1` passed 428 tests across 98 files with 4,681 assertions.
- `20270101T110027395Z-40584-gse9kj` passed 34 focused tests with 308 assertions after repinning.
- `20270101T105742812Z-36992-y6z7m1` refused altered evidence and interrupted synthetic publication, then verified explicit recovery and all ten staged Pages entries.
- `20270101T110027395Z-40583-f64hq1` confirmed live run identities and release descriptor bytes.
