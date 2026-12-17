# Single-pass source locations for sparse XLSX paste

The staged forward Store scanner locates multiple row-major destinations in one pass over the original worksheet. It reports the existing cell’s original path, a vacant cell’s physical gap within an existing row, or a vacant row’s physical gap within sheetData. It keeps one qualified XML event ahead and uses the existing insertion probe to place edits around foreign siblings. Several vacant coordinates can share a physical gap. The source preserves Strict and Transitional namespace resolution and implicit worksheet coordinates.

The Store wrapper binds the exact original root and sheetData reference and source issuer. Each paid action advances one scan unit or settles one location. The containing writer receives a location only on a fresh serialized action, acknowledges it after use, and seals the scan only after it verifies the source route and remaining order. An earlier result may drive private work before sealing. Final worksheet publication must wait for the seal.

## Verification

Run `20261213T132414698Z-21747-7h7z0e` passed six tests. SQLite independently reproduced all twelve physical sites in the language-neutral fixture. The tests mounted the current native worksheet cursor and insertion probe. They covered two worksheet namespace editions, foreign children before, between and after XLSX children, implicit occupied cells, vacant cells and rows, an incorrect sheetData path, and malformed coordinate order late in the scan. The Store fixture modeled effects and replies while checking exact source, issuer, action, coordinate, acknowledgement and underfunding behavior.

The full-width fixture located 16,384 targets. After the initial native parse found the occupied last cell, each remaining target settled in one scanner turn while reusing that lookahead. This verifies linear query growth for the scanner. It excludes XML authoring, worksheet cloning, native Store scheduling, retirement and editor processing.

## Remaining integration

The containing owner must authenticate each destination against the dense mutation ordinal, join the settled gap to the exact original parent and scalar author, and feed the authored node into the sparse merge. It must account for private row and cell index shifts after insertion while other actions still refer to original physical paths. The current patch remains in the ticket. Native linkage and the registered paste, cancellation, undo and archive tests remain open. [Sparse merge evidence](store-array-sparse-insert-dec13.md) · [Reproducer](🗑️generated/store-array-sparse-site/verify.py)
