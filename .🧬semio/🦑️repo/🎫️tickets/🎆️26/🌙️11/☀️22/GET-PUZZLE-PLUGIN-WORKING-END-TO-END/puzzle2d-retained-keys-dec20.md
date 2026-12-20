# Puzzle 2D retained row keys

The 2D funded diff requires borrowed row keys for handles, nodes, edges, target regions, and kind compatibility. The records owner now implements the shared `RetainedKeyBytes` contract against the existing paged UTF-8 IDs. Compatibility keys use the shared length-framed pair implementation, also reexported under the names consumed by the 2D diff. The existing kernel dependency supplies the contract.

A records-owner regression covers UTF-8 IDs spanning pages and compatibility pairs with ambiguous unframed concatenations. Rustfmt parsed the production and test files successfully in managed tools run `20261220T094754224Z-15-uu2hqo`. This was a syntax check, not a Cargo compile or test; the coordinated native build must typecheck the production integration, and the records package tests must be run once the shared workspace lock is settled.
