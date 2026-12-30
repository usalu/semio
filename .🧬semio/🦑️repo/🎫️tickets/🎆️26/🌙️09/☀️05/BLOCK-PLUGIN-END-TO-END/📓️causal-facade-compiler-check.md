# Causal facade compiler check

The failed descriptor run 20261229T182619632Z-26199-otuarj reported E0433 for `ScopedTransitionRowComparison` in `semio-os-spr::causal`. Its held snapshot `/Users/ueli/.l/3f08/c/29c736daffb1` exposes the borrowed comparator but omits the scoped comparator from the protocol facade. The underlying causal owner already exports both. During this check another worker updated the shared live facade `🧰️framework/🔨️modules/📡️replication/📦️packages/🦀️rust/🦀️.rs` to explicitly export the scoped comparator as well; no facade edit was made by this worker.

The focused `🧪️causal-facade-export.py` compiled a small native Rust consumer using the actual live facade export declaration and passed. This checks symbol visibility only; it is not a full crate build or confirmation that the descriptor run now succeeds. No parallel Cargo was launched.


## Cached lane reconstruction

The q09f05f lane still contains compiler rlibs/rmeta and fingerprint dependency hashes. `semio-os-spr/bb5c5527a287e30f` references the protocol variant `2cbf0ae4b17f7ac3`, not the other cached variant. Walking the recorded fingerprint graph from that protocol variant yields 67 downstream compiled variants; 11 package names intersect the derived crate direct dependency manifest, including spr, vcs, engine core/live, ledger and replay. This 67 is the recorded lane-wide reverse closure, not a measured minimum rebuild set. The failed derived compilation has no completed fingerprint/recorded rustc command.

A replacement protocol and spr linked against the old downstream rlibs would mix Rust crate identities. Without a verified coherent dependency rebuild closure, a hand-built local facade or isolated rustc invocation would not honestly type-check the actual crate against the corrected live graph. No such check or Cargo build was run. The new managed descriptor run is needed for full verification.
