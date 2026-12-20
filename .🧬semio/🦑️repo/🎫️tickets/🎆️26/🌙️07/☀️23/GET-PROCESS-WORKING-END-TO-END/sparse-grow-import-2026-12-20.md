# Sparse Grow Import

The live cleanup command imported `nativeImageSparseGrowHostShortV1` from the silence module, which did not export it. It now imports the function from the sparse owner. The sparse owner contained two same-named definitions; the schema-backed definition remains and the protocol declares exit status 22. The concurrent focused test had referenced missing corpus and oracle files; these are supplied, and the oracle uses SQLite independently.

Focused run `20261220T143403444Z-37583-ha7lo4` passed both host-short tests (9 assertions). The earlier run `20261220T143253989Z-36447-4czj7n` observed the original broken live repo import and missing fixture. No compiler build was started.
