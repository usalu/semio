# Graph fleet switch preflight

`SEMIO_FLEET_GRAPH=off` makes `graphFleetSettingsV1` return no settings before remote cache resolution. The selected-exchange client, whole-generation gate, and owner-pool publisher use this resolver, so those code paths cannot construct their fleet graph client or publish through it. `SEMIO_GRAPH_FLEET_READ=off` separately returns immediately from stale-project fleet-first prefetch. Both are exact lowercase `off`. The existing `SEMIO_FLEET_FETCH=off` and `SEMIO_OFFLOAD=never` control different bootstrap and execution tiers and do not by themselves disable selected graph exchange.

This is read-only source verification, not a live retry verdict or a claim that unrelated fleet services are disabled. The local graph, normal admission, authenticated Hub test, and provenance requirements still apply.
