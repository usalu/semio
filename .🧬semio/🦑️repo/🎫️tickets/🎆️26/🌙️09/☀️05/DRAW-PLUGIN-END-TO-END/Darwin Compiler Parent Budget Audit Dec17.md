# Darwin Compiler Parent Budget Audit Dec17

Rust budget projection now admits the optional `darwinCompilerParent` partition only on macOS, including its observed receipt roster and capacity accounting. Linux and Windows continue to use nine partitions and reject an observed capacity for the inactive ID. The full authored declaration is schema-validated before platform projection.

Bounded run `20261217T104146276Z-4491-ghwpno` passed nine tests and 91 assertions across the neutral budget fixture and Fixed cleanup witnesses. The independent Ajv and SQLite check calculated ten partitions and 4,754,243,584 bytes headroom on macOS, and nine partitions with 21,934,112,768 bytes headroom on Linux and Windows. This proves the authored data and neutral fixture, not execution of Rust projection code.

The focused Rust test is written against explicit platform inputs but has not run: native compilation remains blocked by the compiler substrate. The existing `project_existing` test contract now uses the same extracted projection as production, fixing a net-zero case where opposing observed capacity changes had been discarded. Run `20261217T104333566Z-5593-96iwus` passed two neutral budget checks and 17 assertions; SQLite independently confirmed the opposing changes and preserved total. Rust execution remains unverified.
