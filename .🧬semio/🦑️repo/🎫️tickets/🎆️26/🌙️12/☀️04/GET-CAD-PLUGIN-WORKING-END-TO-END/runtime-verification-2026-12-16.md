# CAD Runtime Verification — 2026-12-16

`repo typecheck` for the CAD TypeScript package failed before type checking because `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts` cannot resolve `../⏱️schedule/🟦️.ts`. No TypeScript verdict was produced.

A direct TypeScript fallback could not start: the root `node_modules` symlink points to a missing cache directory, and the CAD package has no local compiler. No current engine, extension, or native test verdict was obtained. Earlier successful Rust runs in `rust-status.md` describe earlier source snapshots and are not current verification. No source was changed.

## Retry and native probes

The schedule module was restored. Managed typecheck and `repo tools setup nx` then fell back from a missing live build import and refused the stored generation with `SEMIO_INSTALLED_DRIFT` (captured TypeScript 5.9.3 versus resolved 1.0.0). TypeScript 5.9.3 and Vitest were installed under ticket-generated storage. Direct typecheck runs but reports unresolved workspace packages because the root dependency link is dangling, so it is not a valid CAD type verdict.

Managed Cargo and direct Cargo probes of `semio-s-dev-cad` and `semio-cad-mutation-bridge` refuse before compilation: path dependency `semio-plugin-commit-witness` has no manifest at `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/🧾️commit-witness/📦️packages/🦀️rust/Cargo.toml`. No current Rust test verdict was obtained.

Pinned Bun 1.4.2 `install --dry-run --frozen-lockfile --ignore-scripts` succeeds and lists thousands of workspace and dependency links. Its install destination is the workspace; `--cache-dir` redirects only the cache, not workspace linkage, so a real install cannot be isolated merely through that flag. Repository-managed setup is the appropriate owner of linkage.

## Current JavaScript contracts

Pinned Bun with `--tsconfig-override` generated from exact `bun.lock` workspace package exports and ticket-scoped Ajv dependencies ran these source tests without changing workspace linkage:

- CAD time-travel contract: 6 passed, 41 assertions, including independent schema validation and bilingual asset and scenario checks.
- CAD renderer gumball cancellation and schema owned-target tests: 4 passed, 21 assertions; cancellation covers blur and lost capture, and target admission uses an independent reference schema.

Bun emitted a nonfatal internal directory-mismatch warning for the override file. The runtime plugin resolver experiment did not intercept bare imports; the tsconfig paths mapping supplied resolution. These are contract checks, not a browser interaction or full engine suite.

The missing commit-witness manifest arrived and the native bridge test began compiling with one job, `--locked`, and ticket-scoped build and target directories. A previous unlocked attempt resolved two new local crates and may have updated a shared lockfile; it failed before compilation when the managed build directory was inaccessible.

The native bridge build failed during framework dependency compilation, reproduced with a warm `--locked` rerun: `E0425`, missing `drive::Settlement` at `🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🧩️record/🔎️schema/🦀️.rs:42`. Bridge tests did not run.

The `Settlement` compile error came from stale matcher state: the metadata driver now handles its action and acknowledgement in one turn and never assigns the former `metadata` field, while the struct and selector retained references to the removed type. Removed the unreachable field, initialization, terminal check, and selector branch. The native bridge rebuild passed this compilation point; subsequent compilation is in progress.

## Staged package verification and repairs

Dev CAD TypeScript passes against the selected staged session declaration using a ticket-scoped compiler paths override; the managed typecheck call timed out after 300 seconds. Dev CAD Vitest passed 11 files and 367 tests after routing its Bun-only example to Bun (1 test passed), injecting the held session into the layering test, and giving that test's own esbuild invocation the held entry. Four extension Vitest suites passed 7 tests total with their actual configs using the selected staged session.

Each extension previously lacked both the Wasm producer dependency and its held-session test alias. Their registered targets now declare the producer, their scripts acquire and recheck its package through a shared helper, and their configs use the exact held entry. The actual config runs were verified directly with that product; the managed target attempt was cancelled while waiting on snapshot cloning to release the Hub acceptance path.

The bridge's subsequent compiler error was an incomplete canonical owner change: its caller requested `widened_demand` but no trait or implementation declared it. The added quote preserves non-hash and narrow demand and bounds wide hash copy credit by the same work window and the offered grant. JSON vector tests were added; the bridge rebuild passed this error and is continuing, while focused test execution remains pending.

The extension and dev config aliases now share the publication owner's schema-named handoff helper. After consolidation all 367 dev tests and all 7 extension tests passed again. The no-handoff Vitest routing contract passed 3 tests and 15 assertions with a 60-second timeout; its first cold config probe took 31 seconds, so Bun's default five-second timeout was insufficient.

The bridge rerun cleared both framework compile errors and then failed with `E0308` at plugin instance `🔌️plugin-app-impl/🦀️.rs:859`: a verified archive parent was passed to a constructor accepting raw pages. The token offers an explicit consuming `into_pages` conversion, and the constructor has only this caller. The constructor in `🔌️plugin/🗃️document/🗄️document-archive-load/🦀️.rs` now requires the verified token and converts internally, preserving verification at its boundary. Focused widening test and subsequent bridge rerun are pending.

Native fallback `cargo test --locked --manifest-path '✏️s/🔌️plugins/📐️cad/🏭️bridge/Cargo.toml' -j 1`, with ticket-scoped Cargo build and target directories and the local Rust compiler, completed exit 0: 3 passed, 0 failed (10m40s). This compiled the schema, widened canonical quote, and verified archive constructor repairs. Managed ingress had previously refused the incomplete source cut, so this is a live-tree native result rather than a managed snapshot verdict.

The focused native publication test `wide_hash_quotes_follow_the_shared_window_fixture` passed (1 test, 0 failures) with the JSON vectors, using the owning `semio-os-store-one-item-publication` manifest and `--locked`. The earlier canonical-json package attempt selected no tests and is not counted.

The native `semio-s-dev-cad` library test was started with `--locked -j 1` and ticket-scoped Cargo directories. It terminated with exit 143 (SIGTERM) during dependency compilation; the captured output contains no compiler error or test verdict. The termination was not initiated from this session.

## Native storage and replay

Both native runs used `RUSTC=$HOME/.local/bin/rustc`, empty `RUSTC_WRAPPER`, and ticket-generated `cargo-build` and `cargo-runtime` as `CARGO_BUILD_BUILD_DIR` and `CARGO_TARGET_DIR`, respectively. The incomplete dev run was `cargo test --locked --manifest-path '✏️s/🧑‍💻dev/📐️cad/Cargo.toml' -p semio-s-dev-cad --lib -j 1`. It was terminated by host pressure before a verdict.

The shared ticket-owned `cargo-build` held 29 GiB: 22 GiB in `debug/incremental` and 6.2 GiB in `debug/build`; `cargo-runtime` held 4 KiB. No native compiler or Cargo reader referenced it when checked. To relieve confirmed host pressure, only `debug/incremental` was removed, leaving the compiled build outputs and test evidence. Filesystem available space rose from 13,674,880 to 38,281,800 KiB; the observed increase may include concurrent filesystem activity. Retrying must rebuild the removed incremental state. Shared caches and the staged Wasm package were not removed.

## Current interaction contract rerun

Run `20261216T173602653Z-42511-cc7nrh` passed all 10 CAD tests and 62 assertions under the existing ticket-scoped TypeScript resolution override. The three files cover the bilingual browser journey contract, gumball cancellation without committing a mutation, and typed CAD target admission. Independent schema checks ran. Bun emitted the existing nonfatal directory-mismatch warning for the override. No browser listener or authenticated Hub scenario was exercised.
