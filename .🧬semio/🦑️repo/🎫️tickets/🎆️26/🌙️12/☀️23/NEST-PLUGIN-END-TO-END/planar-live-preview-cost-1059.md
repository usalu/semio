# Planar live preview and turn cost

An active rotation now transforms the retained grabbed rows against borrowed inventory. This removes the per-pointer-update copy of the complete snapshot and includes solver-only rows. Rotation retains fingerprints for the selected stock kinds. A drag retains its candidate destination fingerprints, but compares each touched stock kind once per update and looks it up in sorted order. Source part geometry is checked once per drag update.

Canvas paint and sheet projection overlay live rows on a borrowed placement slice. An unchanged frame reuses the authored slice. A changed frame allocates a placement vector without copying stock or part geometry, linear storage, or other document state. Cached frames still suppress waiting reservations and preserve authored pins. A revision-fenced explicit hold draws the reserved copy with its pin. The paint audit still checks the displayed rows against the actual inventory. Batch conversion indexes inventory IDs once and preserves placement input order and stock's original engine indices.

## Verification

- The extracted turn functions passed the existing 90° and 180° fixture, solver-only poses, and centre preservation against rectangle bounds. Independent SQLite angle evaluation matched both fixture values.
- The extracted gesture checks captured one stock fingerprint for a turn against an inventory of 4,096 stock kinds. One hundred rows on the same stock used one stock and one part fingerprint during validation. An actual destination's peer geometry change was rejected.
- The extracted overlay and conversion checks verified authored-row borrowing, stale preview rejection, visible reserved holds, preservation of linear result in the document adapter, and equivalence between indexed and single-row conversion on an unsorted valid inventory with missing and retired copies.
- Seven changed Rust source files parsed, and the scoped whitespace check passed. The native editor and mounted canvas still need verification and measurement on large inventories.

## Delivery preflight

The Pages checkout was clean. The local host reported 6,450,778,112 free bytes, below the native 8 GiB compiler floor. Fleet host status reported no registered execution workers and HTTP 401 from the source scheduler. The latest source did not enter the component/browser release and no fresh build was staged.
