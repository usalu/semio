# Paged operator assembly and replay

Replace now assembles its edited page directly into the existing fallible paged operator list and passes that list to the page-content mutation. Cold replay also appends unchanged and inserted operators directly into paged storage after validating that every splice fits the base. This avoids an intermediate contiguous vector of every operator. Invalid ranges still refuse the entire mutation.

The content digest uses the same canonical array framing and the same per-operator writer, feeding each operator to the existing SHA-256 implementation. The exact Rust parity fixture compares with the previous whole-array write, including empty content, numbers, Unicode, escaped characters, nested operands and a multi-leaf sequence. Two independent runtimes agree on five neutral framing vectors. [Framing oracle](PDF-PAGE-CONTENT-JSON-FRAMING.md)

Splice generation also keeps only bounded lookahead at a divergence. The matching rule still tries the least total change first, prefers the smaller removal on a tie, checks at most three following operators and falls back beyond the 512-operator reach. The cache for each side covers at most 515 references. The native regression checks both sides of that cutoff. Seven independent replay cases and nine explicit plus 1,000 seeded resync cases passed. [Replay oracle](PDF-PAGE-SPLICE-NEUTRAL.md) [Resynchronization oracle](CONTENT-RESYNC-ORACLE.md)

Pinned Rust parsed the actual changed modules and type-checked extracted assembly, digest, diff and replay functions. The new native comparisons still require real test execution. These changes do not bound an individual operator's serialized payload or make the entire bulk mutation cancellable. [Paged assembly check](REPLACE-LINEAR-PAGED-HARNESS.md)
