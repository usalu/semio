# Session reconstruction split audit

Read-only inspection of the session package’s `[[test]] name = "reconstruction"` target, `🧪️tests/🌐️integration/🦀️.rs`, and its included `🧪️tests/🤝️job-driver/🦀️.rs`. No compiler was run.

The target path and all literal include paths resolve: the shared job driver, session `🔣️.json`, frame-priors fixture, and run fixture. Public job methods used in the shared driver (including `ReconstructionRunJob::new` and `checkpoint`) are public; contract declarations, the run-ending helper and COLMAP helper are publicly reexported through the session facade. The receiving traits used by the original-wire law are reexported by the kernel through the Pack facade and replication codec. This is a static path/name review, not a proof of type correctness.

The existing `fixture_budget` in `🤝️job-driver/🦀️.rs` returns fuel 1 for every case except `synthetic-orbit`. Live `RunJob` now refuses a provisional or terminal camera accept until the remaining fuel covers its declared key-creation work; the current provisional key requires at least 26 units and the terminal key requires 25. Thus a successful short-orbit reconstruction run under that fixture budget can never enter those steps; repeated fresh one-unit turns do not accumulate fuel. The same issue can affect other newly funded warning actions. Preserve the one-unit law by making those actions resumable, or explicitly change and justify the minimum quantum if that is the intended contract.

The direct capture identity law uses the document frame roster, and its distinct source assertions are compatible with the new explicit capture identity. Existing serialized fixtures without a capture do not themselves establish an original photo mapping.
