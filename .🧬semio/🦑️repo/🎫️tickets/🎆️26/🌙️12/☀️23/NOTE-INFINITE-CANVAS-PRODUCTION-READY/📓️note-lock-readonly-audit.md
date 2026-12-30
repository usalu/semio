# Note release lock audit

Read-only Python `tomllib` checks found no concrete contradiction in the scoped Note and PDF carrier rows. They are structural checks, not a Cargo resolution: version constraints, feature unification, target-specific dependency tables, registry availability and the full source closure still need the authorized `--locked` resolver and actual build. No manifest or lock was modified and no Cargo command was started.

The PDF 1.7 carrier is an explicit PDF workspace member. Its source mount imports the existing snapshot source, while snapshot-2 reexports its types. In the Hub, S, Note artifact, Note bridge and PDF artifact locks, all three `snapshot-carrier`, `snapshot-2` and `fonts` local rows exist; every declared normal dependency name resolves to a listed direct lock edge, including the carrier edge on snapshot-2 and fonts. The PDF workspace lock also contains their declared dev-dependency names. Every explicitly declared path dependency in these three manifests points to an existing `Cargo.toml`. The workspace alias `pack` resolves to package `semio-framework-pack`; comparing aliases directly to lock names would falsely flag a missing edge. Run `20261227T045937597Z-84734-6oc0sb` performed this focused check.

The Note artifact workspace has 24 declared member packages. Their rows are present in the Note, Hub and Note bridge locks, their declared normal dependency names appear in each corresponding row, and their explicit dependency paths exist. The Note lock also contains their declared dev-dependency names. Run `20261227T045916691Z-82028-jc168d` checked those conditions. The Note v1 test declares `lopdf`, and both the Note lock and the separate Note oracle lock select registry `lopdf 0.44.0`. Hub lists the Note compositions as its members and does not contain `lopdf`; it is not evidence that the standalone Note workspace's dev-only dependency is absent. Root and Hub have no carrier row and carrier row respectively, as expected from the inspected lock content, rather than a shared global lock.

Run `20261227T045954382Z-87274-g2g3uv` checked all dependency references in the root (2,130 rows), Hub (5,109), Note (1,180) and Note oracle (144) locks for exactly one name/version/source match; it found no missing or ambiguous lock-row references. It did not infer whether Cargo would change features, remove stale rows, or resolve all version constraints. Earlier PDF `cargo metadata --offline --locked --no-deps` passed after the font edge, but the prior report explicitly says full locked metadata and native tests were not run.

The following SHA-256 digests identify the files read in `20261227T050037436Z-93445-asa429`; shared-worktree changes after this observation require a fresh check.

| Lock | SHA-256 |
| --- | --- |
| `Cargo.lock` | `9fe610f7c1d7371a7f736c8bda91929350c21b54d9abf006f134316ce5e91cc4` |
| `🌎️hub/Cargo.lock` | `29a5308b17acd878fbf28f6c6cd01a77a587ad55d8dd397ebd177b1bb05610fa` |
| `✏️s/Cargo.lock` | `b2470840d7ab47505b4aafa51be7a81fb382deaec288d575366e26f4e70dc521` |
| Note bridge | `02791e2bc57a0504a453f4386f9c38d8b1eb6c8e36da60e4c5e437407ede09c7` |
| Note artifact | `aee61ffa57723ab6b33d23f98cdd67f73bcd887543467dd51ddfe2945b6fea8c` |
| Note oracle | `a29349c5df0dc9115218825972ab44ec52bb1d9fa30b053ee12e84eeb92779d6` |
| PDF artifact | `1c4e5e9646421e31001fc99c684f340b3639fb704e5e0d3639c174f0a1f78a83` |

No lock correction is supported by these observations. When capacity returns, the existing managed Cargo `--locked` resolution and captured Note release build remain the authority. The current intended WASI and emitter captures were absent at 05:00 UTC; the source/receipt freshness gate must still evaluate the eventual results.
