# Older Pages checkout size baseline

This is the **older** staged checkout `/Users/ueli/Documents/wfc.semio-tech.com`, not the current in-progress source cut or a release acceptance result. Read-only inspection `20261228T192839868Z-81356-gzwm9e`, `20261228T192856884Z-82187-1la5qv`, and `20261228T192906268Z-82370-9yfhe8` found `.semio-site.json` SHA-256 `c8a4f9a8d3e96a8941a553b479af3ab4f7a1b878e63b8a748a84bd486d58554b`, 42,065 bytes, with 219 manifest entries totaling 98,053,802 bytes. The sum excludes the receipt itself and any unlisted files. Parent separately reported a 219-file verification at 20:16; this audit rehashed only the receipt and seven HTML pages, all of which matched their manifest records.

## Manifest extension totals

| Extension | Files | Bytes |
| --- | ---: | ---: |
| `.js` | 34 | 10,319,962 |
| `.wasm` | 4 | 10,149,645 |
| `.bin` | 1 | 8,757,072 |
| `.000`–`.006` | 7 | 57,863,115 |
| `.json` | 5 | 3,767,727 |
| `.ttf` | 26 | 1,787,556 |
| `.woff2` | 40 | 1,347,936 |
| `.otf` | 4 | 1,317,556 |
| `.mjs` | 1 | 1,232,303 |
| `.semio` | 1 | 538,437 |
| `.css` | 3 | 342,883 |
| `.woff` | 20 | 303,116 |
| `.html` | 7 | 173,298 |
| `.ts` | 30 | 62,325 |
| `.png` | 1 | 55,309 |
| `.svg` | 32 | 33,882 |
| `.ico` | 2 | 1,680 |
| no extension | 1 | 0 |

The seven numbered files are consecutive `semio_hub_wfc_component.core.wasm.gz` parts: six at 8,388,608 bytes and the last at 7,531,467 bytes. Their sum is compressed stored payload, not the decompressed core size or measured network transfer. Manifest ownership groups total 70,309,651 bytes under `🔌️plugin-modules`, 22,054,674 under `🧶️bundles`, 4,331,762 under `renderer-modules`, and 1,121,077 under `🖼️assets`.

Largest other single records are guestslim Typst fonts `🔌️plugin-modules/🪞️vendor/🔤️guestslim-typst-fonts.bin` 8,757,072 bytes; renderer JS `🧶️bundles/⚛️renderer-ZIEUVm0p.js` 7,076,227; Graph engine Wasm `🧶️bundles/🕸️graph/⚙️engine-XdI8nVS9.wasm` 6,128,625; Surface engine Wasm `🧶️bundles/🗺️surface/⚙️engine-Dp2XL9QK.wasm` 4,019,302; WFC module descriptor `🔌️plugin-modules/🀄️wfc/🔣️.json` 1,998,239; PDF worker 1,232,303; backbone worker 1,054,387; WFC JS glue 832,907 bytes. Inclusion in the manifest does not prove every payload downloads on every route.

## Authored pages and preview illustrations

| Route | HTML bytes | Landing illustration bytes |
| --- | ---: | ---: |
| `/` | 42,444 | — |
| `/404.html` | 42,018 | — |
| `/bitmap/` | 19,085 | 487 |
| `/grid2d/` | 16,334 | 545 |
| `/wfc2d/` | 16,776 | 499 |
| `/grid3d/` | 19,850 | 449 |
| `/wfc3d/` | 16,791 | 558 |

Illustration values are their separate `site/<variant>.svg` manifest entries (2,538 bytes total), not runtime canvas snapshots. These HTML sizes are whole files and include embedded markup/configuration, not incremental costs. Each HTML file matched its manifest hash at this observation.

All five editor pages contain the same module script `🧶️bundles/🚀️bootstrap-BnUrUMt4.js` (124,473 bytes) and three `modulepreload` references: `📇️plugin-registry--b8GrhpH.js` (8,901), `🧱️foundation-D0kg8bfl.js` (83,738), and `🥾️playground-boot-BeOh8CTN.js` (5,784). The start and 404 pages contain no external module script or preload link in this bounded HTML parse. References identify authored HTML links only: dynamic imports, cache reuse, service workers, compression, actual transfers, execution time, rendering, and hardware performance were not measured. No checkout file was modified and no server or browser was started.
