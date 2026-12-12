# Reviewed qi browser source contract

The qi contract uses descriptor SHA-256 `5d8492691c5d3b4430159ee85200a02b3b43ebc5fca861779f72fc6c1cf8d8a7` and patch SHA-256 `579378d007162015baaec1dde4892f7186339c8b6e884351addb4a55573aa54c`. Its 28 paths, classifications, two House pins, and two geometry inputs are validated using the same reviewed rules as qe; earlier contracts remain present.

The added qi test failed before registration (run `20261211T022458161Z-78636-6a0ck5`). The stage, successor, and acceptance focused suites passed 31 tests and 69 expectations (run `20261211T022521417Z-79008-qlmaeg`), including the compiler cancellation checks. No build or publication was run.
