# Cargo lock refresh

Both normal online updates completed through repo Cargo with --workspace and without --offline; no build was started.

- Trinity bridge: run 20261230T173305958Z-84359-nc3bq8, exit 0. Cargo added five path packages: the three Rewriting split crates, plugin media ingress and xlsx worksheet cells. Comparison to the in-memory pre-update lock shows ten existing path package entries changed and no package removals or registry entry changes.
- Fixture sweep: run 20261230T173919725Z-26173-7j7trf, exit 0. Cargo added 41 path packages, including the same three Rewriting crates and other current workspace split crates. Comparison shows 91 existing path entries changed, no removals and no registry entry changes.

The latter lock reflects broader workspace drift beyond Rewriting: Cargo resolved current manifests across the sweep, including Norm, GIS, Puzzle, Block, stdio and framework dependency edges. No registry versions or checksums changed. The resolution establishes Cargo's required current workspace closure; it does not independently attribute every non-Rewriting edge to this ticket. The prior offline run failed because serde was missing from the offline sparse index.
