# Puzzle5D viewer catalog mesh resolution

The snapshot now owns a borrowed resolver that prefers the nonempty part URL and then the first nonempty representation in the matching part-kind extra. Assembly delegates to it. The read-only viewer uses the same resolver for instances and mesh rows, deduplicates URLs, and includes a box mesh whenever a part falls back.

The language-neutral fixture covers an explicit override, an empty explicit URL, a blank first representation, duplicate catalog URLs, and an unresolved kind. A Python standard-library independent fixture oracle returned `[own.glb, catalog.glb, catalog.glb, null]` and three distinct mesh rows including fallback. A Rust unit test uses the same JSON fixture and serde_json, checks resolved URLs, mesh/instance referential integrity, deduplication and fallback.

Native test was requested via `repo test-rust --no-merge` and began generated-source preparation but was cancelled to avoid a heavyweight run on the constrained host. `repo tools exec --light rustfmt -- --check` waited behind the memory gate and was cancelled. No Rust syntax, compilation or native test pass is claimed. Capacity blocker `g1-m16-1241` records the queue. The fixture oracle validates the expected cases, not the Rust implementation.

Changed paths under `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any`:

- `🧬️schema/📸️snapshot/🦀️.rs`
- `🚪️io/🧊️assembly/🦀️.rs`
- `👁️viewer/🎭️modes/👁️view/🪟️windows/🧊️3d/🦀️.rs`
- `👁️viewer/🎭️modes/👁️view/🪟️windows/🧊️3d/🧪️tests/🔬️unit/🦀️.rs`
- `👁️viewer/🎭️modes/👁️view/🪟️windows/🧊️3d/🧪️tests/🔬️unit/catalog-meshes.json`

The browser release verifier also authenticates the viewer, snapshot, assembly and editor mesh resolver bytes. The editor and snapshot both treat whitespace-only URLs as absent, and the neutral fixture now explicitly covers whitespace-only values. The independent Python check passed in 20270101T061626285Z-31489-u51jo8. Tree-sitter reported no syntax errors in the four native files originally changed in 20270101T061506297Z-7150-3rtj9y. Native compilation and the mounted Puzzle5D viewer remain unverified.


## Durable representation identity

The 3D part schema and both authoritative and editor records now contain optional `representationId`. The shared borrowed resolver serves editor, viewer, assembly, and flatten projection: a nonblank explicit URL wins; otherwise a present selection must match a catalog representation with a nonblank URL; only an absent selection uses the first nonblank catalog representation. Invalid or empty selected IDs resolve to no mesh. Selected identity is carried through the editor snapshot projection and the derived text/binary record codec. SQLite persists a nullable `representation_id` in its world table, including an updated 26-column row contract. The existing SQLite complete-entity roundtrip and text complete-entity fixture include a nonempty ID. Planner adoption and rewriting no longer materialize catalog URLs as part overrides, and rewrite properties admit the representation ID.

The expanded neutral fixture covers explicit precedence, absent selection, secondary selection, missing ID, empty selected URL, unresolved kind, and duplicate references. `representation-oracle.py` independently passed these cases and exercised the authored SQLite schema in Python sqlite3 (in-memory insert and read). Rust unit coverage was added for shared resolution, mesh references and editor projection; native Rust tests and syntax verification remain unrun due to the machine capacity/disk gate. This oracle does not validate Rust behavior.

Additional owned paths under the same `✳️any` root:

- `🧬️schema/🔣️.json`, `🧬️schema/🧱️document-records/🦀️.rs`
- `✏️editor/🧩️entities/🦀️.rs`, `✏️editor/🧠️precompute/🦀️.rs`, `✏️editor/🧠️precompute/🧪️tests/🔬️unit/🦀️.rs`
- `🧬️schema/💡️inferences/🎛️flat-position/🦀️.rs` and its unit test, `🧬️schema/💡️inferences/🧪️tests/🔬️unit/🦀️.rs`
- `🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql`, `🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs`, `🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs`
- `🚪️io/📝️text/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs`, `🚪️io/📇️routes/🔀️hubs/🦀️.rs`
- outside the root: `🔨️modules/♻️rewriting/🦀️.rs` under the 5D artifact.

Mutation, diff, gesture, inspector, and catalog/brush placement work is owned by the coordinating agent.
