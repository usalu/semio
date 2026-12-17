# Store continuity repair before a sparse worksheet merge

The staged repair owns one native continuity scan across the worksheet. It reads original coordinates and paths from the exact sealed row edit backlog without moving its authored nodes. It stops at the original row boundary and holds the next native event for subsequent row processing and pruning decisions. When a surviving implicit cell needs an explicit reference, it authors and commits that reference on the same private copy, retires the child owners and acknowledges the scan before the physical row merge begins.

The row merge receives a proof bound to the exact original row, private copy and backlog birth action. The backlog identity survives its paid move into the flush owner. The same proof can validate the read-complete backlog after the merge installs. The barrier also records whether the original successor row was explicit or absent for canonical pruning.

Cancellation stops source advancement and returns the original native author, abandoned attribute diff and partial private commit through their respective close owners. The containing transaction can then discard the private worksheet copy.

## Verification

Run `20261213T142444884Z-65588-oq0bm0` passed five composed tests. The main test scans the original worksheet, authors and commits the D4 reference, clears B4 and C4 through the sealed backlog, verifies the same backlog after installation, and seals the original worksheet tail. openpyxl reopened the exact repaired-and-merged worksheet output in an in-memory workbook package, finding B4 and C4 empty, D4 styled and still equal to 4, and E4 still equal to 5. The fixture also exercises cancellation before and after authoring while the original row remains unchanged.

Run `20261213T142511132Z-65796-i6djcc` passed three native cursor tests, including pausing before an implicit successor row and resuming at that same event. The fixtures mount actual XML scanning, successor authoring, private copy accessors, allocation and original-vector transfer bodies. Store funding, paged-list and retirement control remain modeled.

## Remaining integration

The composed repair and flush still need native linkage and a complete forward array owner. Canonical row pruning must consume the successor guard and installed-row evidence. Shared-formula dependent materialization, remaining scalar and styled cases, Store publication and inverse, and mounted paste, cancellation, undo, redo and archive reopen remain open. The editor continues to use its existing route for array replacement.

[Composed reproducer](🗑️generated/store-array-continuity-repair/verify.py) · [Native row cursor reproducer](🗑️generated/store-array-cell-continuity/verify-scan.py)
