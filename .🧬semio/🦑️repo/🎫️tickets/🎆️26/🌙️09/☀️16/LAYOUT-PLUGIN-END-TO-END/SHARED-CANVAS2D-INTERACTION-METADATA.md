# Shared Canvas2d Interaction Metadata

Canvas2d layer records now carry the same gumball metadata type as the native interaction host. The config, selection, gestures and coordinates have one owned Rust wire representation in the shared scene-plane crate. Scene-state and the native host import that representation. The shape nests the previously published gumball schema under the layer contract and retains the native host's current metadata projection until typed publication replaces its JSON read.

The neutral fixture includes active live dispatch, ordered selection IDs, all four action names, an affine model-to-layer transform and body geometry. Ajv validated the shared layer and host schema against the same authored metadata and refused four invalid inputs in `20261212T173319803Z-8181-agu5zr`. The corrected Rust run `20261212T173606017Z-11329-i6lqji` passed the three shared layer tests, including interaction metadata, conditional readiness and controlled ownership. Native scene-state renderer check `20261212T173537956Z-9970-ezc2xd` remains live.

The initial native renderer recheck exposed the transport type missing from the first-party replication facade as well as from SPR. The public frame reexports now expose the same `OriginalErrorCode` type as the canonical server-frame definition, without changing its wire representation or interpretation. The live renderer check above uses that source.

The exact signed Layout cut still builds its descriptor emitter. No signed browser flight or typed painter publication has been verified.
