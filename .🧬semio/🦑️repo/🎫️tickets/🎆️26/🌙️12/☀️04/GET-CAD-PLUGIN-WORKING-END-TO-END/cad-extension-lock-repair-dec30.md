# Four CAD extension lock updates

The Energy registered model run on retained cut `3a11debd95c5` failed in `cargo fetch --locked` with status 101. The four extension lock files, workspace manifests and component manifests were byte-identical across `f6c87c771917`, `3a11debd95c5` and the live paths before repair. The newer cut included an upstream `semio-os-store-engine-derived` manifest change that adds `semio-framework-replication-ids`. The cut's extension locks still lacked that edge. The live tree subsequently split media ingress into `semio-plugin-decl-media-ingress`, introducing a second independent cause of drift for the next cut.

The existing comparator reproduced two missing edges, three stale edges and one missing package in each live lock before editing. The same three package records were then updated in all four live locks.

- `semio-os-store-engine-derived` now depends directly on `semio-framework-replication-ids`.
- `semio-plugin-decl-media` now depends on `semio-plugin-decl-media-ingress` in place of its three moved hash, replication ingress and persistent value dependencies.
- The new external workspace path package row is `semio-plugin-decl-media-ingress` version `0.1.0`, containing its six normal dependencies. Its dev-only `serde_json` stays out of these four workspaces' rows. The already-current root and Hub workspaces have a separate, directly owned or otherwise independently resolved record with that edge.

The post-edit independent TOML/SQLite check verified all 63 third-party package records per lock, including checksums and dependency fields. It checked the exact changed package records against the frozen baseline. The established path-closure and feature-edge auditors reported no remaining discrepancies in any lock. Evidence run `20261230T030238143Z-70294-2vrmyi`. The initial failing comparator is `20261230T030153593Z-67846-ilmrae`.

| Component | SHA-256 |
| --- | --- |
| Energy | `b0ea3e6ea706d4b3d3c5cb8316c189022ff8cec2eb068b0837301bdab3acec24` |
| Shape | `64b4c182ff184c7c4be600cb6729bbf350acf537ef53b9f985a24aeb522b1bc7` |
| Structure | `fa8f2d5c82e6c54c5351eeffb1b0e26efa2629f34393870e84c4a9dd5f4e11d4` |
| Building | `b1d34049272eda5ca57143002dda0345344243283c5d8164e7f90e5c1f51e4c9` |

A direct registered Cargo executable metadata query was refused before resolution because it requires the managed compiler ingress. The host then had −1,124 MiB of managed headroom, so an additional managed resolver was not queued. The retained cut and Hub were untouched, and no build or snapshot was started.


## Strict managed settlement at 04:13 UTC

The scoped managed settlement with the mounted registry issued `/Users/ueli/.l/3f08/c/2c8b3eb6bde3`, digest `2c8b3eb6bde38847e42b73fe65727711694c0619f88e33f93cd938d727e2dba6`. Relative to both live and old cut `2eafbf072fdf`, each of the four settled extension locks has a single semantic edge change. `semio-plugin-decl-views` now depends directly on the existing `semio-plugin-window-transient` row. Cargo also canonically reordered the unchanged `semio-plugin-decl-media-ingress` stanza after `semio-plugin-decl-media-export-retirement`. Reversing those two changes reconstructs the earlier bytes exactly.

Both endpoint manifests and all eight selected extension workspace and member manifests were verified byte-identical between live and the strict cut. The existing path closure comparator reproduced the single missing edge for each extension before the edit (`20261230T041420264Z-40318-bgf9qw`). A guarded update adopted each frozen lock after rechecking the live lock and paired manifests (`20261230T041458188Z-49849-lcnv51)). All four exact locks, path closure and feature closure checks then passed. Independent TOML plus SQLite comparison verified that all 63 third-party records per extension and all 772 Hub records match across the previous cut, strict cut and live (`20261230T041515337Z-54251-tns5t5`).

| Component | Settled lock SHA-256 |
| --- | --- |
| Core (Hub) | `554ba30880dbad56cfbcb797cb8d6b18bf9347277e1e38990f49907aa74430f7` |
| Energy | `15eeab00d7c815417b574a634d004212e71e96620a3ae777eb1e9b9c8c779460` |
| Shape | `145492f3fd03a12874f3748f25e394415689b9c4ac5b878d6df84fa52cd7605f` |
| Structure | `be967a5559c56bd3746c867166e1916e1b31fe76ce0f0af0c83896cc6a17bc8c` |
| Building | `d136a7800f1ca2280a0644b610dff81d623db855f12442d08b31af38fff30e57` |

Hub live and strict locks have the same package membership but differ in three first-party records. These are the view edge, the directed-presentation edges, and low-poly paint's tool-machine edge. The earlier cut had 5,293 package records and the new cut has 5,309, reflecting separate acoustic/Norm and other first-party changes. Hub and the retained cuts were left untouched. No build was launched.
