# Staffage completion

## Catalog

The 390 existing IDs cover all 9,360 combinations of asset, style and scale. The six styles are realistic, goofy, aquarell, manga, futuristic and retro. Each has a drawing in elevation, front and plan and a 3D body at 1∶50, 1∶100, 1∶200 and 1∶500. All manifest entries report authored completion. No asset was added.

The original gap list comprised 77 assets at 1∶500 and seven of those at 1∶200. The same ticket already held much of the modeling work. Final checks exposed nine outdated availability records, outdated English and German descriptions, realistic model validation errors and styled silhouettes that did not match their volumes closely enough. The repairs preserve the existing IDs and validation thresholds. At small scales some skeletal, support and thermal markers are deliberately widened for print. Treat them as diagram symbols.

* [All 504 restored drawings](matrix.md) passed 1,512 view comparisons at or above 95% intersection over union in the default pose. The minimum was 95.055% on the retro duct fan elevation. All 84 realistic drawings met the office-laser profile.
* [Style validation](🧾️style-validation.md) covers every non-realistic style at all four scales. The manifest validator reported zero issues. The new language-neutral complete-matrix scenario returned no gaps in TypeScript or the independent Python JSON Schema implementation.
* Modeling notes cover [equipment](equipment.md), [other models](remaining.md), [vegetation](🧾️vegetation.md), [components](🧾️five.md), [appliances](air.md), [animals](animal_styles.md) and [small objects](🧾️strings.md).

## Site and shared tools

The build worker now selects its own runtime flags. Deferred modules check the revision again when writing the release so changes on a shared checkout cannot be packaged with the wrong cache key. The regression test changes a source file between loading and writing. Native Vitest discovery separates suites from feature adapters. The model splitting oracle follows transitive imports.

The site TypeScript check passed with no emit. [Framework corrections](🧾️repo-types.md) passed 24 targeted tests. The native build also needed its reserve calculation import and a generic cleanup reader, and the UI build interface needed its bundle output and write hook types. The compile-health key length of 200 was inferred from the existing 400-character message limit.

Native checks supplemented the fleet runner while its graph and memory queues were busy. Tests ran on macOS with Chrome. Windows, Linux and devcontainer execution were not independently exercised. The running chat coordinated the task with a Sol planning agent, Terra exploration and implementation agents, and Astra modeling agents. The host selected the main chat model.

## Release verification

The full catalog checker passed on all 77 affected assets with physics, print and model budget checks enabled. The insulated copper pipe coils needed a native Node run with a bounded heap after the host stopped the original Bun runs. No validation was skipped for that model.

The Vite release built 2,725 modules in 29 minutes 26 seconds. This build began before the new revision guard was added. The guard was tested separately, including the case of a source file changing during a build. After the build completed, [the release audit](verify-release.mjs) checked all 390 realistic revisions and 1,950 style payloads against disk. It found zero stale or missing modules, no unfinished markers, no reported model issues and all 45 CSS resources present. The build warnings about cursor URLs resolved to actual static files. [The module graph audit](graph.mjs) used es-module-lexer to check seven 3D and export markers. All appeared in lazy modules and none appeared in the initial load.

[Chrome](browser.mjs) opened the release, searched for the European hedgehog, paused playback, selected 1∶500, switched among all six styles and four drawing layouts, opened the 3D canvas, switched languages and compared two views. A playground placement survived a switch to floor plan, 3D and a page reload. No page errors or failed HTTP responses were observed. The server returned 404 for an unknown path.

Real downloads passed checks for SVG, PDF, DXF, GLB, binary FBX and model JSON. PDF.js parsed the page and its drawing operators with two standard font lookup warnings. The Khronos validator found zero GLB errors. The other four checks cover file structure or signatures. This smoke run does not exercise every format or every model interactively.

The native site suites passed 10 tests. Feature checks passed for catalog release, flow workers, browser externalization, stale-chunk recovery, findings workers, deferred payloads and model classification. Eight English and German layout cases passed in Chrome. The [site notes](🧾️site.md) describe the adapter harness. The real bundle graph was inspected directly to avoid another full release build for the model-split adapter.

The release is served at [127.0.0.1 on port 6072](http://127.0.0.1:6072/). If the local process ends, run the ticket's `serve.mjs` with Node, the site's `📦️packages/🟦️typescript/dist/release` directory and port 6072. No external publication took place.

## Preview memory

An early Chromium measurement counted 413,598 allocated nodes after ten seconds. That counter includes detached frames awaiting garbage collection. [The independent probe](nodes.mjs) counted all connected nodes with a tree walker and sampled the Chrome counters on either side of garbage collection. The document held at most 19,005 nodes in those eight samples. The test now records the allocation count and checks the same 400,000 limit against retained nodes after collection. This measures retention and does not guarantee a ceiling on transient allocations.

The 40-second subject passed with the following readings. A separate 40-second run with browser observers passed the idle callback, long task, preview mutation and document size checks.

| Elapsed seconds | Animated | Still | Live points out of 8,000 | Allocated nodes | Retained nodes |
|---:|---:|---:|---:|---:|---:|
| 5 | 14 | 39 | 7,989 | 165,200 | 76,898 |
| 10 | 15 | 38 | 7,991 | 318,218 | 78,336 |
| 15 | 15 | 38 | 7,989 | 271,656 | 77,372 |
| 21 | 15 | 38 | 7,988 | 108,928 | 77,182 |
| 26 | 15 | 38 | 7,995 | 158,981 | 77,947 |
| 31 | 14 | 39 | 7,984 | 141,375 | 77,635 |
| 36 | 15 | 38 | 7,982 | 136,874 | 79,754 |
| 41 | 14 | 45 | 7,983 | 94,810 | 81,198 |

A separate 40-second run of `nodes.mjs --natural` without forced collection peaked at 347,291 allocated nodes and 22,962 connected nodes across eight samples. The site typecheck passed again after the instrumentation change.

## Full archive

[Route checks](routes.mjs) opened 85 release URLs in Chrome. They covered every restored asset and scale combination, rotating the six styles, and a house to include all ten categories. Each displayed the selected asset's SVG and requested scale without failed responses or page errors.

All 52 React suites passed with 488 tests and one long scenario excluded at the default level. That remaining scenario passed separately with `SEMIO_TEST_LEVEL=long` using [the release-backed Vitest configuration](long.config.ts). It ran the existing catalog store and assertions with the shipped payloads. All 390 rows were ready, and the manifest check was empty. jsdom reports absent canvas support in this environment. The real browser checks exercised the canvas and file downloads.
