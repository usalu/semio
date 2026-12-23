# 🔣️ Flow extension icons

## 🔎️ Finding

The premise "bim references about 26 SVG icons that do not exist" does not hold. All nine extensions, bim included, give schemas and operators **emoji** icons (`emoji:…` or a bare emoji in the operator table). No current extension source names a catalog SVG. `iconId` only survives in the stale generated `🧩️component/🔣️.json`.

Emoji are painted by `compile_emoji_to_svg` from `📚️compiler/🌍️world/🔤️fonts/🔤️NotoColorEmoji-subset.ttf`, which maps 73 code points. **Almost no extension icon is in it, so the canvas paints most operator icons blank.** This is read from the code and the font `cmap`; it was not observed in a running app.

## 🛠️ Changed

| What | Change |
|---|---|
| Missing catalog SVGs (used by `🏙️bim` plugin utilities, failed the existing test) | new `🎨️drawing/↔️dimension.svg`, `🎨️drawing/🔪️section-mark.svg` |
| `brep` catalogue, `brep/generate-metadata.py` | ⬡→🛑 ▭→🖼 ↦→📶 ✥→🕹 ▦→🏁 ↥→🔝 ◜→🪃 ⧉→📑 (no Noto Emoji glyph) |
| `draw/🦀️.rs` | ▭→🪟 ⬭→🥚 ╱→🪡 ▢→🔳 ⬡→🛑 ▱→🔷 ↹→🧱 ∪→🤝 ∩→🔘 ⊕→☯ ⚬→🟣 (same reason) |
| `logic/🦀️.rs` | ≠→⛔ (same reason) |
| `🔣️icons/🧪️tests/🪛️utility-icons` | extension laws, format 4/12 `cmap` reader checked against opentype.js, fixtures |

Contact sheet of the two SVGs (16, 24, 48 px, light and dark): `🗑️generated/icons/contact-sheet.png`, made by `icon-contact-sheet.cjs`. Both read at 16 px and differ from each other and from `ruler`. `list-undrawable-icons.ts` lists extension icons without a Noto Emoji glyph.

## 🧪️ Result

`sh ts-tests.sh icons <test>`: 5 pass, 1 fail. The failure is intended and open: "can paint every icon of every flow extension with the emoji face the canvas installs" lists the blank icons per extension.

## 📌️ Open

- **Decision needed:** how the canvas gets emoji glyphs. Options: (a) fall back to, or install, the in-repo monochrome `🔤️fonts/😀️noto-emoji` outline face (covers every icon after this change; recommended, Rust change in canvas/compiler); (b) rebuild the colour subset to include the used code points (needs a NotoColorEmoji download); (c) replace emoji by handcrafted catalog SVGs (several hundred).
- Regenerate with `repo run @semio-tech/assets:build` (icon pack, `IconName`, digests, README). Not run. Component descriptors of brep, draw and logic regenerate with their builds.
- `🏙️bim` entities `sheets` (`history`) and `coordination` (`zap`) name ids that exist only as `IconName::from` aliases; not touched.

## Follow-up: emoji fallback face

This section supersedes what the report above says about icons the installed face cannot paint.

### How the icons were painted before (read from code, not observed in a running app)

- The browser canvas does not use system emoji. Node icons are painted by the engine (wasm vello) through the icon paint cache; `fillText` only draws text roles. Native uses the same engine. DOM palettes may show system emoji.
- Colour emoji were SVGs holding one raster image, and the themed SVG paint path ignores raster images. Every emoji node icon was therefore blank, not only the uncovered ones.

### What is implemented

- `📚️compiler/😀️emoji`: face per grapheme: colour only if it draws the whole cluster (never for U+FE0E), else the outline Noto Emoji face, else a box with the hex code point. One em cell per cluster, outline glyphs centred between ascender and descender, painted `currentColor`, so they take the theme's icon colour.
- `🪪️icon-codec`: a colour cluster resolves to RGBA (colours kept), everything else to plain SVG; results are memoised.
- `🔌️runtime-assets` (Rust and TS): channel `emoji-fallback`, door `semioSetEmojiOutlineFace`. The browser fetches the face with the other assets (a failure only logs) and native reads it on the first miss. No font subsetter exists in the repo, so the face (888960 bytes) is not subset.
- Fixture `📚️compiler/😀️emoji/🧫️fixtures/🔣️.json`, checked in TypeScript by opentype.js (cmap and GSUB ligatures) and by a Rust test.

### Operator icons

`operator-icons.py` lists the operator rows, `icon-sheet.cjs` renders one sheet per extension (16, 24, 48 px, light and dark) into `🗑️generated/icons`. The sheets imitate the compiler's placement with opentype.js; they are not engine output. `replace-icons.py` applies replacements.

Changed: every emoji shared by two operators of one extension (mostly `brep`), dictionary `toJson`, and these look-alikes: brep `mesh.inspectEdge`, `mesh.fromBrep`, `util.vertex`, `curve.arc`, `solid.fillet`, `measure.area`, `surf.planarFace`, `mesh.mergeCoplanar`; list `indexOf`, `reverse`, `replaceAll`; text `replacePattern`; math `negate`, `vector.rotate`.

Still weak at 16 px: the rings and circles in brep, the moon phases of math `acos`/`asin`/`atan`, the arrow squares (`min`, `max`, `floor`, `ceil`), and fine drawings (cranes, books, compasses).

### Verification and open points

- Passing: utility-icons (7), module routes, staging, canvas bundle.
- Failing: canvas ownership "icon pack carries exactly the vendored SVG sources" (the two new SVGs need `repo run @semio-tech/assets:build`); ownership "facade re-exports" (second `include_str!` in the scene crate) and two frame-worker source checks in `wgpu-runtime-assets`, both in files this task did not edit.
- No Rust was compiled or formatted: no cargo, and no rustfmt is installed for the toolchain. Component descriptors are stale.

## Second pass: look-alikes, mirrors and noise

All nine sheets were looked at, then regenerated. The sheets found on disk were older than the sources, so some replacements listed above were already in place. Changed now:

| Extension | Operators |
|---|---|
| bim (4) | `data.getProperty` 🔖→📖, `element.slab` ⬜→🫓, `query.children` ⬇→👶, `query.parents` ⬆→👪 |
| brep (14) | `io.importDwg` 📥→📂, `measure.distance` 🛤→👣, `measure.length` 🛣→🐍, `mesh.bevel` 🔻→⛏, `mesh.flip` 🔃→🙃, `mesh.inspectEdge` 🧐→🥖, `mesh.triangulate` 🚩→🍕, `prim3d.sphere` 🌕→🏀, `solid.chamfer` 🔽→🧀, `solid.fillet` 🧼→🧈, `topology.faces` 🟨→🎴, `util.vertex` ⏺→🎱, `vertex` 🔸→⏺, `xform.rotate` 🔂→⚙ |
| dictionary (3) | `fromJson` 📥→🔣, `omit` 🙅→🙈, `setPath` 🖊→🚩 |
| draw (8) | `export.pdf` 📑→📕, `inspect.area` ⬛→🗺, `inspect.perimeter` ⭕→➰, `path.quadratic` ⤴→☂, `path.reverse` ↩→🙃, `xform.fit` 🔲→🖼, `xform.skew` 🔷→⛷, `xform.translate` ↔→🚚 |
| list (7) | `contains` 🕵→❓, `indexOf` 🧮→📍, `repeat` 🔂→🦜, `replaceAll` 🩹→🪄, `reverse` ⏪→🙃, `union` 🪢→🧲, `unzip` 🤏→🔓 |
| logic (7) | `greater` 📈→🐘, `greaterOrEqual` ⏫→🦒, `less` 📉→🐭, `lessOrEqual` ⏬→🐜, `nand` 🚳→💔, `nor` 🚭→🔕, `not` 🔄→🙃 |
| math (15) | `acos` 🌓→🐚, `asin` 🌗→🔙, `atan` 🌘→🪝, `ceil` 🔼→🎈, `clamp` 🗜→🤏, `floor` 🔽→⚓, `max` ⬆→🏔, `maximumOf` ⤴→👑, `min` ⬇→🕳, `minimumOf` ⤵→🐜, `tanh` 🪢→🐍, `tau` 🔃→🎂, `vector.cross` ❌→⚔, `vector.distance` 🚏→👣, `vector.rotate` 🌪→⚙ |
| primitive (2) | `dateParts` 📆→🍰, `parseDuration` ⌛→🐌 |
| text (8) | `capitalize` 🆎→🎩, `codePoints` 🆔→🧬, `endsWith` ⏭→🏁, `lower` 🔡→🐭, `repeat` 🔂→🦜, `replace` 🔁→✏, `reverse` 🔃→🙃, `startsWith` ⏮→🚦 |

Still weak at 16 px: fine drawings (compasses, kites, books, the slide of `math.smoothStep`), the four-letter squares (`text.upper`, `text.characters`), thin type squares (`brep.face`).

## Primitive id

The id is `primitive`: the crate registers it (`id: "primitive"`, operators `primitive.*`, `activates-on = ["on-node-kind:primitive"]`), and nothing registers `core.number`, `core.text`, `core.image`, `core.boolean` or `core.variable` any more outside test doubles. The bridge, host, snapshot, renderer, fixtures and tests still emitted or expected `core.*` and now use `primitive.*`. The five digests of the content-identity fixture were recomputed. Shared schemas keep `module: "core"` (engine semantics, not an extension id).

To regenerate (not hand-edited, not run): `🔤️primitive/🧩️component/🔣️.json` and `🛂️.descriptor.semio`; `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/*` (`🔌️plugins.json` is currently empty, which fails one on-demand activation test); component descriptors of the extensions whose icons changed.

## Result of the second pass

utility-icons 7, dictionary 5, draw 2, logic 134, list 178, text 1, bim 180, math 2, primitive 2, port-sides 3, evaluation-seeds 1, cluster-level 1 pass, 0 fail; editor source-contract (assert script) exit 0; on-demand activation 21 pass, 1 fail (the empty catalog). Rust not compiled or run.
