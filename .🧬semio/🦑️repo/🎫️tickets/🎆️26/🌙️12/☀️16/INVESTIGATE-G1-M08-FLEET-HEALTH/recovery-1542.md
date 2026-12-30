# G1 M08 Recovery, 15:42

The replica remains live and continues applying changes; status recorded 132,091 pending incoming paths. A direct live sidecar import fails because createPressureCheckpointsV2 is missing locally. The read-only fleet gate reported the g1-server version of pressure-checkpoint/🟦️.ts as sha256 5ffbcef445c76969b5c8503e5a44a464cf02a7dab717bd322f689324d0d6f350, 5,297 bytes. The local version was 6438cf2c01634edf797c9ea5dca60243afbc248737c546a6589a2cc8d5d818cf, 4,473 bytes, and did not contain that export. This confirms a specific live-code mismatch while catch-up is in progress; neither version was overwritten by this investigation.

After the replica applies the server version, rerun the live sidecar import and readiness check. Continue to preserve local lost/conflict records, and investigate the incomplete sealed fallback if the role still cannot start.
