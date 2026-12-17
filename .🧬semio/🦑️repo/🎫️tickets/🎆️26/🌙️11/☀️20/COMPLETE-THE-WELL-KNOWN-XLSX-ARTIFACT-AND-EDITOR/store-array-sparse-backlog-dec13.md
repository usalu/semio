# Owned backlog for sparse worksheet edits

The staged Store backlog holds authored cell and row XML and original removal indices. It binds one exact original row or sheetData parent, accepts increasing dense ordinals and physical positions, and seals only after its insertion and removal counts match the selected row summary. It uses the framework's funded paged-list APIs. When a page is needed, the reservation action leaves the authored node with its writer. A later action moves the node into the reserved slot.

During merge, one edit moves into the private current slot and stays there across funded turns. The containing owner may use that slot after its load reply settles. It acknowledges the edit only after the private merge consumes it. Cancellation moves any remaining authored nodes to controlled XML retirement and releases the emptied pages and fixed owner. The staged author adapter passes the authenticated vacant-cell route and its exact owned slot directly to the backlog. Missing-row assembly uses the separately staged row author.

## Verification

Run `20261213T135049264Z-41656-r3s8cc` passed four tests. One drives the actual staged mixed merge from the backlog, with native allocator and original-vector method bodies mounted. It inserts B4 and D4, removes C4, and preserves both foreign siblings and the E4 payload identity. SQLite independently reproduced the mixed output from the language-neutral fixture. Another law cancels with 64 authored rows across modeled pages and verifies all 64 nodes and all reserved page bytes return, including the node held in the current slot. The remaining laws verify rejection of an unfunded turn, foreign source, duplicate edit and use before the loaded reply settles.

The fixture models the page allocator, Store effects and controlled XML close. The exact author adapter and native paged-list implementation still need to link into the same mounted Store workflow. [Reproducer](🗑️generated/store-array-sparse-backlog/verify.py)

## Remaining integration

The containing owner must execute the row schedule, run occupied replacements against original indices, drain each row backlog into its merge, and apply new rows in the final sheetData merge. The occupied Empty classifier and narrow final vacant-cell publication proof are staged independently. The broader styled blank writer, registered Store transaction, native cancellation, undo and archive verification are pending.

[Row grouping](store-array-sparse-batch-dec13.md) · [Mixed merge](store-array-sparse-removal-dec13.md) · [Vacant scalar author](store-array-vacant-route-dec13.md)
