ready to land: /Users/ueli/semio-wave-sp/1203/N9/stage (queued as N9 after U1b,U3; the brief said U1, but U1 was refused 15:06 and replaced by U1b)

# N9: test-only crate fragments out of release, Flow codec dev edge

## 1. Crate-tree authoring: runtime vs test-only
Root cause: the carve wrote every planned crate into the facade `[dependencies]`, including a crate whose only declarations are `#[cfg(test)]` mounts (EPW: `semio-s-artifact-stdio-epw-tests`, carved from the `io/tests` mount, role `library`). The facade's authored Rust never names it, yet it was compiled into the release closure.

Input schema (schema-first): the manifest `role` of a carved crate is now `library | test` (`CarvedCrateRole`, `ManifestSpec.role` required, corpus schema enum). Rule (`carvedCrateRoles`, naming module): a crate owning only test-only declarations and hosting no moved item is `test` unless the Rust text of another owner (facade root or a sibling mirror) names its identifier; any authored reference makes it `library`.
Wired into the real call site (`carveWrites` in crate-tree/🟦️.ts): role is rendered into every carved manifest, the facade writes `test` crates under `[dev-dependencies]` (plain row or with features) and not in `[dependencies]`/feature forwarding, sibling crates likewise. scaffold and mutation-tree pass `role: "library"`.

Tests (all run in a clone overlay of live+stage, nice 10):
- naming corpus `roles` (6 rows) with schema + independent Python oracle (`🐍️.py`, token-set model): 56 pass.
- render corpus: every spec carries `role`, new `test` row; schema requires the enum: 115 pass (naming+render files).
- facade-weaving: new real carve test (tmp workspace): fragment crate `demo-fragment-tests` gets role test, facade `dependencies` = io+schema only, `dev-dependencies` = tests; after `applyCarveWrites` third-party `@iarna/toml` parse AND Cargo's own resolver (`cargo metadata --no-deps`, dependency `kind` null/null/"dev") agree. 13 pass.
- the whole crate-tree test tree (39 files) + mutation-family: 994 pass; the 3 mutation-family fails are overlay limits only (SEMIO_TEST_ARTIFACT_DIR / incomplete workspace taxonomy in my partial overlay; the same file passes 3/3 on live).
- stage-restricted tsc over the 8 touched TS files (overlay tsconfig): 0 diagnostics.

Hand-corrected generator output (no migration script):
- EPW: `semio-s-artifact-stdio-epw-tests` moved from facade `[dependencies]` to `[dev-dependencies]`; its manifest role = test.
- PNG and MP4: checked actual usage. `🦀️.rs` of the png facade and of mp4 plus the mp4 viewer re-export `semio_s_artifact_stdio_png_tests::{definition,...}` / `semio_s_artifact_stdio_mp4_tests::...` (the carve hosts the runtime artifact items there); so the rule yields `library`, normal dependency kept. No change.
- ZIP: `semio-s-artifact-stdio-zip-tests` has no dependent anywhere (not in release nor test closure of the facade; tests run via the package list). Role = test; no edge added (adding one would only grow the closure and touch the lock).

Cargo resolver evidence (`cargo +nightly metadata`, epw workspace, overlay with live vs stage):
- facade release closure 576 -> 575 packages: removed exactly `semio-s-artifact-stdio-epw-tests`, nothing added; test closure 577 -> 577 unchanged (still compiled for facade tests).
- Cargo.lock of epw unchanged by the move (lock keeps one dependency list). NOTE: epw `Cargo.lock` is already stale on live versus the live framework (cargo wants to add `semio-framework-replication-retained-span` and rename a retirement crate; fails with --locked on live and on the overlay alike). Unrelated to this stage; needs a managed lock refresh by whoever owns the framework churn.

## 2. Flow codec dev edge
"Flow codec" resolved to `semio-s-artifact-stdio-semio-flow-io` (🧿️semio workspace, "io codecs"). Its `semio-s-artifact-stdio-semio` dev dependency is unused: no `semio_s_artifact_stdio_semio` path in any file of its tree (the only user in the flow subset is the facade's `[[test]] flow_retained_decode`, which stays).
Change: row removed from flow-io `[dev-dependencies]`; workspace declaration kept (many packages use it); `Cargo.lock` of 🧿️semio edited by hand to what cargo writes (one dependency line of the flow-io package). Proof: `cargo metadata --offline --locked` passes on the overlay with the edited lock (it would refuse a wrong lock).
Lib test unit graph (`cargo test -p semio-s-artifact-stdio-semio-flow-io --lib --no-run --unit-graph`, Cargo's own planner, both sides in the same overlay at the same instant): 913 units before -> 759 after (-154). Reachable packages with dev edge at root 743 -> 590.
Not run: an actual compile/test run of flow-io (load 70-150, build budget); unused is established by source search plus the resolver, a compile must be confirmed by the train's gate.
Same unused edge (not touched, scope says one package; measured reachable-package deltas): flow-examples -157, flow-schema -158, flow-snapshot -159, flow-mutations -154, flow-set-node-position -156, flow-mut-family -156. The facade `semio-s-artifact-stdio-semio-flow` keeps it (used by its [[test]]).

## Not proven / caveats
- `repo cargo` metadata was unavailable (scheduler lost the job runner at load 70+); used Cargo through a read-only `--offline` metadata/unit-graph with the compiler ingress overridden (no compile, nothing written to live; the lock was never regenerated on live).
- Worker's numbers (838 units / 547 packages) do not match mine (913/759 units, 743/590 packages): the tree moved since; the removed edge accounts for 154 units.
- No `repo land check` run (train checks).

Files: stage/stage.json lists 17 files (7 TS sources, 4 test files + 2 json corpora + schema + py oracle, 3 Cargo.toml for epw/flow-io, 1 Cargo.lock; plus the epw-tests and zip-tests manifests).
