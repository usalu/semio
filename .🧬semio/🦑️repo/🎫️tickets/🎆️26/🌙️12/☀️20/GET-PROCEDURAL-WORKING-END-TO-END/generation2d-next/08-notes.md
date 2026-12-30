# 🌐️ 08: node and catalogue names follow the interface language (patch only)

Patch: `08-localized-names.patch` (`patch -p1` from the repo root). Live tree untouched. Nothing compiled, no cargo, no repo test run.
Checked: `patch --dry-run` on the live tree; applies cleanly after `generation3d-next/00` and `generation2d-next/01, 02, 03`; rustfmt parse of the edited Rust; the TypeScript label logic run with node against the fixtures.

## Cause
The extensions declare `en`/`de` in `🧩️extensions/*/🌐️translations/🔣️.json`; the manifest carries them into `FlowExtensionSurface.translations` in every guest that got `setContributions`. It was dropped here (live line numbers):

- Canvas (node title, port names): `📺️renderer/…/🕸️NodeGraph/🔄️flow-session-sync/🟦️.ts:323-325` `flowOperatorParts` sends only operator records to the canvas. `🌊️flow/🖥️host/🧾️node-facts/🏠️host-glue/🦀️.rs:17` then reads translations from the canvas process's own registry, which has no manifests, so `🧾️node-facts/🦀️.rs:111-124, 227` find nothing and keep the English operator name and port code.
- Catalogue panels: generation2d `📌️panels/🛍️catalogue/🦀️.rs` wrote `item.name` / `section.title` and had no locale; generation3d the same except for the ids listed in its terminology.
- Outline / find / keyboard node names: the generation2d and generation3d `🕸️flow` windows labelled nodes with the raw dag name.
- Silent fallbacks: `🗂️catalogue` flow panel, `🧩️extension-texts/🟦️.ts:29`, `node-facts` (and it matched `de` exactly, not `de-CH`).
- bim, list and brep declared no `group`, so their section titles were English.

## Fix
- The operator-table payload gets one extra JSON-object part: the extensions' translations (`FlowTranslations`). The host presents them (`present_flow_translations`). No ABI or wasm action change.
- `flow_presentation_surfaces()` = admitted extensions + handed words + built-in words (`🌊️flow/🗂️catalogue/🌐️translations/🔣️.json`, same shape as an extension's file: contract in/out, call, artifact operators, palette widgets and sections).
- `flow_label`: translated text; else the key (operator id) when its namespace is translated; else nothing. Used by canvas facts, node names, all three catalogue panels and the TS spotlight.
- generation2d/3d flow windows call `flow_label_nodes`.
- `group` added to every bim, list and brep entry; `brep.text` entry and the `brep.brep` `errors` channel added.

## Catalogue row keys (never translated text)
- generation2d: `procedural2d-play-catalogue.<kind>.<operator id | format | action>`, e.g. `procedural2d-play-catalogue.neuron.draw.shape.circle` (unchanged)
- generation3d: `procedural-play-catalogue.<kind>.<operator id | format | action>` (unchanged)
- flow: `flow-play-catalogue.<section id>.<operator id | kind[.format]>` (changed: it contained the translated label)
No data attribute added (the 3D session adds `data-ui-node-key`).

## German names a journey can rely on
| id | name | ports |
|---|---|---|
| draw.shape.rect | Rechteck | X, Y, Breite, Höhe → Zeichnung |
| draw.shape.circle | Kreis | Mitte X, Mitte Y, Radius → Zeichnung |
| draw.style.fill | Füllung | Zeichnung, Farbe, Rot, Grün, Blau, Alpha → Zeichnung |
| draw.bool.union | Vereinigung | Erste Zeichnung, Zweite Zeichnung → Zeichnung |
| draw.xform.translate | Verschieben | Zeichnung, Verschiebung X, Verschiebung Y → Zeichnung |
| draw.export.svg | SVG exportieren | Zeichnung → SVG-Text |
| math.add | Addieren | Erste Zahl, Zweite Zahl → Summe |

Sections: Formen, Boolesch, Stil, Transformieren, Arithmetik, Eingaben, Ausgaben. Widgets: Schieberegler, Notiz, Vorschau, Variable.
Canvas and outline add a suffix when two nodes share a name (`Addieren · Schieberegler`, `Kreis 2`).

## Tests
- Shared fixture `🌊️flow/🧩️extensions/🧫️fixtures/🗣️labels/🔣️.json`, read by `🧾️node-facts/🧪️tests/🧾️facts/🦀️.rs` and `🧩️extension-texts/🧪️tests/🟦️.test.ts`.
- TS test also checks the built-in words with Ajv (both languages required).
- Flow catalogue unit test: the removed `shared_title` assertions.

## To run after applying
- `package` for the brep, list and bim extensions (translations are embedded in `🧩️component/🔣️.json`); descriptor tests fail until then.
- Tests: flow host node-facts, flow catalogue panel, the extension crates, generation2d/3d editors, the extension-texts and flow-session-sync vitest files; rebuild the canvas wasm.

## Overlaps
- `07-keyboard-connect.patch`: no shared file. `NodeGraph/🟦️.tsx` untouched. The keyboard dialog gets German node names; its port entries stay the port codes.
- Shares files with `generation3d-next/00` (node-facts, host-glue) and `generation2d-next/03` (flow package `🦀️.rs`), in different hunks.

## Still English / not covered
- Native wgpu canvas (`set_neuron_kind_infos` from scene records) is not handed extension words; not verified whether its process has manifests.
- Flow panel: extension rows and actions, `enabled`/`disabled`. generation2d: the show-mode rows (`preview`, `generate`, `wire`). Inspection panels were not audited.
- Node abbreviations and port codes stay as codes.

## Review 2026-12-23 (patch unchanged; nothing compiled or run)

- Read against definitions for Rust signatures, crate dependencies, exports, borrows, render call sites, TS import paths and palette coverage (static sections and the 3D export formats all have built-in words): no error found. Applies in the stack order.
- Watch when tests run: a name missing in a translated namespace now shows its id (also as a row summary), so older expectations of an empty title or the English name can fail.

## Rebased 2026-12-23 04:2x: reduced to what the live tree lacks (this section replaces Fix and Tests above where they differ)

Another machine landed its own localization live (`flow_text_surfaces`, built-in words keyed `section:<id>` / `<kind>:<format>`, flow catalogue panel, flow main window, node facts, TS spotlight). That is now the base. Dropped from 08: `flow_presentation_surfaces`, `flow_label` (show the key), our built-in words file and keys, the registry, node-facts, flow-panel and fixture changes. Palette row keys and German built-in names are theirs, so the tables above may differ.

Kept, on their API: extension words handed to the canvas (`presentedTranslationParts` → `present_flow_translations`, folded into `flow_text_surfaces`); generation2d/3d catalogue panels (`localize_flow_catalogue_sections`, new) and flow windows (`flow_label_nodes`, new); `group` in bim/list/brep translations, `brep.text` and the `errors` channel. One new TS test for the handover; the two new Rust functions have no law. Read against the live code; nothing compiled or run.
