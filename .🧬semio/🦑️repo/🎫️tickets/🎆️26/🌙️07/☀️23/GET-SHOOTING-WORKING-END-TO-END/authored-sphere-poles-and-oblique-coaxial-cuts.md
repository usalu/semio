# Affine sphere sections and overlapping spherical cutters

The later [triple-point audit](./transverse-triple-audit.md) records the current runtime roster and verification.

## Source geometry and appearance

An authored spherical B-rep now retains its exact planar cap under affine placement, including when a coarse tessellation has already ended near either pole. The renderer first tries to corroborate the analytic cap against its mesh contour. When that cannot establish the cap, it checks that the original source owns a single mesh body and that its authored tessellation covers the sphere. The proof checks radial agreement, outward winding, total spherical area, and closed manifold incidence. It is cached per baked source mesh and analytic descriptor. The accepted cap uses the stock face appearance. An open imported mesh with the same sphere descriptor keeps its mesh-derived section.

A spherical stock cut by one crossing and one intersecting enclosed sphere now supports cardinal, oblique coaxial, and off-axis placement. The solver builds a fast ring belt for coaxial cuts or a rounded convex hull between strictly separated rims for off-axis cuts. The paths share rim welding, source material attribution, and bounded Float32 patch certificates. The placed renderer uses a sampling angle of π/12 for coaxial and π/8 for off-axis cuts. This keeps the more expensive off-axis path within its interactive work budget in the measured fixtures. The solver retains its strict geometric and work limits for uncertain seams, tangencies, and arbitrarily many overlapping cutters.

An exact binary plane predicate prevents a cutter that only touches the section plane from suppressing an authoritative stock section. It also distinguishes a plane beyond the stock and a genuinely positive-area cut close to a pole.

Hidden source materials are also omitted from section contour lines. The material tests cover hidden-only, visible-only, and mixed surfaces.

## Concurrent preview and export

Same-pose requests within the assembly cache budget share cutter preparation and the latest progress. Each request owns a separate cancellation subscription. Cancelling one preview releases its subscription while other requests continue. Cancelling every subscriber stops preparation and leaves a new request free to start immediately. A result stays cached only for the current pose and only if its retained geometry also fits the budget. A cached result acquires its lease before publishing progress so a synchronous change of pose cannot dispose it before the requesting render uses it.

## Sections with two crossing cutters

The two-disk arrangement now preserves all filled components and holes. The plane through stock radius 3 and two radius 2.1 cutters centered at [2, 2, 0] and [2, −2, 0] yields two separate filled regions. A parallel plane one unit away yields one. Polygon-clipping independently verified the topology, and Three.js verified the filled triangle area. Exactly coincident cutter disks collapse to one boundary in the section plane. Near-coincident disks still require a numerically certified arrangement. Exact triple-circle contacts still require a separately certified arrangement. The paired transverse 3D shell is wired for two crossing cutters whose stock rims are strictly disjoint and whose mutual circle is wholly inside the stock. It retains both cutter materials and the mutual rim. A normalized fixture completed its generator in 263 ms locally and produced 760 certified triangles. The full Chromium test verifies both disconnected section regions and both cutter colors.

## Verification

- 299 tests passed across 27 files. Chromium and Sharp verified cut coverage and both cutter materials for cardinal, oblique coaxial, and off-axis examples. Three.js independently checked off-axis volume, winding, both seam boundaries, and all-group intersections. Chromium also verified progress replay, cancellation of a single waiter, and retry after both waiters cancel, and deferred disposal during synchronous pose replacement. Decimal.js and Three.js checked exact section tangency and area.
- Strict TypeScript passed across the affected renderer entry points and 25 geometry and material test files.
- All relative runtime imports from 195 pinned sources and all three release staging tests passed. The refreshed local watcher uses this roster.

## Pages release

The existing Pages workspace receipt still verified all 1,515 files and 173,671,061 bytes. Its SHA-256 is `a463829170d3f5abfbf79b988a19f95ba59782db5b606796949e0a9d6114a673`. The initial producer staged its Rust describe prerequisite and exited when the CLI rejected the emoji folder name as a plugin ID. The corrected producer uses the registered `shooting` ID, explicit release configuration, and the repository's direct-task mode. It is waiting for host admission. A new watcher will attach to the corrected run record and require fresh native completion, package provenance checks, and browser acceptance before installation. The corrected producer PID is 77260, and the watcher matches the full release invocation before using its run record.
