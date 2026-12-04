# Native Final Placement

The held offload policy supports `SEMIO_OFFLOAD=pin:<origin>` for every eligible unit; this selects an origin for an offer and is not an upfront reservation. A failed pin returns the `pin-failed` local fallback. `finals` only offers primary linked units, using distribute placement and fallback. Native-linked eligibility also requires the unit-cache native input portability proof. No supported final-only option was found that reserves a named compatible Mac worker upfront. A pinned retry must be a normal build and may still fall back; a worker identity and compatible toolchain/memory are not proven by a worker listing alone.

The active retained native launch remains unchanged.
