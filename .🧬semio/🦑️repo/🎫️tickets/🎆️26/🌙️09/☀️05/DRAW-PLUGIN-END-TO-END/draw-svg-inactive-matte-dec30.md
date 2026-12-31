# SVG inactive matte coverage

The SVG writer searched only visible nonzero-opacity matte nodes when deciding whether a group has a mask. A prepared group with an invisible or zero-opacity matte therefore exported as unmasked, even though the scene raster produces transparent output. Red run 20261230T171423177Z-21267-9n98yr rendered opaque white instead of transparent.

Both SVG writers now remember inactive matte scopes while continuing to search for visible matte members. If none are visible, they emit an empty clip and reference it from the group. If a later visible member exists, normal mask or clip handling remains in force. The shared fixture covers zero opacity, hidden matte, and hidden followed by visible. Sharp-rendered SVG matches the independent scene raster for all three cases.

The combined SVG and EPS TypeScript suites passed 42 tests and 78,772 assertions in run 20261230T171757896Z-20500-vs0dwm. Native shared-fixture tests were added but have not run because native work is queued under host memory pressure.
