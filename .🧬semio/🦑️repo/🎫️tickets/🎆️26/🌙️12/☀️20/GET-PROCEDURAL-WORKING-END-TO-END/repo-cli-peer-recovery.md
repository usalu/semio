# Repo CLI peer recovery

Peer g1-m04 manifest receipt `20261220T101303931Z-23333-vdve4y`; fetched content was SHA-256 verified before exclusive creation.

- graph-reset: `c56422d9a497cea9b49ad72995a1d7462350b6308527dc8db20205562ccb7b24`
- mesh-ensure: `ba61df8ab0474671c7ea9b3fed7b70763d59e57259a6a28f071d4218db200176`
- test-rust-command: `fb454a70e249a84aededd235bc41bb45fcefe26485b2226752ef418961a31513`
- resident-client: `1f98008b5fc9286c740d77cd3339b9bd072388fc03963e9392671acc99e9d1a6`

Peer root receipt `20261220T101327837Z-23728-ckdc3p`: SHA-verified authored root files adopted only after the live bytes matched baseline cut `49057d1cb8cd` immediately before each write. Diffs implement the corresponding crate split.

Resident status peer receipt `20261220T101404989Z-24086-q0041g` had SHA-256 `5d41cd5b33525180d3061f1f138b232c8aea77071d6a26ac7f41e3dab3d9f6a1`; live status differed from baseline and was preserved. The peer status declares `client/🚀️start/🦀️.rs`, which was absent on that peer. The recovered resident root exports `status::start` and the incomplete split requires owner coordination before it can compile. No heavy build was run.
