# WGPU Single-Line Diff Integration

The renderer recognizes a single insertion or removal above its quadratic cell budget, preserving exact line operations and one-based gutter numbers within the shared line and byte limits. The existing positional fallback remains for other oversized inputs.

The renderer test module checks a unique nonleading insertion and removal across 448 and 449 lines, all gutter coordinates, repeated-line ties, UTF-8 byte and line boundaries, and schema limit parity. The target and schema matched the staged manifest before integration. The schema include path resolves to the shared contract.

Native renderer tests have not run: repo exec reported insufficient host capacity and was cancelled. The staged JavaScript oracle does not prove that the integrated Rust module compiles or passes.

An isolated Rust test was prepared by extracting the live diff types, line number function, single-edit helper, diff function, and two actual renderer tests. A 768 MB `repo capacity run` request was cancelled after 10 seconds without admission: the active 2048 MB run and host reserves left -84 MB spare. No Rust compilation or test execution occurred.

On retry, a source-backed isolated Rust extraction compiled under a 768 MB repo capacity grant and ran under a 512 MB grant: both actual extracted tests passed (nonleading insertions/removals with gutters; repeated ties and UTF-8/line boundaries). Target SHA-256 `d13f27b34c41cf9cb5cdbd74b9deb3f97f5abce4d4d121ea7150ecb5d1c18741`; test module SHA-256 `820bbe400018e35152f98e6ef56819183bb67b2da0df839dd5addcecee531873`. This does not compile the full renderer or exercise its schema parity test.
