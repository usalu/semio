# Held compiler offload machine state

The observed signed held compiler could not read local fleet facts, while the live checkout had fresh facts. Offload session selection uses SEMIO_UNIT_CACHE_WORKSPACE_ROOT before the environment workspace and passes it to endpoint and cache resolvers. The facts resolver reads machinePathV1(root, .cache/f/cache-facts.json). Refresh and group resolution read .cache/f/machine.json; signing identity uses .cache/f/identity; cache-client counters use .cache/f/remote-cache-client. The shared machine-state protocol currently maps only .cache/b/l,c,r,t,d,p through SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT.

The retained playground overlay owner rechecks its held source before and after the callback and constructs a child environment with the overlay as workspace and the original as snapshot live root. It is not yet established that the actual Cargo wrapper inherits this root or that every signing and receipt path resolves correctly. Absence of fleet facts is not proof of an intentionally sealed offload boundary or sufficient proof for a facts-only redirect.

For review, a possible narrow repair is to map only authenticated machine-state paths needed by the fleet client through the existing canonical snapshot live-root mapping, preserving the held source root and identity verification. Tests must cover TS and Rust path parity, genuine held overlay, endpoint/facts/signing and receipt checks, and refusal to sign for foreign endpoints. No facts, identity material, source, or running process was modified.

Evidence: 20261220T194639503Z-27240-kcjrmt, 20261220T194704801Z-29568-02go6a, 20261220T194718678Z-30956-lr8h0i, 20261220T194726998Z-31801-i8djg8, 20261220T194756707Z-34632-5j4g6v.
