# Cylindrical bores and independent spherical cavities

## Cylindrical tool through box stock

The placed Boolean now accepts a certified cylindrical B-rep tool running through both ends of a certified rectangular B-rep stock box. An indexed or non-indexed Float32 cylinder is admitted only after the two end rings and their outward cap and side triangulations agree with the analytic band and pass closed manifold verification. The relative tool axis must align with a box axis, the cross-section must remain circular in the box frame, and the bore needs measurable clearance from all four side faces and both axial ends.

The generator retains exact analytic circles at the two rims, emits a welded Float32 stock shell with a smooth inward-facing cutter surface, and preserves the stock and cutter appearance. Analytic section refinement covers axial and perpendicular sections, full oblique ellipses, and oblique ellipses clipped by either or both stock ends. The oblique section follows the exact cylinder-plane intersection and samples the visible arcs using a screen-space error bound. Ambiguous tangent or corner contacts defer to the certified display shell.

Three.js and Manifold independently checked the box-bore shell and volume. Neutral section fixtures check the rectangular annulus, oblique ellipse, separated axial bands, a plane missing the bore, and clipped ellipses. Chromium checks both orthographic section orientations, the steep oblique section and the red cutter surface.

## Cylindrical blind recess

A cylindrical cutter that enters one end and terminates strictly inside the box now preserves its closed planar floor and circular seam. The generated stock shell retains welded topology and distinct appearance for the tool and stock surfaces. Perpendicular sections see either the bore or intact stock according to the cutting plane. An axial section yields a boundary with a single recess. An oblique section can meet the floor, the stock opening, or both. Its boundary follows the cylinder arc with a straight floor chord where the plane meets the cap.

Three.js and Manifold validate shell and volume. Fourteen neutral fixtures compare section area with circular-segment integrals and Three.js triangulation measurements, including mirrored openings on either stock end. Chromium checks the floor color and samples the opening above, below and oblique to the floor.

## Overlapping pair and separate spherical cavity

Three strictly enclosed spherical cutters now support an overlapping pair and a separate cavity when certified clearances separate the two components. The solver preserves each material and the seam of the intersecting pair. The generated section reuses the two-disk union and adds the separate hole only where it intersects the plane. Exactly coincident disks within an enclosed union collapse to one hole. Nearly coincident unresolved circles still defer to the mesh section.

Three.js verifies the separate rounded shells, volume, orientation and clearance. Chromium checks the fused opening, separate opening and the stock between them.

## Thumbnail lifecycle and release

A standalone thumbnail no longer disposes cached cutter geometry from the current assembly. The Chromium regression observed three disposals before the fix and zero afterward, with identical assembly section output.

Runtime staging recognizes 201 pinned sources. The corrected native producer remains live, and the installer watcher was refreshed to the new roster. The Pages package remains the previously verified receipt until the producer and browser acceptance finish.

## Verification

The affected suite passed 370 tests across 35 files. A repeat covering the updated geometry and Chromium raster suite passed 301 tests across 33 files. The focused Chromium follow-up covering the latest oblique blind-floor fixture passed two tests with 17 assertions. The production bore files and Chromium raster fixture passed strict TypeScript. The placed cut and bore suites passed 15 tests with 319 assertions. All 201 staging imports and the three release staging tests passed.

The corrected native producer completed the 68-owner graph selection and verified the resulting plan. It admitted execution and entered the native component build. The watcher is waiting on its run record and uses the updated 201-source roster.
