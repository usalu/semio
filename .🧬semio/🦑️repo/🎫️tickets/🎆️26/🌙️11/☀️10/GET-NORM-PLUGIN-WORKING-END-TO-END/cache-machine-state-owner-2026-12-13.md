# Cache Machine State Owner

The machine budget lists every storage partition and refuses an orphan. The state partition was already declared in the storage budget (1% host share, 2 GiB logical capacity) and aggregate ledger as owner-retained persistent development state, but had no machine store. The machine-store policy now accounts for it with one-percent weight, a 256 MiB floor and `protected: true`; the weight is taken from loose storage. Protection prevents eviction and image resizing, while retaining its footprint in capacity accounting.

The language-neutral `🔣️state.json` case asserts that state is protected under pressure. Before the change the focused suite failed with the orphan error (20261213T054422284Z-47019-qstguv); after it the full machine suite passed 16 tests including Ajv schema agreement and 400 independently evaluated Python exact-rational cases (20261213T054434692Z-47162-jhh1xw).

The requested `repo cache gc --dry-run --reclaim=2GiB --json` still failed with the original orphan error (20261213T054441405Z-47282-hle4ny), even though the direct authored-source tests pass. The repository build invocation uses admitted, immutable source closures; its executing policy is therefore not yet proven to contain the repaired source. Closure convergence requires separate investigation. No mutable GC was run and no cache lanes were touched.
