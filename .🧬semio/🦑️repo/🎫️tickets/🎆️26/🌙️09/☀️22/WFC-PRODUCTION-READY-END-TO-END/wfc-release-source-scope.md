# WFC release source scope

The WFC contribution omits browserSessionFactories, which distribution treats as empty. The release scope treated absence as generic and also retained `viteBundleSources` even with an explicit empty array. Factory-free contributions now use observed Vite and browser entry roots without that broad group; generic and nonempty-factory releases retain the conservative group. Orchestration remains declared.

The release-source and generated-target/cache tests passed (17 tests, 848 assertions), followed by an independent SQLite scope oracle (6 release-source tests, 16 assertions). The actual WFC owner count and Puzzle admission remain to be verified by a fresh graph.

## Restoration after shared-tree drift

The live helper and fixture had reverted to conservative inputs for all releases. Restored factory-free selection, including an omitted factories array on an authored contribution, while retaining the current renderer entries registry and orchestration. Fixture and SQLite-oracle red run 20261226T220348727Z-82587-w2gwqr failed the two factory-free cases; focused green run 20261226T220441504Z-85329-0b7mbu passed five cases and 16 assertions, including incomplete declaration fallback. A fresh graph is still needed to verify actual selected owners.

## Fixture drift after shared-tree edits

The production helper retained the intended narrowing and orchestrator metadata; the neutral fixture and test had reverted while a Flow case was added. Restored the fixture and SQLite oracle, preserved Flow, and added the actual authored WFC declaration, absent contribution and incomplete declaration cases. Run 20261227T013114133Z-17519-ddtlpz passed seven tests and 22 assertions. The generated release target still includes production inputs, transitive outputs, selected owner sources, contribution descriptor/root and explicitly declared dependency targets; no generator code changed. This source inspection does not replace a fresh end-to-end graph admission check.
