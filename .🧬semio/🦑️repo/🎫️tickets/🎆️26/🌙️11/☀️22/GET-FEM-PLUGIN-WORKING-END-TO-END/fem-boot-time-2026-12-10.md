# FEM editor boot time: breakdown, causes, fixes (2026-12-10)

Probe scripts (inputs, kept): `fem-boot-profile.mjs` (Playwright + CDP boot timeline, worker `WebAssembly` counters, per-request bytes), `fem-core-delivery-probe.mjs` (real core through the repo's own file server, plain/gzip, cold/warm), `fem-wasm-sections.py`, `fem-wasm-function-histogram.py`. Run in separate browser contexts while the matrix was running, so absolute numbers carry load noise (compile of the same file varied 2.1 to 8.1 s).

## 1. Breakdown (browser profile wasm, 383 450 353 B core, dev servers, uncompressed)

| phase | 3D :6087 (loaded) | 2D :6086 (lighter) |
|---|---|---|
| html, vite client, ~230 module requests (dev transform waterfall), React mount, first contentful paint | 0 to 5.0 s (run 1: 10.9 s) | 0 to 2.8 s, wasm requested at 3.8 s |
| descriptor json (0.69 MB), 4 shard workers created, 8.7 MB guest fonts | 5.0 to 6.5 s | 3.5 to 3.8 s |
| `core.wasm` fetch plus `compileStreaming` | 6.56 to 20.53 s (14.0 s) | 3.77 to 9.56 s (5.8 s) |
| instantiate (core, core2, core3) | 0.23 s | 0.21 s |
| plugin instance open, document load, first solve, results not Pending | about 1.2 s | about 1.0 s |
| total to "Results caption not Pending" | 21.7 s (run 1: 29.8 s) | 10.6 s |

Findings:
- The solve is not the problem: interactive and solved are 1 s after the module is instantiated, so time-to-interactive-model equals time-to-solved (about 1 s apart). Streaming results would save nothing until the wasm cost is gone.
- Compile happens once, instantiate happens once: 4 shard workers exist, only the activated one fetched and compiled (`compileStreaming` 3 times = core, core2, core3; 3 instantiates). The `ShardCoreModules` seed sharing already works (law `🧊️core-modules/🧪️tests` covers compile-once for N holders).
- Streaming compile is used (`WebAssembly.compileStreaming(fetch)` in jco `fetchCompile` and the shard worker).
- The core is served uncompressed: `curl` on the dev server 9.7 s for 383 MB (39 MB/s under load); gzip -1 makes it 75 MB (node zlib level 1: 90.5 MB). With N parallel matrix browsers every boot pulls 383 MB through one node process: this, plus N concurrent 383 MB compiles, is why the matrix sees 45 to 53 s against 10 to 22 s for an isolated boot.
- Cache defeated on every reload: the core URL carries `?v=<page boot Date.now()>` (`createDevPluginSource.bootVersion`), so the browser HTTP cache never matches and the 383 MB is refetched even with validators.
- The compile itself is 2 to 4.5 s for 383 MB (measured warm from the HTTP cache, 50 ms to headers, 4.3 to 4.8 s, 2.1 s once the machine was quiet). V8 code caching did not engage (warm 2 and warm 3 compile as slowly as cold), and a compiled `WebAssembly.Module` cannot be stored in IndexedDB any more, so "cache the compiled module in IndexedDB" is not an option; only the HTTP cache of the bytes is.
- Root cause of everything that is left: the wasm is far too big. Code section 366 MB, data 14.9 MB, 702 725 functions (98 844 above 1 KB hold 239 MB, 1 233 above 10 KB hold 21 MB, largest 182 KB), 17.5 MB of byte-identical duplicate functions only, names already stripped (`strip = "symbols"` is effective: only a `producers` section remains). The prototype profile (opt-level s, thin LTO, assertions on) produced 245 MB; the browser profile (opt-level 3, 16 codegen units, no LTO) produced 383 MB.

## 2. Fixes made (TS, live in the repo, tests green)

1. Gzip delivery for large served files: `🧰️framework/🔨️modules/🖱️ui/🎨️styling/🏗️builder/🌐️vite/📤️file-serving/🟦️.ts` (`serveFileWithValidatorsV1`) now answers a large (1 MiB and up) wasm, js, json, bin, css, svg or semio file from a persisted gzip sibling when the client accepts gzip: own validator (`-gz`), `Vary: Accept-Encoding`, `Content-Encoding`, `Content-Length` of the sibling. Siblings live in `os.tmpdir()/semio-served-gzip`, keyed by path, size and nanosecond mtime, are made once (level 1), shared between concurrent requests and servers, written beside the final name and renamed in, and stale revisions are removed (`📤️file-serving/🗜️gzip/🟦️.ts`). A request is never held for a compression: the first request of a revision is answered plain while the sibling is made in the background; `staticDirVitePlugin` additionally pre-warms every eligible file under its root once the dev server listens, so the first browser load of a freshly started server finds them.
2. Content-addressed core URLs: the generated component bridge (`🏗️materialization/🌉️component-bridge-source/🟦️.ts`) asks the factory for each core as `?h=<first 32 hex of receipt wasmSha256>` instead of the page-boot `?v=`; falls back to `?v=` when there is no receipt. The file server answers a request with `?h=` as `Cache-Control: public, max-age=31536000, immutable`. Result: a reload fetches nothing (measured 36 to 72 ms to headers instead of a full transfer) and the cache holds the gzip body (90 MB instead of 383 MB, which also fits Chrome's per-entry disk cache limit).
3. Not changed on purpose: the `rebuiltAt`/`bootVersion` stamp semantics of `PluginSource` (replay-versus-hot-swap routing depends on them; the content hash made them unnecessary for the cores).

Tests (all pass): `🧰️framework/🔨️modules/🖱️ui/🎨️styling/🧪️tests/🧩️suite/📦️asset-delivery/🟦️.ts` (23 tests; new: eligibility by size/kind/`q=0`, plain-first then gzip with its own validator, 304 on the `-gz` tag, plain bytes without the encoding, HEAD, immutable on `?h=`, rewrite invalidates the sibling, pre-warm, 3 concurrent requests; gunzip with node zlib as the independent oracle) and `🌉️component-bridge-source/🧪️tests/core-url.test.ts` (3 tests: factory asks by content, two reloads with different `?v=` ask the same URL, fallback without receipt).

## 3. Measured effect (real 383 MB core, repo file server in a separate port, same loaded machine)

- First ever request (sibling being made): plain as before (a first version that waited for the compression cost 20.4 s, which is why the sibling is now made in the background).
- Cold, fresh profile, sibling ready: fetch plus `compileStreaming` 7.2 s total, 87 ms to headers, 90.5 MB on the wire (against 14.0 s measured in the page for the 3D boot, 5.8 s for the quiet 2D boot).
- Warm (HTTP cache, same URL): 32 to 72 ms to headers, compile only: 2.1 to 8.1 s depending on machine load.
- Expected on the matrix (N parallel boots, one server): the 383 MB per boot becomes 90 MB (4.2x less server throughput), and after the first boot of a revision the bytes come from the browser cache.

## 4. Needs a restart or rebuild (not done: the matrix owns :6086 to :6089 and the wasm build)

- Dev servers must restart to load the new file server (server-side config modules). The bridge change needs one `native-fem-materialize.ts` run (no wasm rebuild; use `--preview` first).
- Size is the remaining lever, and it is Rust-side. Proposal for the coordinator's next wasm build, in this order: (a) browser profile `opt-level = "s"` for everything (prototype's "s" plus thin LTO measured 245 MB with assertions on, so expect about 180 to 220 MB without them), `"z"` for cold crates (describe, codec, schema, tools); (b) `lto = "fat"`, `codegen-units = 1` for the component crate and the framework crates it links (dedupes generic instantiations across crates: 702 k functions is mostly distinct monomorphizations, not byte duplicates); (c) `wasm-opt -Os` as a post-link step behind the tool-neutral post-link interface (`🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🛠️post-link`, binaryen is not installed here; typically 10 to 20 percent and faster compile); (d) one build with names kept (`strip = "none"`, `debug = 0`) to attribute the 98 k functions above 1 KB per crate (`fem-wasm-function-histogram.py`, then twiggy or `wasm-tools`), because only attribution tells which generic families (codec/schema/reactor) dominate. Target arithmetic: compile and transfer scale linearly; under 5 s to an interactive model needs a core of about 100 MB (compile about 1 s, 20 MB gzip) plus the dev waterfall, so (a) to (d) together must reach 4x; (a) alone will not.
- Page-side overlap (next step, not done): the page knows the core URL only after the descriptor is acquired (5.0 s 3D, 3.5 s 2D), so the 4 to 5 s dev waterfall and the wasm fetch are serial. With the content-addressed URL the dev server can inject the core URL list into `index.html` and the page can start `compileStreaming` at t=0 and seed the shard worker through the existing `ShardCoreModules` seed channel; saves up to the waterfall time. The waterfall itself (about 230 module requests behind the stat-guard freshness check) is dev only; production bundles do not pay it.

## 5. Guards

- `ShardCoreModules` compile-once law (existing), new gzip/immutable delivery laws and the core-URL law above.
- Not added: a hard byte budget on the core (`receipt.wasmBytes`): it would fail today. Proposed once the size work lands: `wasmBytes <= 120 MB` and `gzip(core) <= 25 MB` in the receipt law, plus the probe's instantiate/compile counts (`compileStreaming` 3, `instantiate` 3 per boot, 1 compile of the 383 MB core).
