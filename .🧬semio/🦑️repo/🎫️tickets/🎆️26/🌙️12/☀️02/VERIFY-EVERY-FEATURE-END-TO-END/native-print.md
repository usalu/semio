# Native Rust Print Verification

Direct registered Cargo invocation was rejected by the repository compiler ingress policy. A fallback through repo tools exec cargo with explicit Cargo compiler and build-directory configuration was started against an isolated J: target. It is still compiling the shared dependency graph; no test result is available yet.

The first build found duplicate mounted_deferred_retirement_pending declarations in the artifact editor trait. The reactor app trait also duplicated that declaration and take_mounted_pending_effects_retry. Identical duplicate declarations and their docs were removed; both changed crates compiled successfully on the incremental run.

The incremental build subsequently failed with E0428 in plugin reactor runtime instances cleanup-turns: plugin_deferred_live_cleanup_runnable has two different implementations at lines 482 and 507. One checks live guest and maintenance starvation; the other updates per-cell deferred retirement state. These cannot be safely deduplicated without reconciling concurrent behavior. The Print tests did not execute.

The runtime duplicate was reconciled into one full scan that skips non-live guests, always observes or reads cached deferred retirement interest, and applies the ingress/starvation predicate afterward. The focused runtime law was delegated to a separate lane; the Print native test was restarted.

The reconciled runtime instances crate compiled in the next native run, and the Print library also compiled. The companion test source compiled far enough to emit warnings, but two owned MSVC linker processes showed zero CPU for a sampled 10 seconds, with no test executable after a prolonged wait. The owned run was cancelled. A Cargo retry with rust-lld required a full dependency rebuild on J: and progressed through native value crates; it was cancelled by the coordinating agent when C: fell below 3.3 GiB. No Print assertions were executed and no test pass is claimed. J: build artifacts were preserved.
