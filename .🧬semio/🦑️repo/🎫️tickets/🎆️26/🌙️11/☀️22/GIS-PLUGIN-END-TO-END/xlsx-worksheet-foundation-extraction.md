# XLSX Worksheet Foundation Extraction

Hub snapshot `442fddda84e0` rejected the worksheet-edit crate at 297,564 bytes against the unchanged 262,144-byte limit. The reported capture-metadata file was the point at which the cumulative source traversal exceeded that limit. The live capture-metadata file had grown since that snapshot.

Extracted the physical worksheet foundation into a separate crate: sparse swap, indexed insertion, candidate allocation, authored insertion binding and swap transaction. The original worksheet-edit crate reexports those five modules at their existing paths. Seven internal methods needed across the new crate boundary now have public visibility; their signatures and bodies otherwise remain unchanged. The new crate is a workspace member and the XLSX and Hub locks include the new package and dependency edges.

Focused language-neutral filesystem assertions passed for the source paths and original module reexports, unchanged bodies apart from the visibility changes, all direct package dependency paths, workspace location and both lockfile edges. The five extracted files total 101,464 current bytes; applying that reduction and root change to the frozen measurement estimates 196,219 bytes, though concurrent edits and a fresh scan can alter it. No compilation or broad build was run. A fresh Hub run is required to verify source discovery and compilation.

## Additional Owner Lock Check

The VCS, demonstrator bridge, demonstrator playground, architect bridge, architect program, and forms Cargo lockfiles were checked explicitly. None contains a `semio-s-artifact-stdio-xlsx-base-worksheet-edit` or `semio-s-artifact-stdio-xlsx-base-worksheet-foundation` package entry. No changes were required in those six locks; their earlier OPC-diff dependency edges remain independent of this new package.
