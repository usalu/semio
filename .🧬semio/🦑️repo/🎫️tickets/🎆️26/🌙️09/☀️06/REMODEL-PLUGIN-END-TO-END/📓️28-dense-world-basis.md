# Share the reference basis across dense stereo source views

PatchMatch creates a reference context when it advances initialization or propagation. Within that context, each source used to transform the reference origin and three axis endpoints into world space again before applying its own camera pose. The real context now transforms the four points once and reuses them in the original order. It retains the existing source limit, source order, per-source operations, stencil, and evaluation precision. The basis is temporary stack storage. An empty source list skips the basis.

The isolated actual-source hunk failed the three-source vector at 12 world transforms against the independent SQLite count of 4. It passed all four neutral vectors after the change, with source translations and each rotation column bit-for-bit equal to the prior arithmetic. The isolated test has a deterministic transform stand-in. The registered dense Rust unit also consumes the same fixture and compares the real SE(3) camera transforms against the former operation order. The full crate and a current native browser workload were not run.

This removes repeated per-source reference transforms in each context. It has no demonstrated wall-clock effect on the 36-photo reconstruction and does not change or establish the saved reopen deadline.
