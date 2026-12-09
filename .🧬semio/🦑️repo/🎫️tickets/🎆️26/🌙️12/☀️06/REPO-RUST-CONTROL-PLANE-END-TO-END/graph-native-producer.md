# 🏭️ Native Graph Producer (2026-12-06)

## Result
New crate `semio-framework-repo-graph-producer` (`🕸️graph/🏭️native-producer/`): parallel (std scoped threads), incremental (stamp cache keyed by path + mtime + size, racy files never trusted), dependency-free graph producer. It discovers projects with the exact TypeScript roster rules, infers the `project-set` and `project` nodes of the derived-node kinds, resolves project edges and seals a generation (manifest per the generation schema, content-addressed fragments, pointer). Hooked as the producer of `repo graph --graph-policy=fresh`; `repo show projects|targets` falls back to the native generation when the custody store has no head.

## Equality proof
- Fixture `🧪️tests/cases.json` (17 roots, 6 ecosystems, excluded dirs, duplicates, unavailable manifests): expected `project-set` and `project` values are produced by the TypeScript kinds under bun (`graph-producer-oracle.ts`) and cross-checked against the independent Python `tomllib` oracle (both agree, then Rust equals both).
- Edges, externals and targets: authored expectations of the native resolver (the TS resolution needs the TypeScript compiler, bun.lock and the per-owner inference workers).
- Finding: the TS restricted TOML parser accepts a broken Cargo manifest (`[package` / `name = broken`) in the `project` kind and yields a name, while `project-set` (Bun.TOML) and Python refuse it. The fixture excludes that root from the `project` comparison.
- Brotli fragments are stored-block streams (valid brotli, no encoder dependency).

## Real workspace (release build, 2 cpus)
- Project set: the native `project-set` (5476 roots, names, duplicates, unavailable flags) equals the TypeScript derived-node result byte for byte (`graph-producer-real-oracle.ts`, bun 5.6 s).
- Cold production: 5329 named projects, 18572 targets, 97415 edges, 13579 files read in 4.2 s (no dependency restore).
- Warm re-seal (stamps held, 3 live-edited files re-read): 2.9 s. The < 2 s target is not met: the walk, 13.5k stats and sealing 5329 fragments dominate; next step is a directory-stamp walk skip and fragment reuse by digest before writing.
- Tests: 7 Rust tests pass (`cargo test -p semio-framework-repo-graph-producer`); `semio-framework-repo-cli` checks clean after fixing the E0382 move of `query` in `🗂️queries/🦀️.rs` (fields now copied before the profile closure).

## Not done (honest limits)
1. Sealing into the TS custody store (mounted image, `members.jsonl` member index, journal, leases, fact index, packed documents, frontier) is not ported; the native generation lives in `.cache/b/g/native/generations`. TS readers do not consume it; native `show projects|targets` does.
2. Edges of the TS inference that need the TypeScript compiler (module resolution, `productionImports`), `bun.lock` (`npm:` external nodes) and Cargo source-set closures are replaced by a declared fallback: static import scan, package.json/Cargo/go.mod/implicitDependencies resolution, external package names listed per project (`externals`), no lock resolution.
3. Inferred targets: declared project.json targets plus Cargo `build/check/test`; generator, playground, print, component targets are not inferred.
4. No TS was deleted: the TS producer is still the only writer of the custody store used by Nx/Bazel and every other reader.
5. `repo reset`: native part invalidates the native generation (tombstone `reason: reset`, drops stamps) before the retained custody reset runs. The custody writer (image attach, exclusive lease, member index, tombstone in the custody pointer) is not ported; no `nativeHandlers` entry was added.
