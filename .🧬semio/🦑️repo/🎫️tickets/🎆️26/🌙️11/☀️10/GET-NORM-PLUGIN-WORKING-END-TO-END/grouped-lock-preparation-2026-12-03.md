# Grouped Cargo Lock Preparation

The grouped Norm and Structural components both resolve through the Cargo workspace resolver to `🌎️hub/Cargo.toml` and `🌎️hub/Cargo.lock`. Their `components describe` owner preparation runs on the live repository before the retained source snapshot is selected. The same preparation is used by a serial selection, so serial execution is not immune to concurrent lock changes.

The failing child observed the lock hash after `cargo update --workspace`, then a different hash after successful `cargo fetch --locked` while holding the repository Cargo-preparation exclusive lease. The log has neither lock hashes nor writer identity. This establishes changed bytes during the pair, not that Cargo itself changed them; another writer or replica is possible.

The preparation code now classifies that mismatch as the existing bounded manifest-replan signal, including the actual path. Before any held callback or synchronization receipt is issued, the loop reruns planning, update, and locked fetch under its existing custody. Repeated edits still fail at the configured attempt bound, and no mismatched lock is accepted. The neutral fixture and SQLite comparison test passed after failing before the change. A full live Cargo preparation was not run.
