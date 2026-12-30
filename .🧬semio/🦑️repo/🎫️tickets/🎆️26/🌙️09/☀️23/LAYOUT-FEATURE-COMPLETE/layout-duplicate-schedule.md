# Duplicate Selection across threaded pages

Duplicate Selection now indexes all selected frames across pages. It creates a copied frame after its copied thread destination and inserts it at the correct paint position for its page. A destination outside the selection is omitted from the copy. Existing grouping and story ownership are preserved.

SQLite independently selects ready frames in stable source order and counts the earlier frames already created on each page. The shared fixture also covers threads outside the selection, malformed cycles, reverse dependencies, and empty selection. The mounted command suite adds a direct assertion for the two-page mutation order and copied thread.

- Performance red `20261228T101547574Z-15532-nfu9nj` read frame IDs 1,216,288 times in a 192-frame thread.
- Cross-page red `20261228T101856291Z-23073-5doc60` counted earlier copies on the wrong page.
- Final green `20261228T102007820Z-25423-gvhb11` passed seven cases and read 192 frame IDs on the stress case.
- Group copying still passed in `20261228T101640006Z-17553-3bfw7v`. The scoped diff check passed in `20261228T102007812Z-25425-zgmk9g`.

The mounted command suite remains pending. The active Pages proof predates this live source change.

The Skia witness now uses the authored Rust schedule for the overlapping text and rectangle fixture. It matched the expected pixel and the reference also checked 360 selection permutations in `20261228T102145750Z-29142-xxuwi4`.

The authored Duplicate Selection publication function compiled and ran against a two-page model in `20261228T102737358Z-42734-8xssn0`. It created four frames and one independent story, kept the cross-page thread, and placed every copy in its original page order. This focused runner checks the actual command and simulates receipt of the emitted mutations.
