# Escrow Handback Readiness

The held browser build reported E0599 for `OriginalReturnEscrowTable::awaits_handback`. The live context still called that method and the live table did not define it. The held cut cannot incorporate subsequent live edits.

Added the predicate to `🧰️framework/🔨️modules/🧵️job/📬️outcome/📦️builder/🪙️return-escrow/🦀️.rs`. It witnesses a settled row that either lacks acknowledgement or is still protected by the borrowed snapshot's tombstone bit. Live rows and a borrowed snapshot with an empty tombstone mask do not imply that handback frees capacity. Two native tests cover unacknowledged, acknowledged, borrowed and reclaimed settled rows and a full live table with an empty borrowed mask.

`repo test-rust` was invoked for the first focused test. It launched sealed source promotions before running the test; no held browser or Hub run was cancelled or replayed. A completed native test or live Cargo check has not yet been observed, so live compilation is not yet verified.

## Bounded verification follow-up

Focused `repo test-rust` session 88692, run `20261216T140912528Z-6584-arqios`, ended exit 1 without executing the test: the installed repo binary has a stale Cargo contract. No reinstall or additional Cargo invocation was started.

Added the language-neutral `🪙️return-escrow/handback.tsv` with eleven free, staged, active, and settled row cases covering acknowledgements and absent, empty, and matching borrowed masks. The Rust test `handback_matches_neutral_cases` consumes the fixture. The retained ticket script `escrow-handback-oracle.py` independently evaluates every fixture case with SQLite; `repo tools exec --light python3` passed all eleven cases (run `20261216T141239814Z-9688-9afrs6`). The Rust fixture test and the live Cargo build remain unverified due to the unavailable Cargo ingress.

The fresh browser cut `e74fb286997464f44acfb3d8fa2d5dd9cfd514050bb5b741589802a10782a6aa` contains the repaired method. In that run, Cargo emitted `compiler-artifact` for `semio_framework_job_context_step` with `fresh:false`, the Rust source under that exact held root, and `.rlib` and `.rmeta` artifacts in the governed `q7134ea` lane. This clears the earlier E0599 in the real browser build. The separate Rust unit-test request remains unexecuted, and the complete browser and Hub acceptance gates remain pending.
