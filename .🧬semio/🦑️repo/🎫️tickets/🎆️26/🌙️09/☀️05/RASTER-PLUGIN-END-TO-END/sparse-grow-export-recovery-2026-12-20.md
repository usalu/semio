# Sparse Grow Export Recovery

The read-only repo tools exec invocation 20261220T095055220Z-96423-zjs8ft reproduced a live build-tool load failure for nativeImageSparseGrowHostShortV1 and fell back to the stored generation. Native image cleanup command imports the symbol from the silence module and calls it only when a seeded hdiutil resize fails, to distinguish a status 22 and a fresh observed host shortage from other failures.

Fleet read-only source calls returned g1-m07 sparse sha256 6cc1aa40f738d1eb4f19669aa813907360a05bfd187c4244e768394e0cc794a8 and silence sha256 0760c25ccc4a5019e9967f0b7d9c41c9896261bdce1d9f1c380c2ab807b30de2. Its sparse source was byte-identical to the live source plus the missing function, and its silence source differed only by the explicit re-export. g1-m03 returned the older missing pair. After re-reading the shared files, the exact m07 function and re-export were restored without replacing other source.

The imported export and a lightweight repo CLI call passed without the prior build-tool load warning (runs 20261220T095220987Z-98563-1fr2s7 and 20261220T095220987Z-98564-sukdza). Four classification cases for the exact resize error, sufficient free space, unrelated error and invalid input passed in 20261220T095236477Z-99021-hz5ngp. No live image operation was attempted.
