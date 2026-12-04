# Affected-project workspace patterns

The Rust affected-project worker now handles Unicode single-character wildcards, bracket classes, ranges and negated patterns. The previous worker refused these patterns and sent the whole request to the script planner. The maintained neutral corpus includes 13 pattern cases. Nested braces still use the existing fallback.

The task-model library passed all 15 tests. The independent matrix compared the linked worker against pinned Bun Glob.match across 231 patterns and 163 paths. All 37,653 comparisons matched. The maintained admitted-worker test passed 68 assertions, including a graph of 8,000 projects, 7,999 edges and 2,001 changed files. That graph took 151 ms on this host. Twelve unrelated tests were filtered in this focused run.

The matrix runner is verify-affected-glob-matrix.py. The public affected command still depends on the retained parent for command admission. These results qualify the worker in a development binary.
