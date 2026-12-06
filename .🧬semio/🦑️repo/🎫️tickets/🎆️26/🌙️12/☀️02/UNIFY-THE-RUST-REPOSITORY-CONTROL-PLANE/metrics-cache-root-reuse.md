# Process Metrics Compiler Cache Reuse

The process metrics release unit compiled identical bytes in two macOS checkout cuts but received different cache keys. The existing precompile cache scanner saw the two `CARGO_MANIFEST_DIR` values used by unit tests. Real pinned Rust release dep-info showed that neither value was compiled into the release unit. This was the exact cause of the metrics miss; the data does not assign other cache misses to this unit.

The two unit tests now compile in their existing fixture data and materialize the three ring files into separate test-owned directories. They still use the real physical ring census, check interruption before and during discovery, and consume the same expected column selection. The release unit has no fixture entry in rustc dep-info. The test binary records all four fixture inputs without recording a machine-specific manifest directory. The generic cache scanner and key law are unchanged.

## Physical verification

| Metric unit source | First cut | Second cut | Local key equality |
| --- | --- | --- | --- |
| Frozen 1face | miss | miss | no |
| Current source | miss | local hit | yes |

Both comparisons ran the actual owned compiler wrapper on two genuine captured Source roots with the same metrics input and a change to an unrelated tracked fixture entry. The second run restored into an empty output directory. Current artifact SHA-256 `009855d8f1fcd57dec02bb844befe9cc3bb05b7c81aa6f45d0f6b58817802e80` was identical after restore and neither physical root was embedded in it. The previous builds also produced identical output files despite the split keys.

The independent real rustc dep-info comparison executed both existing metrics unit tests successfully under each root for each source revision. The existing independent Python reader reproduced all six physical golden queries and their 97 expected rows. Active direct `env!`, an unknown conditional branch, and macro-expanded `env!` still produce separate local keys across roots. The latter two bound the unchanged conservative scanner, including when a particular compile leaves out an unknown branch. Windows and Linux execution and production elapsed impact were not measured in this proof.

Current source SHA-256 `366bb44c883d77fdade3d92e147d6810d62b42212d5ff87c532af73921a13c5e`.

[Exact source](metrics-cache-root-materials.txt)
[Neutral cases](metrics-cache-roots.json)
[Real compiler and conservative key proof](verify-metrics-cache-roots.ts)
[Actual captured Source restore proof](verify-metrics-cache-restore.ts)
[Observed production misses](release-cross-cut-unit-cache-reuse.md)
