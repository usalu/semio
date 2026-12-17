# Release Compiler Cache Reuse

The replacement release made 347 recorded unit-cache lookups by 14:39 Europe/Berlin. All were misses. The prior producer recorded 593 lookups, with 589 misses and four local hits. The observations use the authored local history reader and the exact lanes; the query projected outcome counts and named reason categories. [Run 20261216T133946507Z-86687-lss24r]

The two cuts retain the same compiler metadata identity for Serde, Serde JSON, Memchr, and the repository TOML parser in the observed equivalent profiles. The optimized and build-script profiles correctly have separate identities. At 14:40, 325 out of 351 replacement keys exactly matched a prior lookup. A different checkout cut therefore does not account for most misses. [Runs 20261216T133814729Z-85010-xl4vkc and 20261216T134014232Z-87261-6dy2bg]

At 14:41, 331 replacement misses had the exact key of an earlier successful publication. Every one now had its own newly published entry. The eviction log proves 260 specific capacity removals after the earlier publication and before the replacement lookup. All 260 attempts subsequently recorded that the entry directory was absent. The removals included 168 collector, 89 admission guard, and three background guard decisions. The eviction contract retains at most 64 sorted unit keys per event, so the remaining keys do not have a recorded per-key explanation. For all 331 units, the newly published receipts recorded 975 seconds of summed compiler wall time and 680 seconds of process CPU time. Those sums measure recomputation, and they do not directly predict how much time a shorter release would save. [Runs 20261216T134103977Z-88391-41b2t6 and 20261216T134137705Z-89140-ntcfja]

At 14:43, 333 newly published units in the same joined sample referenced 1,185 unique recorded output objects totaling 476,059,728 bytes. An offline greedy model ranked units by summed observed compiler wall time per recorded output byte and deduplicated objects within each hypothetical budget.

| Recorded output limit | Units covered | Compiler wall time represented | Compiler CPU time represented |
| --- | ---: | ---: | ---: |
| 128 MiB | 183 | 552 s | 372 s |
| 256 MiB | 258 | 804 s | 554 s |
| 512 MiB | 333 | 979 s | 684 s |

This model omits dependency closure, streams, metadata overhead, intervening slot decisions, and actual physical backing use. It sizes a bounded experiment. It does not show measured release-time savings or authorize a reservation. The first proposed product change keeps the current protected set and capacity floors, and biases eligible eviction candidates in favor of lower measured recompute cost per freeable byte. [Run 20261216T134305774Z-91101-tznvpr]

The next development-speed experiment should compare independently held cuts with one controlled source edit. Measure existing and retained or prioritized cache reuse with the same physical hard floor, the same admitted build profile, and the same exact action-key and artifact validation. Record capacity choices by holder, saved compile time, bytes, and per-key outcome. Bound any claim by an existing storage budget and owned lifetime so it is reclaimed after completion, cancellation, or process death. Preserve an emergency reclaim path and keep all stale/unknown closures subject to normal collection. The cache policy and unit retention owner need an exact fixture before changing prune order or reserving production space.
