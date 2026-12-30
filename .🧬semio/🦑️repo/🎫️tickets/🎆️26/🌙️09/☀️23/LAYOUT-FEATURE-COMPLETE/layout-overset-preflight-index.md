# Overset text preflight lookups

Preflight builds a page-and-frame index of overset findings once per report. Each text placement then uses one lookup. This avoids scanning all overset findings for each frame and preserves distinct diagnostics for repeated inherited frame IDs on different pages.

SQLite independently reproduced eight memberships covering duplicate findings, inherited frames, distinct pages and a non-ASCII frame ID. The old Rust expression made 12 frame-ID reads for those eight placements in `20261228T071922374Z-53871-gopxv4`. The new lookup preserved all eight results and made eight reads in `20261228T071941933Z-56571-aqz3jr`. The mounted panel test and inclusion in a release are pending.

The larger case used 15,000 distinct findings and 30,000 placements on 32 pages. The authored index agreed with SQLite on the match count and read one frame ID per placement in `20261228T074758701Z-48156-wfps2a`. The count measures membership work independently of machine load.
