# Standalone IFC Pages R194

Staged and independently byte-verified on December 29 at 14:52 UTC. The checkout contains 8 static files and 6,480,322 bytes, inventory `c35be8d7fe678dc66d80b2ac2b8ee054218b0509e951302a98dcc42a39a551e7`. The user retains commit and push.

The preview supports square-corner, parallel-leg L-shaped profiles for placed and mapped IFC extrusions. Omitted Width uses Depth. The viewer reports nonzero fillets, edge radii and leg slopes explicitly. Both legs retain their dimensions and the notch remains open through reflected mapping and reverse oblique sweeps.

- Chromium showed both legs in the placed and reflected type views. The 1,383-byte downloaded IFC matched the source, SHA-256 `225d0aad08b9a33c72d065eddb2af0759829d946bfb2609bc28e50b779b45da8`, receipt `20261229T145211479Z-21939-lpjj0e`.
- Ordinary geometry passed 21 checks and 162 assertions across L, rectangular hollow and circular hollow profiles `20261229T145110504Z-17951-kh1wrg`. WebIFC 0.0.81 independently verified all six placed footprint vertices and 8.25 m³. See [the geometry record](ifc-l-profile-plan.md).
- Authenticated candidate `20261229T145028622Z-14897-uhcjnx`, guarded install `20261229T145101979Z-16646-amkmal`, ordinary build `20261229T145110496Z-17953-t5ulqn`, ordinary strict TypeScript `20261229T145110497Z-17950-pjfmou`, byte comparison `20261229T145120191Z-18856-qbslcd`, stage `20261229T145217680Z-22050-9h3pit`, independent installed checkout `20261229T145228546Z-22258-nz9w16`.
- The exact R194 managed Chromium suite passed 89 checks and 837 assertions across 72 files, including the placed and reflected angle rasters and native export. Run `20261229T145239111Z-22425-aibje6`, independently verified `20261229T145644214Z-32251-6ddfof`. [R193](ifc-r193-release.md) passed 88 managed checks and 827 assertions. The native component site and authoritative shared IFC editing remain open.
