# Bun workspace lock recheck

After the graph refusal identified the removed PointPlot Rust package, the live root and ♻️mit-bestand locks still contained its workspace and package references, while both live workspace manifests omitted it and its package.json was absent. The Rust Cargo.toml remained.

The repository-owned command `repo dependencies lock --scope . --language=en` completed successfully (run `20261228T041015658Z-32953-3v57or`). The regenerated root lock contains no PointPlot reference and its 134 workspace rows match the current root manifest exactly. Names and dependencies, devDependencies, peerDependencies and optionalDependencies agree across all 135 workspace manifests with zero mismatches.

The official `repo dependencies lock --scope ♻️mit-bestand --language=en` subsequently acquired capacity and completed successfully (run `20261228T041101858Z-36384-jk8qgj`); blocker `g1-m20-1116` was resolved. The regenerated secondary lock has exactly 310 declared non-root workspaces, with no missing or extra rows. Names and dependencies, devDependencies, peerDependencies and optionalDependencies agree with all 311 current manifests. Neither lock contains PointPlot. Lock and root-manifest bytes were unchanged between the beginning and end of the check. No unrelated lock rows were manually changed.

Checked SHA-256: root `63922491445283f544256c20c8e252235acf2f8730f7b0a299e47b4c6cf19e15`; ♻️mit-bestand `e3cb723331d636f7a817f8237bbb575a06904b1efead9a14c68fd20ae96cb8ac`.
