# Ordered workspace ignore candidates

Glob rules keep insertion order because the last matching positive or negative rule controls the answer. The Rust matcher formerly appended candidate rule indices for every observed byte sequence, sorted them, and removed duplicates before testing the patterns. It now sets one bit per candidate, visits the highest set bit first and retains full pattern verification. Repeated occurrences of the same sequence do not grow the candidate list.

A physical sealed source roster supplied a fixed sample. A captured copy of the active checkout's 613 non-comment root ignore rules was evaluated over 8,823 paths, including synthetic target descendants. The cut is a declared compiler selection and does not include the live root ignore file, so these inputs were captured separately. Seven alternating pairs produced byte-identical verdicts for all paths, including 469 ignored. Evaluation medians were 395.2 ms before and 246.0 ms after in the debug Rust probes. Full public checkouts include other traversal work and filesystem I/O.

The workspace unit suite passed 17 tests. The external JavaScript ignore package agreed on all 13 neutral vectors and 24 further precedence checks spanning bit 63, 64, 127 and later groups. The earlier CPU sample on the instrumented live tree included candidate sorting and pattern matching. No full-public speedup is attributed to this change yet.

[Paired benchmark](🗑️generated/routes/pattern-index-comparison.json) · [Probe source](benchmark-pattern-index.rs) · [Public inventory profile](filtered-tree-source.md)
