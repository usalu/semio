# Snapshot Seal Metrics Import

The Layout import native run 20261212T175237005Z-25238-mn55oc failed on an unconditional snapshot-clone reexport of `take_seal_traversal_costs`, `take_seal_windows`, and `SealTraversalCost`. A full live Rust and Cargo-manifest search found no definitions or consumers anywhere; the only occurrence was that reexport. The publication owner's `native_source` has no matching declarations under its `testkit` feature, while snapshot-clone's `law` feature already enables that feature. The stale reexport was removed. No receipt, traversal accounting, feature, or law was replaced or weakened.

A verified repo capacity snapshot showed 1.3 GB of available headroom while another Cargo run and the Layout playground were active, below a typical managed Cargo admission. No parallel native check was started. The corrected package needs verification in the owning managed rerun.
