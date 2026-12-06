# Dashboard source suggestion ownership

The Rust source suggestion scanner now builds a project-root index and finds the nearest owner by following only the candidate path's ancestors. Unsupported files skip ownership lookup. Scoped directory exclusions and the directory attached to each suggestion use indexes built once per scan.

A neutral fixture adds a script under apple/deep alongside the registered app project. It validates that the workspace owns the sibling even though the names share a prefix. All three source-discovery contract tests passed with 30 assertions, including the independent TypeScript and filesystem oracles and a compiled Rust walk. Two stale test dependencies surfaced during verification. The schema validator now selects the declared Draft 7 dialect. The registry-refresh fixture exercises the current catalogue adoption method. The containing production registry crate built successfully.

The optimized Rust comparison used 2,048 registered roots and 16,384 candidate paths. It included index construction and independently checked the sum of all project IDs. Across three samples per version, median ownership resolution fell from 87.069 ms on the sealed e8bcdda6eb91 implementation to 0.872 ms on the live source. These figures measure just the lookup workload. Filesystem traversal, UI rendering and command discovery were outside the benchmark.

## Inventory project identities

A second Rust index covers the graph and manifest join. Each manifest now touches only the aliases at its own project root. Unnamed manifests keep the lexically first existing name, conflicting names are diagnosed before aliases change, and a renamed project releases its former name. Three neutral cases passed both the compiled inventory implementation and an independent SQLite replay. The full inventory crate passed 58 tests. The standalone build and keyboard integration use the six-source roster in 🗑️generated/routes/dashboard-project-index-materials.json.

The frozen standalone executable 4b7f98271519 passed actual keyboard checks against e8bcdda6eb91. It displayed 18 workers in German (2.71 s) and 36 tools in English (2.68 s).
