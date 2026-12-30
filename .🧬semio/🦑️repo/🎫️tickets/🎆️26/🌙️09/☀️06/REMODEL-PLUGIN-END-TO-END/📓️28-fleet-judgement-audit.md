# 🧭 Fleet divergence judgement audit

No documented independent refresh API was found. `fleetCheckoutReplicaV1` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧭️replica/🟦️.ts` maintains `divergedMemo` within its instance. `headDiverged` reads published fleet evidence with a bounded `fleetManifestDivergedOriginsV1` call and uses only a recent complete local judgement if the read fails. Named selection still calls the same inspection. A separate status or report cannot populate this instance-local memo.

The trust-preserving route is to restore responsive access to the authoritative `/Volumes/semio-store` and retry the actual fleet request, which reads the evidence itself. The authoritative read scans published attestations and, when indicated, heads and retirements. No command was run to mutate or refresh fleet state, and no new network call was made.
