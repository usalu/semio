# Offline Cargo runs without a registry guarantee (`parry3d` missing in attempt 16)

## Symptom

Attempt 16 of `repo run @semio-tech/semio-tech-play:build` failed in `@semio-tech/framework-actor-rs:typegen`: nextest's own `cargo metadata ... --locked --offline` printed `no matching package named parry3d found; location searched: crates.io index` for `semio-framework-geometry` of the source snapshot `source-bf30dda1`.

## Findings

1. `Cargo.lock` does contain `parry3d`: live `🧰️framework/Cargo.lock` (line 3472, version 0.17.6, checksum set) and the snapshot copy `~/.l/3f08/s/source-bf30dda1/🧰️framework/Cargo.lock` (1 row). The manifests that require it (`📐️geometry`, `🧊️3d/*`) are landed together with the lock rows, so no manifest was edited without a lock refresh. Nobody has to land a lock; the lock is not the gap.
2. The gap is the registry: the shared Cargo home (`.cache/b/r/m/cargo/home`, the snapshot's `.cache/b/r/m` is a symlink to it) is created per image, the failing run found no `parry3d` index entry or archive in it, and nothing in the route checked or filled it. When this note was written the home held `parry3d-0.17.6` (archive and index entry) and an offline `cargo metadata --locked --offline` of the snapshot geometry crate succeeds, so the home was filled online by some other run in between (the home is shared by every agent on this machine).
3. The failing route is the native one: the TypeScript script spawns `repo cargo test ...` (`runNativeCargoWordsV1`), the Rust session (`🏗️build/⌨️command/🦀️cargo/🛤️session/🪝️hooks`) places a lane, calls `ensure_lock` and starts Cargo with `--locked --offline`. In that route:
   - `ensure_lock` derived its `offline` flag from `CARGO_NET_OFFLINE` **or** the `--offline` word of the child. Every compile/test the repo issues carries `--offline`, so the lock refresh could never use the "missing crate, fetch it online" step (`lock::ensure`: `update --offline`, then `update` online only when `!request.offline`). A missing crate was refused as `unresolvableOffline`, or, worse, never noticed.
   - `lock::ensure` is spared by a receipt (manifest and lock digests). The receipt says nothing about the registry, so after the home was recreated, or filled by a run with another lock, the receipt kept vouching.
   - Even a successful `cargo update --locked --offline` only proves the index, never that each `.crate` archive is present, and no step in the Rust route ran `cargo fetch`.
4. The TypeScript route has a registry readiness mechanism (`withRepositoryCargoRegistryReadyV1` with the fetched receipts of `📥️dependencies/🧾️fetched`), but it has the same shape of gap: `cargoDependencyFetchArgumentsV1` adds `--offline` when the child's `args` carry `--offline`, and the online fleet fetch (`fleetCargoRegistryAroundV1`) is used only for children without it. It was not changed (see "Open").
5. The ticket `cargo-workspace-path-escape.md` fix keeps snapshot lock settlement inside the snapshot; the new step uses `cargo fetch --locked`, which never writes `Cargo.lock`, so a snapshot or live lockfile is not written by the registry fill (writes go to the shared home only, which is the registry's purpose).

## Fix (root cause: the offline flag conflated "child runs offline" with "no network grant", and no step owned the registry)

- New `ensure_registry` in the lock crate (`🛤️native/🔒️lock/📥️registry/🦀️.rs`): reads the workspace `Cargo.lock`, takes every `registry+`/`sparse+` package, checks that the Cargo home holds its archive (`registry/cache/*/name-version.crate`) and its index entry (`registry/index/*/.cache/<1|2|3/x|ab/cd>/<lowercase name>`), and, when something is missing, fetches it with `cargo fetch --locked --manifest-path` under a per-home try-lease (progress lines `fetching`, `waitingRegistry`, `fetched`, cancellation through the port; cancelled child maps to exit 130). Without a network grant it refuses with `unfetchableOffline` naming the first missing crate; a fetch that fails or leaves a gap is refused with `unfetchable` and the crate Cargo names.
- `ensure_lock` in the session hooks (`🏗️build/⌨️command/🦀️cargo/🛤️session/🪝️hooks/🦀️.rs`): the lock request is offline only when `CARGO_NET_OFFLINE=true` (the grant), so the existing refresh path can fetch online; when the child itself runs offline (`--offline`, `--frozen` or the grant) it then calls `ensure_registry` with the child's `CARGO_HOME` (else the store's `cargo/home`).
- Schemas: `Policy` gets `registryCache`, `registryIndex`, `archiveSuffix`; `Messages` gets `fetching`, `fetched`, `waitingRegistry`, `unfetchableOffline`, `unfetchable` (en and de), in both copies (`🦀️cargo-workspace/🔒️lock/🧬️schema/🔣️.json` and `🛤️native/🔒️lock/🧬️schema/lock.json`), which an existing test keeps equal.

## Tests

`📥️registry/🧪️tests/🦀️.rs` with the language-agnostic vectors `📥️registry/🧪️tests/🧫️fixtures/🔣️.json`:

- locked archives equal the vectors and the `regex` crate on the lock rows (path, git, sparse, duplicate and upper-case rows);
- the gap of six scratch homes (complete, empty, archive absent, index entry absent, short-name index layout, mixed-case index) equals the vectors;
- seven scripted ensures: held registry spares the fetch, a gap is fetched online with `fetch --locked`, one archive is fetched alone, no grant refuses without a fetch, a failed fetch names the crate, a fetch that leaves a gap is refused, an interrupted fetch is cancelled. Each asserts the exact Cargo calls, the bilingual report lines and that `Cargo.lock` bytes never change.

## Results

- Raw offline `cargo test` of `semio-framework-repo-cargo-lock` (real toolchain, shared home, the `repo` rustc wrapper replaced by `env` because `repo test-rust` was blocked, see Open): 13 passed, 0 failed (3 new registry tests, 10 existing lock tests including the schema-equality test of both lock schemas and the real-Cargo corpus).
- `SEMIO_REPO_SEAL=promote repo test-file --dry-run <registry tests file>` resolves to `repo cargo --store=shared --configuration=prototype -- test -p semio-framework-repo-cargo-lock ...`.
- The session hooks edit type-checks (no error or warning names it); `semio-framework-repo-cli` as a whole does not compile right now because of other agents' in-flight `capacity_observation::checkout::of` returning `Arc<Value>` (4 `E0308` errors in `🏗️build/⌨️command/🦀️cargo/🛤️session/🦀️.rs:55` and `🌡️host-capacity/⌨️command/🦀️.rs`), so the borrow check of the hooks edit has not run.

## Open

- `repo run @semio-tech/framework-actor-rs:typegen --exclude-dependencies` was run once; it did not reach Cargo within 580 s because the shared project graph slice worker was occupied by other runs (log `🗑️generated/offline-gap-typegen-1.txt`), so the end-to-end confirmation is pending and no further runs were made.
- `repo test-rust semio_framework_repo_cargo_lock::registry::tests` failed twice before reaching the test binary: first on the in-flight `repo-cargo-native` to `repo-cargo-base` crate rename of another agent (cli depended on a name its package did not carry yet), then on the rustc wrapper's unit-cache broker, which closed its connection while compiling `proc-macro2`; the error text itself is lost because the sealed language catalog under `.cache/b/r/m/u/sealed/2d449325c1b03a85` lacks the key `cargo.the-broker-closed-the-connection-before-it` that `🛰️broker/🟦️.ts` throws (the key exists in `⚡️caching/📖️texts/🔣️.json`; a stale sealed copy). Both are outside this change.
- The TypeScript fetch route (`cargoDependencyFetchArgumentsV1` and the `--offline` choice of `withRepositoryCargoInputsOwnedV1`) has the analogous conflation; it deserves the same split (grant decides, not the child's `--offline`), but its many fetch-order tests were not touched here.
