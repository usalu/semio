# Store replay source linkage

The backbone root declared a `replay_ordinary` module in nonexistent `replay-ordinary.rs`; a framework and plugin Rust search found no consumers. The engine's lifted store root similarly declared and exported the nonexistent `🔏️replay-probe/🦀️.rs`, with no production consumers. Both orphan declarations were removed.

An existing companion test for the unfinished parent replay probe remains unchanged. It refers to the absent module, method and `parent-replay-probe.json` fixture. The retained committed edit search returns a candidate/read key, not a replay-validated coverage witness; completing that feature requires its independent contract and cannot be inferred safely from the missing fixture.

The ticket's native source reader preflight on the store tree reads 85 crates with zero refusals. `repo limits` for the backbone manifest reported no issues. General `repo preflight` refused before source verification due to newly stale PointPlot workspace lock entries across root, mit-bestand, s, hub, teaching and semio-tech scopes; the coordinator is handling release lock scope. No Rust test was claimed as passed.
