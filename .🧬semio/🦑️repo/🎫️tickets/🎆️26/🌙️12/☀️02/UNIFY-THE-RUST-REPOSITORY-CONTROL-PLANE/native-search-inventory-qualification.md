# Native Rust Search and Query Acquisition

The current full-checkout actor spent all 1,516 early and 1,970 later main-thread samples inside the fused filesystem inventory. Directory open and enumeration accounted for 938 and 878 leaf samples in those windows. The separate physical probe enumerated the same 153,078 checkout directories in all six runs. Median enumeration was 12.73 seconds serially and 5.36 seconds with four workers. The probe measured directory enumeration without search record construction or rendering. [Current actor samples](native-search-query-audit.md) · [Physical probe timings](🗑️generated/routes/search-inventory-enum-real.log)

Whole-root tree acquisition now distributes disjoint subtrees across at most four workers within a bounded handoff. The repository context still constructs entity records on its caller and sorts files and folders by their paths before tree assembly. Scoped traversal keeps the existing lexical visitor. Directory pruning requires a covering ignore glob that consumes every descendant and comes after the last valid inclusion rule. The existing matcher, section and definition parsing, and tree assembly are shared by both actors.

## Public fixture results

The authored fixture had 4,608 visible standards leaf directories and 48 ignored leaves. The mixed fixture increased the ignored portion to 2,048 leaves. Both public comparison executables are frozen local Rust development builds. The serial comparison already included the ignore-pruning change. Its executable SHA-256 was `948a144615bffe75257aa6e707db477a3fcb85c4299ff2573d9467c1115028cb`. The parallel executable SHA-256 was `76079a0abb833a5d7796e33a9cc598ca8a9a9e989e1192ba16fa9c3d94dc89eb`. The neutral, generated fixture used one warmup and seven measured alternating comparisons for each of eight cases. Every pair had identical stdout bytes.

| Public command | Fixture | Serial elapsed | Parallel elapsed | Serial paths | Parallel paths |
| --- | --- | ---: | ---: | ---: | ---: |
| English fuzzy search | Authored standards | 331.1 ms | 178.2 ms | 310.5 ms | 151.8 ms |
| German query for a definition | Authored standards | 344.1 ms | 194.3 ms | 293.6 ms | 141.5 ms |
| English fuzzy search | Mixed checkout | 508.8 ms | 216.1 ms | 488.2 ms | 190.3 ms |
| German query for a definition | Mixed checkout | 352.3 ms | 192.5 ms | 301.5 ms | 143.2 ms |

The paired scoped queries and the ignored parent containing a re-included file also returned identical bytes. Median scoped invocations were 8.6–15.0 ms across both actors. The older sampled actor and the serial pruning candidate returned identical bytes for the same eight smaller fixture cases. Noise in that earlier fixture run limits the pruning-only latency comparison. [Paired receipt](🗑️generated/routes/search-inventory-public-parallel-verified.json) · [Public driver](benchmark-search-inventory-public.py) · [Earlier pruning comparison](🗑️generated/routes/search-inventory-public-prune-first.json)

## Regression and cancellation

The new neutral inventory contract failed on the preceding implementation because the operation was missing. The completed codebase suite passed 36 tests, including scope, eligibility and cancellation. The workspace passed 18 tests. Minimatch independently verified all 18 path verdicts from the nine neutral ignore examples, including ordered negations and wildcard depth. On the shared checkout, the parallel public search was still acquiring after two seconds. SIGINT reaped that process in 1.65 ms with no partial stdout. [Codebase regression](🗑️generated/search-inventory-parallel-green.log) · [Workspace regression](🗑️generated/search-inventory-workspace.log) · [Minimatch oracle](🗑️generated/routes/search-inventory-ignore-oracle.log) · [Public cancellation](🗑️generated/routes/search-inventory-public-cancel.json)

## Shared checkout confirmation

Two alternating pairs of the public negative search on the live shared checkout returned the same empty-tree JSON digest. Median elapsed time went from 35.59 to 17.93 seconds. The path acquisition phase went from 28.64 to 10.21 seconds. These four runs used the same two retained development actors and the ordinary capacity gate. The source checkout was shared and active during the measurements. [Shared checkout timings](🗑️generated/routes/search-inventory-public-checkout.json) · [Checkout benchmark](benchmark-search-inventory-checkout.py)
