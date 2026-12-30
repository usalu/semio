# Overview pages in the semio design language: what changed

Landed in the live tree on 2026-12-27 at 13:14 in one batch of 120 files, no commit. The differences found before are in [differences.md](differences.md).

## Shared generator (`🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site`)

- `🎨️style` (new): the page's rules, written from `🖱️ui/🎨️styling` tokens (paints, levels, glass, geometry, type, strokes, motion, focus share). No colour value of its own.
- `🖼️drawing` (new): reads a drawing and refuses anything but line work in the design system's paints. The rules are data: `x-semio-drawing` in `🧬️schema`.
- `📄️pages`: bar with home, language and appearance; site card; editor cards; notices. The same page answers unknown addresses. Loading pages show the same line drawing.
- `📤️publication`: tab icons (`site/icon.svg`, `site/<variant>.svg`) are written for both appearances; `site/<variant>.svg` is now the editor's catalogue icon, no longer the card picture. Both text faces (Anta, Kelly Slab) are linked when the build holds them.
- Site declarations need `glyph` per editor: an icon name of the shared catalogue. A picture with own colours fails the publication and names the file.

## Plugins

- Redrawn: wfc, block, lowpoly, xlsx, raster, flow, shooting, layout, rewriting, dwg, bim, ifc, and the wfc link preview `card.png`.
- New site: gis, fem, puzzle, procedural, nest, process, pdf, remodel, energy, draw, note, gltf, sourcing, cad, forms.
- gis: the map and terrain contributions name the same site. Their build configurations and boot code are the same, so one build can serve both pages.

## Deviations from staffage, on purpose

- The home cell keeps the red frame and icon but its word is in the foreground colour: red text on the light bar is under the 4.5:1 contrast of WCAG AA.
- Phone rows keep the sentence under each name; staffage shows names only.
- The appearance control sits in the bar as three buttons, not behind "Display settings": the page has only that one setting.

## Checked

- Chromium, 27 sites x English and German x light and dark x 375, 768 and 1440 px (324 pages): no sideways scroll, no clipped text, no request outside the site, touch targets of 44 px, both faces loaded, no script error. axe on half of them: no violation. The pages came from the real publication code with a small stand-in build.
- By eye: next to staffage (`https://staffage.semio-tech.com`) at the three widths; hover, keyboard focus, skip link, no-language state, 404 page, loading page.
- 52 tests of the site module pass.

## Not checked

- Safari and Firefox, and a screen reader.
- A real release build of any plugin with the new pages.
- Staffage from source: three modules it imports are missing in this checkout.

## Found, not changed here

- `build-site` exists only where every playground of a crate shares one contribution. gis, puzzle and procedural do not (a mit-bestand playground shares the crate, gis also has two contributions), so their site can be published only with the `publish` command.
- Around 13:09 another edit had replaced `📤️publication` and `🧬️schema` with an older copy plus its own `adopt` option; the `origin` and `card` support was lost. This batch holds both.
- Four engine tests fail because `graph` is never omitted any more (`⚙️engine/🧭️omission`, changed at 12:48): three in `🚚️distribution/🧩️engines/🧪️tests`, one in `📏️layout/🧪️tests`.

## Final runs

- `repo test-file` on 15 related files: 13 pass; the two failures are the four engine tests above.
- `repo typecheck` on the seven site files: nine errors, all on lines older than this change (`📤️publication` line 178, `🧪️tests` lines 498 to 503).
- The live `publish` command was run on a raw build rebuilt from the wfc release of 24 December: start page and bitmap editor work in Chromium.
