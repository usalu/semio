
# Physical filesystem glob traversal

Exact files previously triggered a walk of their parent and its descendants. Ordinary wildcard expressions descended into directories below their maximum possible match depth. Rust followed directory symlinks, and brace groups in the static prefix could match nothing in either implementation. Rust and Go now expand supported brace alternatives, reuse compiled matchers, prune by reachable depth and return sorted unique matches. Rust treats a directory symlink encountered during traversal as a leaf. The shared corpus matched Bun.Glob on disk. Literal, bounded component and recursive brace cases visited one, six and five entries respectively. All 15 Rust workspace unit tests and its doctest run passed.
