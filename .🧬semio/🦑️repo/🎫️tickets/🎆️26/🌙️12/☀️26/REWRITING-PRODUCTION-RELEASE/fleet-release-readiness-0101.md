# Fleet release readiness at 01:01 UTC

The repository fleet host report listed two free hosts, g1-m01 and g1-m12, with no executable worker state and a receive-only finding. g1-m14 and g1-m16 refused work for lack of headroom. g1-m17 was busy, reported an active execution, and had a receive-only finding. No worker reported an accepting execution state. The original local descriptor publication remains at top execution priority. No remote build or duplicate producer was started.

The 01:49 UTC refresh again found no accepting worker. g1-m01 and g1-m12 still lacked executable worker state. g1-m14, g1-m16 and g1-m17 all reported refusal for insufficient headroom. The local descriptor build remained the only release producer.

The 02:58 UTC refresh found no accepting worker. g1-m12 was the only free host and still lacked an executable worker state. g1-m14 and g1-m16 reported refusal, and g1-m17 was busy with one active execution and nine queued. The local execution remained the only producer for this release.
