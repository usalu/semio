# Flat-wall opening candidate sn

The staged `sn` candidate derives from exact `sl` and changes only the IFC wall owner and its unit test. The shared emitter preserves authored opening product, void/fill relationships, placement, reveal, type, containment and explicit warm quantities. The planar path receives its frame facts and quantity from the caller and refuses attached walls, whose lifted envelopes need their original inference. It deliberately does not validate whether a cut is inside the wall.

The added House comparison covers both IFC schemas, each eligible opening and a deliberately out-of-bounds offset, comparing emitted Part21 and quantity/ownership events. It has not been compiled or run under the current resource hold. The authored frame facts are a future integration dependency; no mounted execution is claimed.

Patch SHA-256 `d2860dcca50fb32da0cf4b906ccb9a3d178c318be6ff5bb03cb20f04fe3d9284`; descriptor SHA-256 `d2a0ff644d2a40b03fc7f5e2f8a541254ee57851cf40c179500be0a507833587`. Exact preimage/postimage reconstruction passed in `20261211T040747637Z-72298-rz6mb0`; Rust syntax parsing passed in `20261211T040804416Z-72539-e5xqaq`; read-only `git apply --check` passed in `20261211T040804425Z-72540-deyktj`. These checks are not a Rust typecheck or an independent IFC oracle.
