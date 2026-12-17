# Image Reclaim Support

The live reclaim module imported a missing extracted support file. Its bloat predicate, typed interruption and bounded runner were recovered from matching c121 and ddb authored implementations; the existing reclaim wrapper continues to supply the current schema deadline. The initial focused test failed on the missing module (`20261217T012121206Z-47107-7fznl4`).

The live platform factory had begun constructing Linux and Windows ports although the authored reclaim schema declares neither platform mechanism nor its command configuration. The generic factory now returns no port for those absent contracts, and direct factories refuse before effects. Darwin remains available. The neutral fake-port/SQLite test passed in `20261217T012507850Z-49677-x7i1n7`; the existing platform test and three bounded runner tests passed in `20261217T012507850Z-49678-jzetlx` and `20261217T012507850Z-49679-30d7vf`.

An initial broad legacy suite ran two real scratch-image tests, which passed and did not target the active image; the suite as a whole reported 40 pass and four failures (`20261217T012243530Z-47959-t6d60w`). The platform failure was resolved as above. The other three force-unmount cases remain open: the exact mount-device gate rejects a mounted slice when reclaim supplies its whole image device. No active image, process or cache was changed.

## Exact mounted-volume custody repair

The existing image row projection loses the slice-to-mount relationship. The reclaim fallback now projects exact device and mount pairs from a fresh `hdiutil info -plist`, requires a unique mount for the same image and whole device, and passes the exact slice into the existing fresh mount-table and protected-volume gate. The original whole device remains the detach target. The schema declares the projected entity and the authored quiescent ladder uses direct forced unmount only after its existing holder and custody checks. The injected ladder fixture now models separate whole and slice entities.

The SQLite-backed neutral fixture was red on missing projection in `20261217T013129166Z-53615-3szhdp`, and green with SQLite and Ajv, 5 tests and 20 assertions in `20261217T013455572Z-55841-e1eyyd`; injected cases reject changed image, changed slice, reused mount and protected mount. The nine injected ladder cases pass in `20261217T013233473Z-54264-wk94j1`. No real image operation was performed for this repair.
