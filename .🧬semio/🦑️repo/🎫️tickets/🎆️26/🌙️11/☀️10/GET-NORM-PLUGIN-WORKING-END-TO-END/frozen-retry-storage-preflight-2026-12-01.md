# Frozen Retry Storage Preflight

## Lane and reuse

The prior compiler lane `p9df310` is no longer at its normal path. A `.relayout-p9df310` directory remains, containing 5.8 GiB including compiler resources and a partial WASI prototype directory; this name alone does not establish who moved it or whether its contents are safe to reuse. The recorded scoped collection explicitly removed an old test sandbox after the failed run, and the failure log reports its immediate ENOSPC recovery cleaned zero lanes and zero build units. Those records do not prove intentional eviction of this particular lane. The active retry uses `p12feba`; its disk planner reports only 1 MiB already present of b0's predicted 32,672 MiB. At 2.5 minutes the progress reported 79 units and zero reuse, so there is no evidence yet of a useful unit-cache hit. This early observation does not prove subsequent remote or local hits are impossible.

## Space failure

The failed run logged ENOSPC during Energy linked-output copying and Structural transpile writes while its compiler-image report still showed roughly 15 GiB free; the raw error lacks the failing destination filesystem and backing-volume measurement at the instant of failure. The compiler image is an APFS mounted image, and its reported internal free space is not by itself proof that its backing sparse image or host volume could allocate more physical blocks; simultaneous allocations, image limits, quotas or another output filesystem can also produce this symptom. The exact cause is unproven from these logs. The recorded linked staging fix uses copy-on-write cloning when supported, with normal exclusive-copy fallback; it can reduce duplicate physical writes but is not a guarantee of space. The later observation is not the failure-time state: currently `df` reports the Rust mount as 55 GiB with 38 GiB available and the host data volume also 38 GiB available, with ample inodes. The failed run reported a 103 GiB image before subsequent cleanup/relayout, so those figures are not interchangeable.

## Relevant source preflight

The latest retry unit graph lists 1,586 unique snapshot crate-root paths. Comparing live metadata with the snapshot receipt time identified four candidate roots; direct SHA-256 on just those files confirms all four differ:

- `🧰️framework/🔨️modules/◻️2d/🧱️regions/🦀️.rs`
- `🧰️framework/🔨️modules/🌱️value/🎟️control/🧬️contract/📏️physical/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️paged-one-item/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🚪️open/🏭️operation/🦀️.rs`

All are selected graph roots, so the frozen output cannot be assumed current. This metadata filter is only a negative preflight: copied snapshot timestamps are not comparable to live timestamps, changes can preserve metadata, and roots exclude submodules, build resources and includes. Exact receipt-bound source closure and the production source verdict after publication are still required. No caches were modified and no build or broad hash was run.
