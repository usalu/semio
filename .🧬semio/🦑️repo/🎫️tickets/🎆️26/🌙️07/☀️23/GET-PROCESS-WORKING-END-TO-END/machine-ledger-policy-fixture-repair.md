# Machine ledger policy fixture repair

The focused machine-ledger test inputs now accommodate the declared Darwin compiler-parent floor and the current host reserve. The 27 GiB free fixture expects pressure and eviction; the existing independent exact-rational oracle confirms both. Production allocation and reserve policy were not changed.

`SEMIO_REPO_SELF_REINSTALL=off SEMIO_LANGUAGE=en repo capacity run --memory=256 -- bun test ./<machine-ledger-test>` passed all 16 tests and 14,476 assertions, including the 400-case independent oracle comparison.
