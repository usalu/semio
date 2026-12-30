# Static production site of the PDF 1.7 editor (pdf.semio-tech.com)

State at 2026-12-24 20:25: the site builds, passes the audit and boots from a plain static server, with the **old** staged modules (`--stale`, built 00:28Z). It is not ready to publish: not rebuilt with the new modules or with the last two fixes, the title is lost on reload, and the stale modules log console errors.

## Commands

From the workspace root, `T` = this ticket folder:

```sh
export SEMIO_MACHINE_STATE_DIRECTORY="$HOME/Library/Caches/semio/state/3f08bbea"
repo capacity run --memory=5120 -- repo tools exec --light bun -- "$PWD/$T/build-pdf-site.ts" build prototype [--stale]
python3 -u -m http.server 6261 --bind 127.0.0.1 -d "$T/🗑️generated/site" 2> "$T/🗑️generated/site-server.log"
PDF_PANE_URL=http://127.0.0.1:6261/ PDF_JOURNEY_OUT=site-journey repo "$T/pdf-site-journey.ts"
python3 "$T/make-site.py" "$T/🗑️generated/site" <deploy checkout> pdf.semio-tech.com
```

`build-pdf-site.ts audit` audits an existing tree. `--stale` accepts staged modules that lag behind the sources. The last command is the coordinator's and was not run.

## What the build script does without the project graph

- Closes `stdio` + `stdio-pdf` over the generated catalog and writes the playground session.
- Copies the canvas runtime assets into their marked stage trees (nothing had staged them).
- Runs the Vite build of `✏️s/🧑‍💻dev/🎭️variants/📘️stdio-pdf`, then writes `404.html`, `CNAME`, `.nojekyll`.
- Audits entry files, source maps, machine paths, secrets, loopback addresses, references, component cores, file and total size, gzip size per kind.

## Product causes found and changed

| Cause | Change |
| --- | --- |
| Component cores are 249 MB and 311 MB (prototype profile), above the 100 MB file limit of GitHub Pages. The gzip payload path existed but the production build never enabled it. | `🧑‍💻dev/🚚️distribution/🔌️components/🟦️.ts` passes `gzipComponentCores: true` |
| The closed distribution chunk layout had no owner for the chunks of this variant, so the production build failed | `🧑‍💻dev/🚚️distribution/📇️layout.json`: React renderer facade and its CSS, host ports, four shared kernel/identity modules, the pdf.js worker address |
| The flow engine wasm was 108.5 MB (76.8 MB of it the name table), above the file limit | the same plugin strips debug sections and names from bundled `.wasm` with `stripWasmDebugSectionsV1` |
| The React refresh preamble was written into the production HTML (`/@react-refresh` 404) | `🔖️source-freshness/🟦️.ts` injects only with a dev server; test added in `🧪️tests/🧹️config/🟦️.ts` |
| The page had the generic title and no description or noscript text | `page` (en, de) in the PDF variant's Vite config |

## Measured

Build (queued, `repo capacity run`): Vite `built in 10.84s`; admission took about 90 minutes behind a component compile.

The tree that was audited and booted is that build **plus two edits made by hand to the output**, equivalent to the two last fixes: name sections stripped from the four bundled engine wasm (with the same function), and the refresh preamble removed from the three HTML files. No rebuild has confirmed that the fixes produce this tree.

| Audit | Result |
| --- | --- |
| Files, size | 1694 files, 349.72 MB (245.99 MB gzipped) |
| Problems | none: no file over 100 MB, under 1 GB, no source map, machine path, secret or missing component core |
| Largest | `stdio` core 44.84 MB, `stdio-pdf` core 42.02 MB (gzip payloads), flow engine 31.7 MB, graph engine 9.2 MB, renderer JS 11.1 MB |
| Loopback text | 2: `http://127.0.0.1:7777` (fallback when `location` is undefined, renderer), `127.0.0.1:8787` (sync placeholder text and dev catalog row, bootstrap) |
| Unneeded weight | about 90 MB of images of other apps under `🖼️assets` |
| Engine wasm stripped | flow 108.5 to 31.7 MB, surface 10.4 to 5.9, graph 18.5 to 9.2, editor 5.9 to 4.5; all `WebAssembly.validate` |

Journey (`pdf-site-journey.ts`, Chromium, `python3 -m http.server` on 6261, English and German, fresh profile):

| Check | en | de |
| --- | --- | --- |
| Boots and paints the new document's page (2.2 s / 2.1 s on loopback) | pass | pass |
| `documentElement.lang` set with no stored preference; no domain in link previews | pass (`en`) | pass (`de`) |
| New document: title, text, save as PDF 1.7 | pass | pass |
| Opens the two-page fixture and paints it | pass | pass |
| No request for `semio-backbone`, `semio-blob` or `_semio` | pass | pass |
| Edit, reload, document still there | **fail**: text restored, Title field empty | **fail**: same |
| No console fault, no refused request | **fail**: no 404, but guest `DEBUGREFUSE` errors | **fail**: same |

`DEBUGREFUSE` does not occur in the current `stdio` sources, so it is expected to vanish with new modules (inference).

First load (boot to painted page): 49 files, 73.7 MB, 53.9 MB as gzip would send it; 44 MB of that is the `stdio-pdf` core, 5.8 MB the typst fonts, 2.3 MB the renderer. The `stdio` core (47 MB) is not part of it.

`crossOriginIsolated` is false and `SharedArrayBuffer` undefined in the page; the editor works without them.

Tests run: gzip cores and strip-debug suites, 9 pass; refresh plugin handler checked with and without a dev server.

## Open

- Rebuild with the new modules (without `--stale`), then run the journey again.
- Title lost on reload (persistence owner).
- `document.title` is `stdio · pdf · 1.7 · any` at runtime, replacing `semio PDF` (shell).
- Release profile: no release modules exist; prototype cores are the bulk of the first load.

## Not verified

- A rebuild with the last two fixes; the production-browser-artifacts test and the `config` test file as a whole.
- GitHub Pages itself (headers, compression, emoji and `_` paths), other browsers, phones, the `404.html` route.
- A second visit with a warm cache.

## Process note

While queued, the coordinator asked for one direct `bun` build. I made three short direct runs (each fixing one layout owner); the third was ended by SIGTERM with no message, which I took for the memory guard, and returned to the queue.

## Publishing blockers, source changes made after the first boot (not yet rebuilt)

| Topic | Change |
| --- | --- |
| Other apps' images | a pinned (non-host) build uses `semioReferencedAssetsVitePlugin`; simulated on the first site: 45 referenced files, 1.07 MB instead of the whole asset root (about 175 MB) |
| Window title | `🏛️ShellHost/🏷️page-title`: a pinned app shows the page's `<title>`, preceded by the opened document's name; the name is not restored after a reload. Unit test: 1 pass |
| Loading text | `page.loading` (en, de) in the PDF variant; the builder's `page` type admits `loading` |
| Loopback text | sync placeholder is `hub.example.org/…`; the renderer's no-`location` fallback is empty. **Still there:** the `s` playground row's `hub: http://127.0.0.1:8787` in the bootstrap bundle, pulled in by the entry's `composeSpecificOsCatalogV1` through the generated catalog |

Server port for the journey is now 6262.

## Release profile (read from source, not built)

- Component settings in `🏗️build/🎚️mode/🦀️profile/🧬️schema`: release components are "lean", `component-lean` = `opt-level=s`, 16 codegen units, **LTO off**, `strip=symbols`, assertions and overflow checks off. The prototype component is already `opt-level=s` with **thin LTO**. Release is therefore not a size profile relative to what is staged.
- `wasm-opt -Oz` runs only on cores up to 128 MiB (`maximumOptimizedCoreBytes`). The staged cores are 237 and 297 MB, so only the strip passes would apply.
- Estimate: no reliable figure. From these settings there is no reason to expect a much smaller core; dropped assertions help, lost LTO hurts. The only measurement nearby is another component (FEM: 383 MB at `opt-level=3` against 245 MB at `s` with thin LTO), which does not compare release with prototype here.
- What would shrink it: thin LTO for these two release components (profile policy), or getting cores under 128 MiB so `-Oz` applies. Both are Rust-side work.
- Cost: a full compile of both components in a new profile. The prototype describe took 107 min 53 s for 2100 units (`COMPILE-LANE-2026-12-23.md`), with 5.7 to 6.3 GB booked; expect at least that. Disk: that run left 13 GB free.
- Commands (not started):

```sh
repo components describe stdio stdio-pdf --profile release --snapshot-root <snapshot>
repo components describe stdio stdio-pdf --profile release --snapshot-root <snapshot> --facet browser
repo capacity run --memory=5120 -- repo tools exec --light bun -- "$PWD/$T/build-pdf-site.ts" build release
```

The release build also needs release engine packages, flow runtime and fonts in the products root; none were checked.

## Compression and second visit

- Component cores ship gzipped and are inflated in the browser, so they do not depend on the host. Whether GitHub Pages compresses `application/wasm` was not verified; the engine wasm is not part of the first load.
- The stdio core is not requested before the first painted page. The typst fonts (8.8 MB, 5.8 MB gzipped) are: they are a named asset the guest expects with its first turn, so deferring them is a guest change.
- GitHub Pages sends a short `max-age` (600 s, from general knowledge, not measured) with validators, so after that a repeat visit revalidates and receives `304` for unchanged files. File names under `🧶️bundles` are hashed; the cores are addressed with `?h=<component digest>`. The journey now records what a reload fetches again.

## Build memory

`build-pdf-site.ts` under `bun --smol`, `BUN_JSC_forceRAMSize=2147483648`, `reportCompressedSize: false`, `maxParallelFileOps: 4`: admitted with `repo capacity run --memory=3072`, peak memory footprint 2.58 GB, maximum resident 3.32 GB, `built in 23.12s` (earlier direct trial: 4.15 GB footprint, 3.46 GB resident, stopped before the end). Cores were already streamed to gzip after the bundle; the memory was the bundler's. Set `SEMIO_REPO_SELF_REINSTALL=off` before repo commands.

## What the 44 MB core is (staged `stdio-pdf`, 296.7 MB)

| Section | Raw | gzip -6 |
| --- | --- | --- |
| code (622,795 functions, median 128 B) | 289.0 MB | 34.9 MB |
| data (7.8 MB printable text) | 20.7 MB | 6.4 MB |
| element, function | 1.4 MB | 0.7 MB |

- No name section or other custom section, and no unstripped copy or wasm32 rlib of this build remains, so bytes cannot be attributed to crates or functions by name.
- Function sizes: below 256 B 37.6 MB, to 1 K 69.7, to 4 K 84.4, to 16 K 67.1, larger 29.2. The 20 largest are 1.9 MB together: there is no single hot spot.
- Byte-identical function bodies: 104,339 functions, 16.8 MB (5.8 %), removable by a duplicate-function pass (not run; `wasm-opt` is skipped above 128 MiB).
- Strings name 420 crates, the most from `semio-s-artifact-stdio-pdf-*`, including a `semio-s-artifact-stdio-pdf-tests-*` crate: test code paths are linked into the shipped component (worth a Rust-side look).

| Compression of this core | Size |
| --- | --- |
| gzip -6 as shipped | 44.1 MB |
| gzip -9 (CLI) | 41.7 MB |
| brotli -q 9 | 22.7 MB |
| zstd | not measured (no tool) |

`DecompressionStream` in the journey's Chromium 156: `gzip`, `deflate` yes; `brotli`, `br`, `zstd` no (`probe-core-codecs.ts`). Brotli would therefore need a decoder we ship, or a host that sends `Content-Encoding: br` (Pages: not for files we pre-compress). Other browsers were not tested.

Streaming: the shard worker hands the inflating stream to `WebAssembly.compileStreaming`, which may compile while bytes arrive. The measurement cannot show it, because compiling the whole core takes only 0.17 to 0.21 s (lazy compilation): at 50 Mbit/s download alone 7.08 s, the pipeline 7.25 s. Download size is what matters.

Realistic reductions, without changing Rust sources:

1. **Publish the PDF 1.7 editor shard instead of the aggregate.** A `semio_hub_stdio_pdf_1_7_editors_component.core.wasm` from the 2026-12-22 snapshot is 173.6 MB, 24.9 MB gzipped (-43 %), 14.6 MB brotli. It needs the variant's catalog to select the shard and a describe of it; its age and suitability were not checked.
2. Brotli with our own decoder: about -48 % on whatever core ships.
3. Duplicate-function elimination: at most 16.8 MB raw; compressed gain unmeasured and likely small.

## Rebuild of 2026-12-24 ~21:30 (old modules, all TypeScript changes built in; replaces the first boot's results)

No hand edits to the output this time. Audit passed.

| Check (en and de) | Result |
| --- | --- |
| Boot, new document, save, open a PDF, painted | pass |
| Title `semio PDF`; `2️⃣two-pages.pdf · semio PDF` after opening | pass |
| `lang`, no preview domain, no backend request, no 404 | pass |
| Edit, reload | **fail**: text restored, Title field empty |
| Console | **fail**: guest `DEBUGREFUSE` from the old modules |
| Second visit, same browser profile | 0 requests (heuristic freshness on the python server); ready in 4.1 s against 5.3 s |

First load before: 49 files, 73.70 MB, 53.93 MB gzipped. After: the same within 0.1 %. The asset change reduced the deployed site, not the first load. Repeat visits: before, the bundled plugin source stamped `?v=<now>` on module files so each visit fetched them again; it now stamps the host document's `Last-Modified` (`🎠️kernel/🔌️plugin-source`), bundled-source test passes.

Deployed site before and after: 1694 files, 349.72 MB (245.99 MB gzipped) to 250 files, 184.72 MB (112.92 MB gzipped). Core size analysis: `CORE-SIZE-2026-12-24.md`.
