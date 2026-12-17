# Hub cache reclaim ingress

At 15:14 UTC, the registered cache dry run could not promote its live ledger entry. The source capture found a missing cache-gc relink module, and the launcher used the earlier sealed ledger. A read-only diff identified a single newly added dynamic import branch dependent on that missing source. The existing linked-image policy keeps the image while a live checkout link points into it. I removed the incomplete relink branch and retained that linked-image path.

The managed dry run initialized the cache owner and returned its plan successfully in `20261210T152046505Z-63189-efigvz`. It would consider whole image retirement as well as compaction, so I did not run it as a mutation. The idle owner passed nine tests and 42 assertions in `20261210T152046505Z-63190-q7zgo2`, with the independent Python retirement/compaction model and contention on a disposable disk image. The previous retired/undeclared cache plan found no eligible loose bytes. No live lease or cache generation was removed.

Changed `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/⌨️command/🟦️.ts`.

## Managed reclaim outcome

The later warden pass reported 6.28 GiB of measured space recovered, with overall outcome failed. The sampled volume moved from roughly 18.74 GiB available to the 24 GiB range and pressure classification returned to soft. The exact terminal failure is separate from the measured bytes. The earlier attempts alternated host and image scopes. Current policy subtracts growth lookahead before choosing a pressure level, and the existing backoff law deliberately relaxes cooldown when the observed host loses any bytes. During the post-reclaim sample, memory pressure was warn with approximately 3,212 MB kernel available and negative managed spare. The fresh authenticated Hub release needs a 3,072 MB opening grant and has no active native worker.
