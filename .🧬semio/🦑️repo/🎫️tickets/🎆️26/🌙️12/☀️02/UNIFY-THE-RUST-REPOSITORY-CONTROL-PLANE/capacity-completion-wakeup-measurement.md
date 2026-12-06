# Public capacity completion wakeup measurement

The same frozen `c3d46c7477f9` CLI and actual ledger initializer ran the same public `capacity run --memory=64 --cpu=1 -- <same repo> --version` workload in private recognized and unmarked stores, with independent schedulers, one first and three warm alternating pairs per language. The earlier baseline is the c3d46 side of `capacity-selected-schema-benchmark.json`; the new run used the updated live TS scheduler completion wakeup and `capacity-completion-wakeup-benchmark.json`. Both verified exact stdout within each language, successful exit and retired grants. No shared gate was changed.

| Language | Recognized store | Earlier warm median (range), ms | New warm median (range), ms |
| --- | --- | ---: | ---: |
| en | native | 737.62 (687.02–1,273.05) | 323.26 (322.49–332.43) |
| de | native | 790.53 (781.63–810.17) | 316.41 (316.17–334.90) |

New first native runs were 517.54 ms EN and 325.78 ms DE; first means new private store, not cold OS cache. New unmarked retained warm medians were 322.32 ms EN and 306.79 ms DE. Pooled six-sample inclusive `tool.capacity` profile median moved 534.7 → 168.4 ms. Native prepare medians were 48.9 → 47.35 ms, admission 10.25 → 8.75 ms, child 10.55 → 9.7 ms, and sampling 0.2 → 0.2 ms. Spans are nested and are not additive.

These are small non-simultaneous samples on a shared host, not a controlled source-sealed causal experiment. The CLI binary was frozen, but the TS front door is live; its scheduler ticket source SHA-256 observed immediately after the new run was `13477781bbf4d8df2e5e2c92e17c85a813b0a85677363a181e4525b0746db8e3` and was not checked throughout either run. After the run the host exposed 10 logical CPUs, load averages 4.98/5.98/7.25, and 2,028,965,888 bytes free; those are post-run readings, not a resource reservation or continuous trace. Earlier measurements ran under different host conditions. The new tool and raw samples remain ticket-local as `benchmark-capacity-completion-wakeup.py` and `🗑️generated/routes/capacity-completion-wakeup-benchmark.json`.
