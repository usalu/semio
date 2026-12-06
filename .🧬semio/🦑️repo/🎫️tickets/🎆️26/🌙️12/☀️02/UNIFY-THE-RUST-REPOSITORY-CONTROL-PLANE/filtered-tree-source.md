# Filtered tree source acquisition

The Rust public tree and list paths now project the selected kinds before acquiring data. A goal/ticket view reads the goal and ticket aggregates because nesting depends on both. File ancestry can appear under technologies and bundles, so file selections still acquire that hierarchy. Search uses the complete document tree because a visible child can match through a parent. An explicit path scope continues to exclude repository-wide aggregates.

Six public comparisons used the same populated fixture, three alternating pairs each, against the independently frozen 023e70 and ba9ddc processes. Every stdout byte matched. The test verifies returned kinds and positive labels. A separate public fixture used Ajv and checked two selected-root bundle identities, including the bundle-only projection. It passed 15 assertions.

| Public tree arguments | Prior median, ms | Candidate median, ms |
|---|---:|---:|
| `--only-goal` | 469.3 | 9.3 |
| `--only-ticket` | 459.9 | 9.8 |
| `--only-goal --only-ticket` | 459.8 | 8.9 |
| `--only-goal --scope work/alpha` | 10.2 | 8.5 |
| `--only-file --scope work/alpha/top.rs` | 11.6 | 10.7 |
| `--only-goal parent` | 991.7 | 398.4 |

These measurements include simultaneous inventory and search improvements. The public goal/ticket-only fixture has over 10,800 sibling files. The full-checkout release case remains separate.

[Reproducer](verify-kind-projections.py) · [Raw receipts](🗑️generated/routes/kind-projections-paired.json) · [Scoped source](scoped-tree-projection.md)

## Borrowed source records and public phase profiling

The Rust tree source now borrows its already-loaded collections. Sorting uses references to records. A separate frozen actor emitted identical public output for 10,804 independently checked files in all five interleaved pairs. Prior and candidate elapsed medians were 312.8 and 309.5 ms. Median host peak resident sizes were 65,617,920 and 66,650,112 bytes. These measurements establish output parity and do not show a meaningful end-to-end speed or peak-memory improvement from borrowing alone.

The Rust CLI now shares one query projection function across tree, list and search. It releases source records after assembly. Opt-in profiling reports source acquisition, technology and file acquisition, tree assembly, search and filtering. A public regression failed on the preceding executable because it reported only dispatcher phases and passed on 6ffc91d3f2ef (22 assertions including earlier root and bundle checks).

[Borrowed inventory comparison](🗑️generated/routes/borrowed-tree-inventory.json) · [Public profiling fixture](🗑️generated/routes/tree-profile-green.log)

A full shared-checkout negative search on the instrumented development actor took 47.75 s and emitted the empty root. Source acquisition took 43.48 s, including 41.04 s in path inventory and 0.114 s in technology acquisition. Assembly took 0.894 s, search 1.841 s and final filtering under 1 ms. The same query's output hash matched the previous combined actor. A later three-second independent stack sample during inventory included directory enumeration, path glob candidate selection and sorting. These are development builds on a changing checkout. The phase profile is the basis for investigating inventory ahead of additional fuzzy-search tuning.

The registered macOS release 5aaddb279f60, which predates the later search and directory-projection patches, completed the same full live-checkout negative query in 23.03 seconds. This is a separate optimized-build measurement with different scheduling conditions. [Release observation](🗑️generated/routes/full-tree-5aadd-optimized.json)
