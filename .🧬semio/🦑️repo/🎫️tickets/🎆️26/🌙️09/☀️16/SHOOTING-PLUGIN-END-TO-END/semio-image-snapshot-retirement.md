# Semio image snapshot retirement

Managed React cut `9e1f4b1f829f` failed because the SQLite reconstruction prefix owns `Option<SemioImageSnapshot>` and derives `RetireOwned`, while the image snapshot and its nested colorspace, frame and metadata types did not implement that trait. The captured files and corresponding live files were byte-identical before the repair.

The four image schema types now use the existing field-composing `RetireOwned` derive, as sibling artifact snapshots do. This retains the original bounded retirement mechanism for pixel vectors, optional ICC bytes and metadata strings. A Rust regression totals the demo image's actual owned capacities and checks its cold retirement quote and release.

The existing language-neutral image SQLite tests pass: five tests and 70 assertions, including independent SQLite queries, controlled-data and cancellation cases. The new Rust test has not yet been compiled; no warm image crate target was available without competing with active managed builds. The next managed compile is the required Rust verification.
