# 🥾️ CAD playground from the live tree with native tools (2026-12-24)

Short names as in `brief.md`. `boot-live.sh` (helpers `boot-live.ts`, `boot-live-freeze.py`, `boot-live-imports.mjs`) replaces the managed route and its capacity queue. Logs: `T/🗑️generated/boot-live/`.

## Commands

```sh
cd "T/production"
JOBS=4 ./boot-live.sh cargo cad     # freeze (kept once made) and cargo
./boot-live.sh tools                # done once, keep
./boot-live.sh modules cad          # transpile, describe, bridge; writes the live descriptor pair
./boot-live.sh catalog              # live generated catalog and activation receipt
./boot-live.sh serve                # http://127.0.0.1:6020
```

Extensions later: `cargo <id…>`, `modules <id…>`, `catalog`, then restart `serve`.

## Products

| Product | Made by | State | Time |
|---|---|---|---|
| Frozen sources `~/.sbc/s` | APFS clone without `.cache`, `.git`, `node_modules`, tickets, targets | run | 60 s + 15 s manifest repair |
| Component wasm (cad, 4 extensions) | `cargo build -p <package> --target wasm32-wasip2 --profile prototype` with the driver's `--config` selectors (component-lean: opt-level s, 16 codegen units, LTO off), rendered by `renderCargoProfileConfigurationV1`; own `CARGO_TARGET_DIR`; no wasm-opt for prototype | not measured; coordinator runs it | guess cad 25–40 min at 4 jobs, each extension 2–15 min more |
| Preview2 shims, shard worker | `ensurePreview2ShimVendorAt`, `shardWorkerSource` | run | 3 s |
| Web engines surface, editor, node graph, spatial session | copied from sealed source cut `d9ecc643…` in the products store | run | 3 s |
| Browser module per component | existing `semio-native-transpile` + jco rewrites + host shim + `describe()` probe in node 24 + bridge | run on the cached `aec-building-energy` wasm | 27 s, 389 MB (63 MB wasm) |
| Catalog | `renderCatalogFiles` + `publishCatalogFilesV1` into the live generated folder | render run; publish not run (cad still withheld) | 25–35 s |
| Activation receipt, installed extensions | `publishActivationReceipt` | cad path not run | seconds |
| Session, fonts | existing `browser/prototype/sessions/cad` (21 Dec), `infinite/prototype/fonts` | read and used by the server | none |
| Server | `bun --bun vite --config ✏️s/🧑‍💻dev/🎭️variants/📐️cad/…/vite --mode prototype` | run | ready in 2 s |

Private state: `.cache/b/p/m/browser/prototype/instances/boot-live/cad` (modules, activation, extensions, vite cache). Written outside it: missing engine packages in `…/browser/prototype/wasm-packages`, and by `modules`/`catalog` the committed descriptor pair and `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated`.

## State at 06:45

The CAD editor runs at `http://127.0.0.1:6020`: menu bar, windows Shape, Energy, Building and Structure Classic with a model, no console errors; the Create menu opens. Nothing else was interacted with. Extensions are not loaded.

Times seen: `cargo cad` 47 min at 2 jobs (351 MB wasm), `modules cad` 73 s, `catalog` 18 s plus activation 3 s.

## Heavy steps

The memory warden cancels heavy commands without a capacity grant. Run them as `bash granted.sh <MB> <cpu> ./boot-live.sh <step>`. `serve` ran with `FREE_MB=300 bash granted.sh 1500 2 ./boot-live.sh serve`, so that other builds do not stop it through the memory floor.

Extensions, once their wasm exists: `./boot-live.sh modules <id…>`, `./boot-live.sh catalog`, restart `serve`. The spatial-shape build started 06:23 logged nothing after 06:32 and left no wasm.

## Lost files recovered from the mesh

- `…/🧭️TiledMapHost/🔎️place-search/🟦️.ts` (g1-m07, sha256 `a66652e56157`), placed where nothing was.
- `…/🧭️TiledMapHost/🧪️tests/🧫️fixtures/🛰️direct-raster/🔣️.json` (g1-m07, `504b59d3051c`), placed where nothing was.
- `…/🗺️WorldTerrainLayer/🗺️overlays/🏷️contour-label.ts` replaced by the newer g1-m07 copy (`da6dd35cdae8`), which contains every live line.
- `…/🧊️wgpu/🐚️plugin-bridge/🎛️contributions-and-effects/🟦️.ts`: only the ledger-key cancel additions of the g1-m12 copy were merged; its other changes would have undone the live base64 payload.

## Still without an export

`boot-live.sh imports` now parses all TypeScript below the framework ui, os and CAD: no import lacks a file, 21 names lack an export (`T/🗑️generated/boot-live/sources.log`). The browser entry links. Outside tests these are two wgpu ones (`requestPageCanvasOriginalDecode`, `BrowserFrameDroppedFile`); no peer had a copy that exports them, and they were not written. For `🪪️instance`, `🧾️serve-receipt` and `🧵️turn-dispatch` a peer copy exports the names the tests want but drops live lines, so it was not taken.

## Answers

- Capacity queue: I found no documented option to skip it or to set a fixed grant, and I did not search the broker exhaustively. `boot-live.sh` does not use it.
- Hand-made products: the Vite server accepts them. It reads the activation receipt (no signature, no digest check against sources), the module folders and the engine packages. `ServeScript`, `ActivationScript` and `--serve-existing` check receipts and owners; they are bypassed.
- Minimum to open the editor: the `cad` host component only. Its committed descriptor must speak app channel 27 (today 25, so `cad` is withheld from the catalog). Missing extensions are left out of the receipt; how the editor reports them was not seen.
- Valid finished products (as of 05:00): engines (surface has 40 newer `.rs` files and may differ on the wire), native transpiler (20 Dec), session, fonts. No component wasm is valid for current sources except that the old energy one served as a test input. `cad_geometry` bindings (STEP import) are stale (29 Nov).

## Untested

Extension builds and their loading, editor interaction beyond opening a menu, tests of the recovered files. Descriptor files written by `modules` are assumed byte-equal to `components describe` (same `finalizePluginDescriptor`).

## Static site for cad.semio-tech.com (2026-12-24)

`./publish-site.sh` (after `boot-live.sh modules cad` and `catalog`; `GUEST_MODE=release` for the release guest) bundles with `publish-site.vite.mts`, assembles with `publish-site.ts`, checks with `check-site.py` and replaces `~/Documents/cad.semio-tech.com` except `.git`, `CNAME`, `README.md`, `.nojekyll`. No commit, no push.

- Packed with the repository's `packStaticSite` (16 MiB gzip parts, verified and cached by the shard worker). Saved documents live in the browser (no `VITE_S_HUB_URL` gives `/@browser`). Remote status, presence and hub pills are hidden by CSS.
- Allow-list of runtime file types; one web format per font; `font-licenses.txt` generated from the fonts' copyright records, the OFL text in the repository and the typst-assets notices. That Anta, Kelly Slab, Share Tech Mono, Noto Emoji and the KaTeX faces are under the OFL is taken from their upstream projects; the repository holds licence texts only for Noto and Libertinus.
- Web engines: `build-engines.sh` (release, own clone and target below `~/.sbc/e`, cargo plus `wasm-bindgen` 0.2.129, no `wasm-opt`). Safe copies in `~/.sbc/tools/{bin,wasm-packages,fonts}`; `publish-site.sh` restores them and the bundle fails when one is missing. No other machine that answered had finished packages.
- Seen in the first version (prototype guest, stubbed engines) with `python3 -m http.server`: House opens, a box drawn survives a reload. Not seen since: the release guest, the built engines, the allow-listed tree, a fresh profile, a phone or another browser.
- `check-site.py` cannot see file names a bundle composes at run time. The store lost engines, fonts and sessions once; the cause (a cache collector) is assumed.

### Engines and font seed (state at 17:30)

| Product | State | Sources |
|---|---|---|
| `editor` | built, kept in `~/.sbc/tools/wasm-packages/editor` | clone of the live tree of 16:25 |
| `surface` | built, kept in `~/.sbc/tools/wasm-packages/surface` | clone of the live tree of 16:25 plus one word in the clone: `TransformTool.modifiers` made `pub(super)` |
| `graph`, `spatial-session` | not built; left out of the site by `SITE_WITHOUT` | none |
| typst font seed (8,757,072 bytes) | made with `pack-typst-font-assets`, kept in `~/.sbc/tools/fonts` | frozen tree `~/.sbc/s` |

- `editor` and `surface` are not from the release guest's tree `~/.sbc/s`, and their exports were not compared with a build from it. Neither was loaded in a page. No `wasm-opt`.
- Other machines: the mesh reads of `.cache` answered with no package or timed out; none was used.
- The live tree does not compile for `wasm32-unknown-unknown` here: `surface-paint` reads the private field `TransformTool.modifiers` from `🧭️view-aids`; on the copy of 16:45 `infinite-world-host` also lacked five items of `infinite-world-interaction` and a field. The live tree was left as it was.
- `graph` attempts: frozen tree (`stroke_limited` missing), then a clone with the live `🗺️surface`; its last `cargo check --keep-going` was cancelled by the memory warden and then stopped on request, so the remaining errors are unknown.
- Changed outside own clones: four missing `🎫️tickets` module folders were copied into `~/.sbc/s` (the freeze had skipped them by name; `boot-live-freeze.py` now skips tickets only under `.🧬semio`).
- `build-engines.sh` takes `ENGINE_SOURCE=<tree>` and then never refreezes it. Its own clones and target folders were deleted for disk space.
