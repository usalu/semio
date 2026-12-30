# Failed pass provenance memory

The recorded b1 Cargo pass exited 101 with 0 of 2 components linked. Its reclaim work depends on provenance completion; both labels appeared after the Warden cancelled the script, so the log does not prove reclaim caused the memory peak. The active provenance writer reconstructs all 1,483 units and retains decoded texts and observed per-unit rows; the interrupted staged receipt was approximately 5.7 MiB. This is a plausible contributor, not a measured allocation attribution.

A failed pass with no linked output now skips its unpublishable provenance receipt. Its provenance completion still rejects, so dependent reclaim does not run; the existing failed-source recheck remains. Successful passes and failed passes with linked output still capture their receipts. Five language-neutral policy vectors passed against SQLite under a 192 MB grant. The existing failed-Cargo integration test was extended to assert the skip and original diagnostic, but was not run while the release build was active.
## Follow-up verification

The core Cargo provenance writer now walks its already-retained unit inputs when it identifies compiler-resource records. This removes its second per-unit witness index and avoids a flattened array of all input paths. Selection order and ambiguous-owner rejection are preserved. Four existing compiler-resource custody tests passed with 35 assertions under a 256 MB host grant. The full production receipt still needs verification in the repaired release.

The elastic growth adapter now reports the amount the gate actually booked. Its integration regression used the shared receipt fixture and queried the live test grant with SQLite. The test passed with five assertions. A first invocation treated the emoji-named test file as a filter, so it ran no tests. The verified invocation supplied an explicit relative file path.

The source cut `2fe05700fe6d797fcc1f3b529d602ffe3c0588603d8ebb1cba07c2f6fc964458` had the Rust fixes but predated the two provenance safeguards. The owned command exited 130 before compiling. A repeat capture was started with a 1,536 MB initial host reservation and a maximum of three Cargo jobs. At 15:32 UTC macOS pressure had returned to normal, the Warden was calm in enforce mode and the compiler image had 10,854 MiB available. The retained measurement journal was 1,265,255 bytes.

