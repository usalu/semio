# Existing Compiler Parent Remount

The compiler partition imported a nonexistent remount helper. The actual Native image owner already exposes `openPersistentNativeExistingImageV1` with a closed `remounting` mode. The caller now invokes that existing contract explicitly. The owner checks the published receipt and backing under shared custody, refuses an absent image, and reacquires exclusive writer custody before activating an inactive existing image; it does not create an image for this mode.

The partition test suite passed 9 tests and 95 assertions in repo light run `20261220T145822826Z-74278-7frg5q`, including recovery/no-birth/close-order cases and a new check of the actual selected remounting mode. This did not exercise a physical Darwin mount.
