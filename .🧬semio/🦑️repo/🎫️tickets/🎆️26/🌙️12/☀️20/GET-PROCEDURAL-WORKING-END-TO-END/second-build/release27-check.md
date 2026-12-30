# release27 check log (STACK)

## Round 1, 24 Dec 18:18-18:40: no compiler has seen release27

Prepared (ran): base additions; the two stray `.orig` files removed; `update --workspace` in 14 workspaces (all ok); manifest completeness 0 missing; source completeness only the two bim test mirrors; new crates `graph-authoring` (member of the procedural foundation workspace) and `editor/🧠️instance` (member of generation3d) are listed; schema index: `procedural/generation2d|3d/mutations/text.json` are unindexed in next27 too (not from a port).

Crate limits (`second-build/lock-limits.py`, lock closure, default features, dev-dependencies included; ran): 4 over, **the same 4 in next27**, so none comes from a port:

| crate | lines (limit 4000) | used by |
|---|---|---|
| `semio-s-artifact-stdio-step-geometry` | 4065 | `procedural-3d-io-geometry` (ours), stdio-step, iso16757 |
| `semio-ui-retained-tree-tree` | 4406 | `semio-ui-retained-tree` (ours) |
| `semio-framework-3d-mesh-document` | 4025 | framework-3d, mesh-quality, mesh-reconstruction |
| `semio-framework-3d` | 7083 (and 424309 of 262144 bytes) | cad, lowpoly, process, brep-analysis |

The component pass refuses over-limit crates it compiles: these need splits (or an explicit boundary) before the release build. Not judged: `dsl-derive-expand`, `xlsx-base-calculation`.

Fleet (`cargo carried`, check, wasm32-wasip2, hub procedural component), every attempt refused before any compile:

| worker | refusal |
|---|---|
| any (1st) | `Scheduler action preparation failed. ... Content store answered 503 for cas/0c0882ba...` |
| any (2nd, 3rd) | `No compatible worker can accept this action (12 workers, 7 compatible (pinned to g1-m13), 0 with headroom, 0 eligible; g1-m13 excluded by absent)` |
| g1-m16 | `g1-m16 excluded by not-serving` |
| g1-m15 | `not serving until promoted: the promotion of the new implementation failed` |
| g1-m20 | `no ready checkout candidate: working` |
| g1-m14 | `scheduler has no registration for g1-m14` |
| g1-m17, g1-m22 | `no ready checkout candidate: stage-held` |
| g1-m07, g1-m11, g1-m21 | `no ready checkout candidate: cargo` (capability withheld) |
| g1-m18 | `The content store returned HTTP 401 for cas/227abf41...` |

Not tried: g1-m02 (this Mac: would compile on the memory the BUILD agent uses), workers offline or stale.

| round | fault | fix |
|---|---|---|
| - | none yet: nothing compiled | |

## Crate splits

### stdio STEP geometry

- New package `semio-s-artifact-stdio-step-geometry-retained-read` in `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/🏅️standards/🔖️ap214/🪆️subsets/🧱️base/🚪️io/📐️geometry/📥️retained-read/` (retained reader, its proofs, and the import contract moved to `📥️retained-read/📏️import-contract/`).
- Measured (admission counter, limit 4000): facade 2517 lines (was 4065), new crate 1549.
- Public paths unchanged through re-exports. Facade no longer depends on `semio-framework-diagnostic` or `semio-framework-3d-brep-solid-boundaries`.
- Manifests: member in the step workspace; `[workspace.dependencies]` entry in the step, cad dev, flow brep extension, process3d and generation3d workspaces.
- Not verified: no compile. `Cargo.lock` files not edited, so the builds must be allowed to update them; `lock-limits.py` does not see the new package until the locks name it (measured with `🗑️generated/second-build/split-limits.py`, which names it). Unused-import and visibility errors can only show at compile time. Tests not run.

### framework 3d mesh document

- New package `semio-framework-3d-mesh-document-kernels` in `🧰️framework/🔨️modules/🧊️3d/🥽️mesh/📄️document/🧮️kernels/`: polygon triangulation (`🔺️polygon-triangulation/`, moved), named channel capture (`🎨️metadata/`, moved, now takes `Channels` in place of `&HalfedgeMesh`), chart mathematics and conjugate gradient solve (`🗺️charts/`, cut out of `🎨️surface/🗺️unwrap/`), and inertia (`🛞️inertia/`, same file, compiled here).
- Measured: facade 3016 lines, 183746 bytes, 18 files (was 4025); new crate 1064.
- Public paths (`inertia`, `newell_normal`, `sub3`, `dot3`, `cross3`, `length3`, `triangulate_polygon`, `reserve_polygon_backing`) unchanged through re-exports. The inertia unit tests now run in the new package (`parry3d` dev-dependency there; the facade keeps its own).
- Manifests: member line in `🧰️framework/Cargo.toml`; path dependency in the facade.
- Not verified: no compile (in particular the `RetireOwned` derives on the now `pub` `Metadata`, `Solve` and `Triangle`, and lints on the newly public items). No `Cargo.lock` edited. Rust and TypeScript tests not run, including the source-tree laws in `🛠️modeling/✂️clipping/🧪️tests/🟦️.ts`.

### semio-ui-retained-tree-tree (4406 lines)

- New package `semio-ui-retained-tree-tree-projection` in `🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/📽️projection/`: retained document tree (with `try_push_page` and `UI_DOCUMENT_RECONCILE_DEPTH`), canvas and paint content with their tests, and the record projection modules moved out of `🔀️reconcile/`.
- Measured: `semio-ui-retained-tree-tree` 1996 lines, 115012 bytes; `-projection` 2412 lines, 133167 bytes.
- Public paths unchanged through re-exports (`canvas_content`, `paint_content`, `UiDocumentTree*`, `reconcile::*`, `reconcile::testkit::*`).
- Manifests: member line in `🧰️framework/Cargo.toml`, `📋️build-owners.json` entry; the old package lost `semio-ui-layout`, `ui_scene`, `serde` and keeps `serde_json` for tests only. `orphans.json` follows the moved source-stamp test.

### semio-framework-3d (7083 lines, 424309 bytes)

- New packages under `🧰️framework/🔨️modules/🧊️3d/🥽️mesh/`, bottom up: `-mesh-works` (`🛠️modeling/⚙️works/`), `-mesh-modeling` (`🛠️modeling/`), `-mesh-polygon` (`🧱️polygon/`), `-mesh-operations` (`🎛️operations/`). `semio-framework-3d` is now a re-export facade.
- Measured (lines / bytes): facade 55 / 3136; works 2066 / 149771; modeling 1127 / 103362; polygon 970 / 42428; operations 2885 / 124417.
- Public paths unchanged (`mesh::*`, `mesh::operations::*`, feature `mesh-test-observation`, now forwarded to `-mesh-modeling`). The operation and stepping tests now run in `-mesh-operations` (stepping laws moved to `🎛️operations/🧪️tests/⛽️stepping/`).
- Manifests: four member lines, four `📋️build-owners.json` entries; the facade dropped its direct `mesh-contract`, `brep-vector`, `value`, `value-derive`, `value-source-hold`, `mesh-engine` dependencies.
- Laws adjusted: packaging corpus and schema (14 packages), clipping `🟦️.ts` (contract is consumed by works), lowpoly mirrors (`MeshFault` now in `🧱️polygon/`).

### Measurement and open points (both crates)

- `lock-limits.py` variant with the five new packages listed (`🗑️generated/second-build/lock-limits-splits.py`): 0 over.
- Statically checked only: rustfmt parse of all roots, names/imports, crate dependencies against sources, TOML parse. No compile, so unverified: visibility and private-interface errors, unused-import lints (the two trimmed import lists in `🔀️reconcile/🦀️.rs` and the lower roots are by text search), trait method imports, derive bounds.
- Not run: Rust and TypeScript tests. No `Cargo.lock`, `🔒️dependencies.json` or generated fixture was edited: the mesh packaging lock law and the wgpu wasm compiler package list (`🎯️targets/🧊️wgpu/🏗️compiler/🌐️wasm/🧪️tests/🧫️fixtures/🔣️.json`, which does not name `-projection`) need the lock refresh.
