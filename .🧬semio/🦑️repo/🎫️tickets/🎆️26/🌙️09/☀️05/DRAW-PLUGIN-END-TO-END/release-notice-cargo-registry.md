# Draw release notice registry

The notice collector now resolves the repository Rust partition through repositoryCachePartitionRootDataV1 as well as an explicit CARGO_HOME and configured homes. Its focused Bun test passes 7 cases, including a synthetic managed/explicit registry fixture. cargoDirectories resolves build and target directories only, not the Cargo home.

The actual Draw verifier still fails: 433 crate versions have no visible registry source, and the Typst assets notice is missing because its crate source is not found. The collector conservatively traverses locked transitive dependencies when their manifests are absent, so the count is not evidence that every item is actually linked.

On this Darwin host the active compiler uses a registered adopted child image, distinct from the ordinary partition path. withRepositoryCompilerStoreV1 selects and holds that child, including physical rechecks, and exposes the owned Cargo home in store.environment.CARGO_HOME. Its backing reader withAdoptedDarwinCompilerChildV1 requires an issued ScriptInvocation and ResourceLeaseControl. withRepositoryCargoRegistryReadyV1 likewise requires original compiler-workspace storage, matching CARGO_HOME, requests and custody. Neither is safe to invoke as an ambient pathname lookup.

The current releaseLicencesV1(workspace, variant) and collectReleaseNoticesV1 signatures do not carry the issued invocation/control required by those owners. The long-term route is to enter the existing compiler store from a release command that owns the Original invocation, collect the notices while that store and its Cargo registry read scope remain held, and pass the admitted Cargo home into the notices collector. Add a focused injected-owner test that checks collection runs inside custody and rechecks, plus an integration check through the registered release command. A raw Bun verifier without Original authority cannot establish that custody. No crates were fetched and no image path was hardcoded.

## Scoped pack ingress

Added the exact `repo ./📜️script.ts dev browser-pack <variant> <distribution> <candidate>` release authority. It checks paths and collects notices through the admitted compiler store and Cargo registry readiness reader before calling the existing packer; no store is held during compression. The readiness fallback refuses rather than fetching. The collector uses only the admitted home when it is supplied. Focused Bun tests pass: 9 notice cases, 5 browser-authority cases, and 1 pack path case. The real command with a ticket-local synthetic distribution is queued behind existing capacity requests. A strict TypeScript attempt was terminated by the memory warden at 5.76 GB before producing diagnostics.

## Asset and worker address check

The packer copies ordinary Vite distribution paths unchanged, replaces the single page entry with a content-hashed boot module, and records the original entry for the boot module to import. It excludes sourcemaps and regenerates semio-release.json and semio-offline.js. Raw component `.core.wasm` files are renamed to content-hashed `.wasm.gz.bin` and their same-directory `getCoreModule` bindings rewritten; the shard loader recognizes the `.wasm.gz.bin` suffix. Already-packed or other assets retain their paths.

The old worker serves its own manifest and digest-keyed cached known files, and detects an unavailable or changed uncached old asset as stale and requests an update; an unknown path falls through to the network. A waiting worker installs every file before activation and waits for tabs to prepare. The existing release and offline tests passed 6/6, including core rewrite, update install, and stale-old-worker behavior. Actual Vite output could not be checked because the Draw distribution is not yet materialized.

## Live proof

After normal admission, `repo ./📜️script.ts dev browser-pack draw` over the ticket-local synthetic distribution entered the issued notice scope and the registry owner reported `transient proof: complete`. Draw notice collection completed with **zero missing package versions**, then the already-held scope closed and the packer staged the fixture. The preview release contains 273 notice sections (2,676,614 bytes), `entry.js` as its entry, and five manifest files. The no-fetch readiness callback was not invoked. No real Draw distribution was available, so this does not verify its actual asset list or size.
