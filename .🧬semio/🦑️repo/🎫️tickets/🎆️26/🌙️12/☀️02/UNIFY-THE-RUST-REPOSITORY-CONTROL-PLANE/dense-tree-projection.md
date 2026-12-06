# Whole-Checkout Tree Inventory

The frozen debug CLI `023e70a2495f` stayed in the live repository inventory in all 722 main-thread samples taken at 25–30 seconds. At 65–70 seconds, all 824 main-thread samples were in the separate fuzzy tree search, with a 1.1 GiB peak process footprint. These sampling windows establish that both stages were expensive. They bound the transition and do not give either stage’s total elapsed time. The sampler stopped and reaped its own process at 70.6 seconds.

On the sibling-heavy fixture with 10,804 considered files and 184 projected folders, the initial headless predecessor spent a 93.73 ms median in raw inventory and 548.31 ms in inventory plus typed projection. Initial public scoped commands took 600.60 ms with output and 736.13 ms with a nonmatching query. The physical iterator and typed projection were exercised separately with actual production libraries. The cost difference includes record construction, sorting, storage and record-derived filesystem work.

The existing folder-kind derivation made a second directory pass and tried directory metadata on every child of an otherwise organizational directory. The inventory now uses the names and physical entry types it already sees and reserves additional filesystem checks for actual tools’ marker candidates. Folder and logical-parent identities share the existing Codebase invalidation lifecycle, and a file record formats its URI from the ID it already computed.

## Matched macOS measurements

The same physical fixture was used throughout. The component measurement alternated the exact production libraries linked into a headless driver for seven pairs. The public measurement alternated the frozen predecessor `d32a3d72dcac` and combined candidate `ba9ddc0553ff` for five pairs. The candidate also contains independently changed tree filtering and search.

| Phase or command | Predecessor median | Candidate median |
| --- | ---: | ---: |
| Raw inventory | 86.85 ms | 84.83 ms |
| Inventory and typed records | 394.37 ms | 172.27 ms |
| Public dense subtree with output | 523.55 ms | 301.07 ms |
| Public dense subtree with nonmatch | 637.96 ms | 245.97 ms |

Inventory and typed record projection took 56.3% less wall time. Every typed record digest and public output digest matched. The paired scope fixture passed 45 checks including whole, single-file, missing, case boundaries, both languages and goal output. Ten independent Python folder-kind cases matched both public binaries, covering true and dangling links, a manifest directory, case-sensitive solution extensions and platform filename lookup. The focused Rust owner suites passed 32 Codebase and 4 GraphQL FS tests, including memo invalidation after physical marker creation. The locked physical source envelope passed on macOS ARM64, Linux ARM64 musl and Windows x64 MSVC.

An independently admitted whole-checkout command on the combined candidate finished in 40.109 seconds and returned one empty root for the nonmatching term. The earlier `023e70a2495f` command with the same term timed out at 90 seconds. Load and checkout state differed across those runs, so the recorded speedup comes from the controlled fixture pairs. [Whole-checkout completion](🗑️generated/routes/full-tree-ba9ddc.json)

[Selected inventory materials](dense-tree-materials.txt) · [Combined subject receipt](🗑️generated/routes/dense-tree-subject.json) · [Component comparisons](🗑️generated/routes/dense-tree-phase-comparison.json) · [Public comparisons](🗑️generated/routes/dense-tree-comparison.json) · [Independent folder-kind oracle](verify-public-tree-indicators.py) · [Live sampling receipt](🗑️generated/routes/tree-sample-late.json)
