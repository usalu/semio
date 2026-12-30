# Layout editor release boundary and standalone lock

The authored Cargo source policy has a specific library-unit entry for the Layout editor: 344,064 bytes, 32 files and 4,864 active lines. The manifest declares those same ceilings. The actual Cargo source admission function selects the matching library-unit policy and min-clamps it against the manifest; unlike the early source-boundary reporter, that admission enforces its selected limits.

The canonical library-only `limitsMeasureCrateV1` measured 316,263 bytes, 18 files and 4,181 active lines at its largest host library closure, all within the unit limits. The `repo limits` 343,553-byte / 4,633-line finding is for the larger host lib-test unit and compares that unit against the defaults; it is not the selected browser-release library unit. This is a source-counter measurement, not an actual successful compile or guarantee against concurrent changes. No production split or policy expansion was made.

The same `repo limits` run reported 21 standalone Layout Cargo.lock problems. Refreshed 19 missing local dependency edges and added the two missing path package records from the existing Hub lock, after checking every referenced package was already present in the Layout lock. A repeat `repo limits` reported only the two lib-test size findings and no lock findings. The Hub release has a separate lock.

A full offline `cargo metadata --locked` attempt through `repo tools exec --light cargo` failed before metadata because the actual compiler ingress requires the repository launcher and enforcing store; it advised the normal `repo cargo --store=shared` route. No large compilation or queued duplicate build was started. Therefore the dependency-edge check passed, but complete Cargo locked resolution remains unverified.
