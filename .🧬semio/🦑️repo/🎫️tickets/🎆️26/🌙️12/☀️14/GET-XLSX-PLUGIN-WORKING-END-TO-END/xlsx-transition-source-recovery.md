# Transition replay source recovery

Native run 20261229T142217906Z-95113-5u0jky on snapshot 3367d44b34a4 reported E0432 for TransitionCandidateResult and TransitionReplayCandidate at derived-replay/🦀️.rs:54 and two E0425 uses of semio_os_spr::ids::EDIT_MAXIMUM_BYTES at replay-probe/🦀️.rs:79 and 248. At inspection the latter two uses had already disappeared from the newer live provider; the root reexports still lacked definitions.

A fresh g1-m18 read showed the same derived root SHA d2d3eec458c6f223326087914edeb708fca45c2a070a66a8d801391686f7bffc and lifted caller SHA a2f5b5a4e9b8112ebc82a8cfa1ff8f4bf6c3e23edb2564660fedac0be8f95654 as local. Its provider differed only by the transition-candidate mount; its causal package root differed only by the transition-row-equivalence mount. The candidate binds the exact replay source, admission, row, revision and ledger authority, yields provisional comparison outcomes and reserves archive evidence to the caller. The causal comparator covers every current MutationEnvelope field and paged payload bytes. Current ordinary ready_demands/ready_work/ready, SPR type export, VCS reverse-cursor signatures and causal core were checked against this cohort. The peer comparator test uses neutral field cases, checks denied grants and uses SHA-256 payload checks. This is static compatibility review, not a compiled proof.

Six paths were claimed. Peer payload hashes and lengths were revalidated from the fresh mesh receipt; exact local root, lifted caller, provider, causal root, SPR, causal core and ordinary hashes were checked immediately before publication. Four absent files were staged on the same filesystem under ticket-generated storage and atomically linked absent-only, then staged entries were removed. The two existing files were changed only by the exact peer mount additions after another guard check; all six post-read hashes matched the peer. The derived root under another claim was not modified.

| Relative file | Bytes | SHA-256 |
| --- | ---: | --- |
| derived-replay/🔏️replay-probe/transition-candidate.rs | 13722 | 8f939f1b9ed50f63b6a7455e26bac8a32c688f8d9505e274ebe6e89f5c29c14d |
| replication/🔗️causal/transition-row-equivalence.rs | 6581 | ff0d7a0ff3e87d2cd7d3a58166a0fc70ef3d0fa69c8fbc35f59b11a601f312e9 |
| replication/🔗️causal/transition-row-equivalence-test.rs | 4244 | 70fc3d38ef11e99750f3c2d78f65e49be6a563187949b915f91a5140edf5b1fe |
| replication/🔗️causal/transition-row-equivalence.json | 692 | a3b5526c5616028fb9a61c5691b225e88c73171c5c2478c65ff83454809256f2 |
| replication causal package root | 763 | 244115863f70822194f67d1d74ae8004c28f2254b40d28d86dde98249a578057 |
| derived replay probe root | 19918 | 573019815310a1ba48bfc45f0d4358aa07e7cd09519693cc7643e1a70e1d5ba7 |

No matching peer build receipt was established. No native compile or test was started; both the recovered comparator tests and fresh release remain required.
