# Borrowed path elements

The Rust identity library now returns path base names and extensions borrowed from the input. Reading the path backwards resolves trailing parent components without allocating or cleaning every ancestor. A returned root, unresolved parent or current directory uses a static string. Callers allocate only when a stored record owns the name.

The shared fixture covers slash and backslash separators, Unicode, dotfiles, rooted and relative paths, trailing parents, repeated separators and empty input. Both the preceding and changed implementation passed the fixture. The changed implementation also agreed with an independent Python POSIX normalization oracle for 48,037 paths. The differential included the physical inventory sample and exhaustive short path combinations.

Five alternating public CLI pairs on 10,804 files produced identical JSON. The prior median was 392.5 ms and the candidate median was 359.3 ms. Peak resident memory was about 61.6 MB for both. The functioning linked candidate was 7074da5f0534. A separate follow-up caches the normalized root prefix and borrows ordinary relative paths during exclusion checks. Codebase and workspace suites passed. On five alternating public runs over 10,804 files, the median fell from 504.80 to 391.69 ms. The output digest matched, and peak RSS fell from 63,340,544 to 61,915,136 bytes. [Measurements](🗑️generated/routes/tree-normalized-dense.json)

[Public measurements](🗑️generated/routes/tree-path-elements-dense.json) · [Independent oracle](verify-path-elements.py) · [Path fixture results](🗑️generated/routes/path-elements-oracle.json)
