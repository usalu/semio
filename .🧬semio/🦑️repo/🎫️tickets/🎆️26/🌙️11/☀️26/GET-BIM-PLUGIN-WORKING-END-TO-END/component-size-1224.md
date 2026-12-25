# 📏️ Size of the BIM WebAssembly component (1223c), 2026-12-24

Measured on a copy of `~/.frz/bim-component-1223c/semio_hub_bim_component.wasm` (214,765,490 B; core module 214,670,095 B, identical in size to `~/.frz/site-1223e/dist/🔌️plugin-modules/🏬️bim/…core.wasm`). Nothing was built or downloaded. No project file or `~/.frz` file was changed.

Machine load during measurement: the 1223e build was running; load average 6–11 (13 h uptime), swap 2.5–3.0 of 4 GiB used, 26 GiB disk free. My peaks: brotli q11 284 MB / 262 s; rlib attribution 774 MB / 140 s; other passes ≤ 370 MB. Times below are therefore slow-side.

## Where the bytes are (measured)
| Part | raw | gzip -6 |
|---|---|---|
| code | 194.9 MB | 29.1 MB |
| data (5.6 MB of it zeros) | 18.1 MB | 3.47 MB |
| element, function, other | 1.7 MB | ~0.8 MB |
| custom sections (`component-name` 17.6 KB, `producers` 3×) | 18 KB | ~0 |
| **whole** | 214.8 MB | **33.47 MB** (-9: 33.21) |

No `name` section, no DWARF. 648,464 functions.

## Measures
| Measure | Saving | Cost | Risk / status |
|---|---|---|---|
| Serve brotli q11 instead of gzip | **measured: 16.44 MB vs 33.21–33.47 MB (−17 MB, −50 %)**; q9 19.18 MB (18 s); q5 22.12 MB (3 s) | 262 s per publish at q11; no rebuild | The deploy folder has `.nojekyll` (GitHub Pages style): such a host picks the encoding itself. Needs a host that sends `Content-Encoding: br`, or a precompressed `.br` plus a decompressor in the loader (browser support for brotli `DecompressionStream` not verified). Smaller download only; compile time unchanged |
| Fold byte-identical functions | **measured: 11.15 MB raw (5.7 % of code, 131,510 functions); gzip −0.89 MB** (first round only; folding can cascade) | A pass of our own or wasm-opt `--duplicate-function-elimination` | wasm-opt cannot run here; table/element identity must be kept. Helps engine compile time about in proportion (estimate) |
| Reduce generic instantiation in the framework value/retirement/job layer and the actor input decoder | estimate: the largest code lever; size of gain unknown | Source refactor (type erasure / `dyn`) | May slow hot paths. Evidence below |
| `opt-level="z"` | estimate only, not measured | Full rebuild of ~1,168 units | Slower guest code |
| LTO (fat/thin) for this component | estimate only | Full rebuild, much more link memory (link already 3.8 GB with LTO off) | Does not fit this machine reliably |
| Release instead of prototype | estimate: small. Only differences: debug assertions and overflow checks off, nine BIM crates from opt 1/64 units to "s"/16. opt stays "s", LTO stays off, release compute crates go to opt 3 (can grow code). Upper part measured: 31,172 `panic_const` call sites in 134 MB of scanned rlib code (all kinds; at ~20 B each ≈ 0.6 MB, <1 %). Cost of `ub_checks` not measured | Everything recompiles (hours) | See `component-optimised-1223.md` |
| Load JSON schema / JSON text as data | **measured upper bound: 2.64 MB raw, 0.26 MB gzip** | Loader + schema-first packaging | Low gain |
| Split codecs (glTF, PDF) into lazily loaded components | **measured lower-confidence: PDF 0.63–0.79 MB raw (~0.2 MB gz), glTF ~0.1 MB** | New component boundary | Very low gain |
| Move IFC catalogs to data | **~0: they are not in the component** | — | Suspect ruled out |
| Strip names / debuginfo / producers | **measured: ≤ 18 KB** | — | Already stripped |

## wasm-opt
Only Binaryen 130 exists (`.cache/b/t/m/binaryen/130/darwin-arm64-*/bin/wasm-opt`); no `wasm-tools`, `wasm-strip`, `twiggy` on PATH, in `.cache` or `node_modules` (depth 5). `/opt/homebrew/bin/brotli` exists. Not retried: `component-optimised-1223.md` shows that even the no-pass run reached 2851 MB and was killed (repo estimate ≈ 7 GB), and every pass, strip included, loads the whole module first. Splitting with `wasm-split` needs the same load.

## Profile (from `component-optimised-1223.md` and `🎚️mode/🦀️profile`)
| | prototype (1223c) | release |
|---|---|---|
| opt-level / codegen units | "s" / 16 (nine BIM crates 1 / 64, `.cargo/config.toml:83-`) | "s" / 16 |
| LTO | off (`semio-hub-bim-component` is in `componentLinks.prototype.lean`) | off (release default lean) |
| debug assertions, overflow checks | on | off (`🟦️.ts:104`) |
| strip / trim-paths | symbols / object | same |
| share-generics | yes (`.cargo/config.toml:45`) | same |
| panic | target default for wasm32-wasip2 (abort) | same |

## Which crates carry the size
No link map. Two independent, partial methods.

**A. Match linked function bodies against wasm32 prototype rlibs** (`/Users/ueli/.l/3f08/x/p-16c1dec9`, relocation fields masked). Matched to one crate or group: 61.6 MB. Identical in several crates: 27.1 MB. **Unmatched: 105.2 MB**, mostly because the BIM crates' rlibs are no longer in the lane. Largest unique owners: `semio-plugin-actor-input-decoder` **7.75 MB** (the crate has 689 source lines: `…/🔌️plugin/⚛️reactor/🎟️context/🌉️call/📥️input/🛬️decoder`), `os-store-space` 2.31, `plugin-runtime-ops` 1.42, `os-history-schema` 0.77, `os-store-replay` 0.54, `reactor-turn` 0.52, `tool-run-entities` 0.50, `framework-kernel` 0.50.

**B. Panic-location file paths referenced by each function** (65.5 MB labelled directly, the rest takes the preceding label, so rough). Framework 109 MB; remapped `/semio/module/…` paths whose crate cannot be told 68 MB; BIM other 11.0, BIM mutations 1.8, BIM io 0.7, IFC 0.6, PDF 0.8, glTF 0.1, IFC 2x3 0.02, IFC4 0.00 MB. The BIM figures are lower bounds (BIM code under `/semio/module` or with no panic site is not counted as BIM). Heaviest labels (they name inlined panic sites, not the owning crate): `🌱️value/🎟️control/🧬️contract/🎟️work-action/⚙️operation/🦀️.rs` 8.8 MB, `alloc/raw_vec` 7.8, `value-native-record-machine` 7.0, `value-retirement` 5.5 (+1.5 support), `framework-job` construction 4.8, `btree/node.rs` 2.8.

**IFC catalogs:** the newest `stdio-ifc4-catalog` and `stdio-ifc2x3-catalog` wasm rlibs hold 27 B of code each, and the data section has only 4 `IfcWall` / 10 `IFCWALL` strings. BIM depends on glTF/PDF codecs at e.g. `🚪️io/📤️export/🏗️ifc/📦️packages/🦀️rust/Cargo.toml:64`, `…/📤️export/📄️sheets/…/Cargo.toml:57-71`; on IFC only `ifc-2x3-base` and `ifc-2x3-base-model`.

## Data section and later loading
3.47 MB gzip in total (10 % of the download), so even moving all of it out saves at most that. 9.2 MB of it are text runs ≥ 200 B: string pools 6.6, JSON schema 2.0, other JSON 0.6 MB. Nothing found justifies a component split for size: the weight is monomorphised framework code that every path uses.

## Recommendation
1. Brotli at delivery (half the download, no rebuild).
2. Attribute properly in the next build: keep one unstripped link or a `-Wl,-Map` of the component, then attack the actor input decoder and value/retirement instantiations.
3. Duplicate-function folding as a later build step.

## Ten largest crates matched to the linked code (method A, lower bounds; 160 MB of 195 MB unmatched or ambiguous)
| Crate | MB | Guess why |
| --- | --- | --- |
| `semio-plugin-actor-input-decoder` | 7.75 | a few lines that instantiate the generic stepped JSON receiver for the whole `ActorInput` type |
| `semio-os-store-space` | 2.31 | generic store machinery instantiated for space history |
| `semio-plugin-runtime-ops` | 1.42 | one instance of each runtime operation per artifact type |
| `semio-os-history-schema` | 0.77 | derived codecs and retirement for history records |
| `semio-os-store-replay` | 0.54 | stepped replay generics |
| `semio-plugin-reactor-turn` | 0.52 | turn state machine over the input types |
| `semio-framework-tool-run-entities` | 0.50 | derived codecs |
| `semio-framework-kernel` | 0.50 | shared contracts, derived codecs |
| `semio-plugin-decl-views` | 0.46 | derived codecs of view declarations |
| `semio-framework-2d-booleans` | 0.40 | geometry algorithms |

The guesses are from crate names and, for the first, its source (`advance` over `OriginalJsonOutputSource<ActorInput>`); not proven.

## Link map for the next component build
`wasm-component-ld` takes `--Map <file>` (checked in its `--help`). Set it for the component's own link only, so that nothing else rebuilds: in a `build.rs` of the component crate `semio-hub-bim-component`, print `cargo::rustc-link-arg-cdylib=--Map=<absolute output path>`. Do not add it to `.cargo/config.toml`: target rustflags change every unit's fingerprint. Not tried; the map is written before symbols are stripped from the module.
