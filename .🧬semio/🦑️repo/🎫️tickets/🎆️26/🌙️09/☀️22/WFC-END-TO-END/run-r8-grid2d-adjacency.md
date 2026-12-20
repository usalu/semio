# Grid2D Example Adjacency

The Grid2D editor fill unit suite independently derives a rule map from authored rows and the eight explicit transformation matrices. Authored keys take priority over derived keys; the first derived source owns a missing key, and allowed direct or inverse entries admit an edge. A false authored row blocks expansion at its own key; an independently allowed inverse entry still admits its mirrored relation, matching the current model compiler. A focused synthetic law checks explicit and derived precedence.

Both named example terminal editor payloads are checked for unique open-cell coverage, declared tile IDs, preserved pins, all four directional adjacency relations, periodic wrapping and masks. The checks expect 116 directed edges for masked pipes and 240 for x-periodic terrain.

The portable independent `grid2d-edge-oracle.py` passed both edge counts, the wrap/mask examples and the synthetic symmetry precedence cases through `repo tools exec --light python`. It does not exercise a live Rust solve. No native build was started; native test compilation and execution remain pending.

The Grid2D and Grid3D fill trace accessors were also changed from test-only crate visibility to public borrowed iterators, allowing externally mounted mirror tests to compile without allocating in production; those tests now collect snapshots locally. This fixes a confirmed visibility mismatch, pending the native build.

Changed source: Grid2D editor fill unit test; Grid2D and Grid3D editor fill Rust modules and Grid3D editor fill unit test. The portable oracle is retained in this ticket.
