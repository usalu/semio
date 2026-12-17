# Causal envelope actor owner

The replication facade reexported `canonical_envelope_actor`, but the causal owner had no definition even though an existing neutral fixture and Rust tests described its metadata, operation, edit and `unknown` precedence. The causal envelope builder independently implemented that chain. The causal owner now supplies a generic selector and uses it in the real envelope builder with the existing shared actor type. Operation lookup stays lazy when metadata exists; the existing fixture tests are connected to the causal crate test module. The separate frames error owner was not changed.

A tiny standalone rustc test compiled the exact extracted selector under a 256 MB Repo capacity grant and passed two tests covering all five neutral fixture cases, lazy fallback and an owned shared-value equivalent. This is not a full causal crate or Hub compilation. No full build was started and the immutable cut remains untouched.
