# Handcrafted UI audit, part 2: seven norm plugins (2026-12-09)

Read-only audit. No source file was edited, no build, test or git command was run.

Scope: `✏️s/🔌️plugins/📕️norm/🗿️artifacts/<norm>/🏅️standards/🔖️1/🪆️subsets/✳️any/` for 🪶️en1999, 🫨️en1998, ⚡️din18599, 🌬️din16798, 🧱️din4108, 🏭️vdi3805, 📇️iso16757. Shared surface: `✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface/`.

Method: file listings, `grep` counts, and reads of the root wiring files plus a sample of window bodies (fully read: din18599 viewer/editor viewport and standard, en1999 editor viewport/standard/diagrams and viewer diagrams, iso16757 editor/viewer windows, din18599 `handcrafted` root and energy-flow window, vdi3805 curve window, shared a11y modules). The remaining handcrafted window bodies were judged from grep hits and sizes, not full reads.

## 1. Structure found

Every norm has the same window shape, and each editor and viewer root wires the handcrafted workspace (`handcrafted::workspace(...)` plus `handcrafted::render(...)`):

- Generic windows delegating to shared renderers, present in all seven norms:
  - `🧊️viewport` (editor and viewer): `live_scene_of(...)` then `render_viewport_panel(...)`.
  - `📈️diagrams` (editor and viewer): `memo_diagrams(...)` then `render_diagrams(...)`. Not present for 🏭️vdi3805 or 📇️iso16757.
  - `🧰️standard` (editor only): `StandardWindows::new(variant, ENTITY_KINDS...)`. Only the entity-kinds table is norm-specific.
- Handcrafted signature windows under `🖐️handcrafted/`, used by both editor and viewer:
  - en1999 and en1998 keep their windows in the `🖐️handcrafted/🦀️.rs` root or in non-`🪟️windows` folders. The other five use `🖐️handcrafted/🪟️windows/<window>/🦀️.rs`.
- Modes:
  - en1999: `stability`, `haz`, `members` (editor and viewer), plus `edit` (editor) and `view` (viewer). The handcrafted modes are `Alloy`, `HAZ`, `Stability`, `Members`.
  - en1998: `site`, `building`, `elements`.
  - din18599: `zones`, `balance`, `systems`.
  - din16798: `rooms`, `comfort`, `ventilation`.
  - din4108: `buildup`, `moisture`, `summer`, `bridges`.
  - vdi3805: `families`, `performance`, `sheets`.
  - iso16757: `catalogue`, `product`, `ports`.

## 2. Table

Key: H = handcrafted norm-specific body. D = delegating wrapper around a shared renderer, norm data only. E = editor, V = viewer. "Both" means E and V.

| Norm | Window | Editor/viewer | Handcrafted? | en/de | a11y notes |
|---|---|---|---|---|---|
| 🪶️en1999 | Alloy and temper (`render_alloy`) | Both | H: EN 1999 alloy, Table 3.2, member picker | Pairs via `chrome()` and `SignatureGroup` titles | Text alternative string; labelled picker rows |
| 🪶️en1999 | Section and HAZ (`render_haz`) | Both | H: HAZ section diagram, plates, welds | Pairs | Diagram plus table twin; weld add and remove rows have EN and DE labels |
| 🪶️en1999 | Buckling classes (`render_buckling`) | Both | H: buckling curve values by column | Pairs | Values in text form via diagram table twin |
| 🫨️en1998 | Design spectrum | Both | H: EC 8 ground types A to E, classes I to IV, DE ground combinations | Pairs; ground-type names in DE via `german_ground` | Text summary of spectrum parameters `a_g`, `S`, `T_B`, `T_C`, `T_D` |
| 🫨️en1998 | Storey stack | Both | H: storey stack | Pairs | Not checked in full |
| 🫨️en1998 | Elements | Both | H: members per building | Pairs (`cx.say`) | Remove and add rows labelled in EN and DE |
| ⚡️din18599 | Zone tree | Both | H: zones, usage profiles | `Term` pairs in `vocabulary` | Zone name falls back to internal id in DE (see gap G6) |
| ⚡️din18599 | Monthly balance Q_h / Q_c | Both | H: monthly heat balance | `Term` pairs | Diagram with table twin |
| ⚡️din18599 | System chain | Both | H: plant chain | `Term` pairs | Labelled rows |
| ⚡️din18599 | Energy flow | Both | H: Nutzenergie, Endenergie, Primärenergie, f_P factors | `Term` pairs; `CARRIER_CHOICES` | Explicit text alternative with totals, then service rows, factor rows and canvas |
| 🌬️din16798 | Rooms by comfort category | Both | H: room table, comfort category | `cx.say` pairs | Empty-state text in both languages |
| 🌬️din16798 | Adaptive comfort chart | Both | H: adaptive comfort, Annex B.2 | `cx.say` pairs | Diagram plus alternative |
| 🌬️din16798 | Ventilation rate calculator | Both | H: required outdoor air | `cx.say` pairs | Labelled calculator rows |
| 🧱️din4108 | Layer build-up with U-value | Both | H: layer stack, U-value | Pairs; material names via lookup pairs | Labelled rows |
| 🧱️din4108 | Moisture protection (Glaser) | Both | H: Glaser moisture | Pairs | Not checked in full |
| 🧱️din4108 | Solar input S | Both | H: S value per zone | Pairs | Text sentence with zone list |
| 🧱️din4108 | Thermal bridges ψ | Both | H, thin: 79 lines, 8 domain hits | Pairs | Lowest norm-specificity of the signature set |
| 🏭️vdi3805 | Product families / sheets | Both | H: product matrix | Cell labels in EN and DE | Matrix cells labelled |
| 🏭️vdi3805 | Sheet attributes | Both | H: attributes table | Pairs | Labelled |
| 🏭️vdi3805 | Variant matrix | Both | H: variant matrix | Pairs | Labelled |
| 🏭️vdi3805 | Characteristic curve | Both | H: Q–H pump curve, radiator output, valve pressure drop | Pairs; "Text alternative" heading in both | Point labels include raw `curve.id` and unit symbols (G7) |
| 📇️iso16757 | Class hierarchy | Both | H: product groups, classes, series | `chrome()` pairs | Labelled tree items |
| 📇️iso16757 | Property sheet | Both | H: property sheet | Pairs | Not checked in full |
| 📇️iso16757 | Product geometry | Both | H: geometry objects | Pairs | Thin: 52 lines, 11 domain hits |
| 📇️iso16757 | Connection ports | Both | H: ports | Pairs | Not checked in full |
| all 7 | Viewport 3D (`🧊️viewport`) | Both | D: `render_viewport_panel` over norm scene | Shared (`chrome`, `text_of`) | Shared EN/DE text alternative (`♿️description`), live region, toolbar labels; summary names only the highest-utilisation entity |
| all 7 | Diagrams (`📈️diagrams`) | Both | D: `render_diagrams` over norm diagram scene | Shared | Table twin in shared renderer |
| all 7 | Checks, outliner, properties (`🧰️standard`) | Editor | D: `StandardWindows` over `ENTITY_KINDS` | Shared; kinds carry `label_en`/`label_de` | Status shown as glyph plus word (`status_glyph_text`); table and tree roles |

## 3. Handcrafted check

- All seven norms have norm-specific handcrafted content in both editor and viewer, except that the viewport and diagrams windows are delegating wrappers. Their norm specificity comes only from the scene data.
- The `🧰️standard` window is generic in every norm. The norm contributes only the table of entity kinds.
- The handcrafted windows use the norm's own clause numbers, tables and domain vocabulary, for example "6.1.6.3", "Annex B.2", "Glaser", "U-Wert", "f_P", "Kennlinie".
- No window in the seven norms signals status by colour alone in the handcrafted code. Status uses glyph plus word through the shared checks code.

## 4. Internationalisation check

- No single-language UI text was found. A grep for single-argument `say(...)`, `chrome(...)`, `norm_ui_label(...)` and `ui_text(...)` calls returned zero hits in the seven norms.
- Multi-word English literals found all sit next to a German counterpart.
- `SpecText` is bilingual by type. Its `resolve` matches exhaustively on `Locale::En` and `Locale::De`.
- Spec-trace rows use the two-argument `SpecText::new(en, de)` form.
- Entity kinds carry `label_en` and `label_de` in every norm's `ENTITY_KINDS`.

## 5. Accessibility check

- Good: shared text alternatives for the 3D scene and for diagrams (table twin); status shown as glyph plus word; labelled rows and selects in `handcrafted_panels`; live-region announcement of selection; reduced-motion and contrast preferences handled in `♿️accessibility`.
- Icons are used for window kinds (`box`, `chart-line`, `sliders`). They look decorative and carry no text alternative, which is acceptable because the window title carries the meaning.

## 6. Prioritised gap list

P1
- G1. The `🧰️standard` checks, outliner and properties window is the same generic `StandardWindows` in all seven norms. Only the kinds table differs. Decide whether this is an intended shared placeholder or needs norm-specific checks content.
- G2. The en1999 and en1998 handcrafted windows are not in `🪟️windows/<window>/` folders. en1999 has all three windows in the root file. en1998 places them in `🧩️elements`, `🌊️design-spectrum` and `🏢️storey-stack`. The other five norms use the `🪟️windows/` layout. This breaks the stated tree convention and makes the norms inconsistent.

P2
- G3. The viewport and diagrams windows in all seven norms are delegating wrappers. Their norm-specific content is only in the scene and diagram crates, so the UI layer is not handcrafted per norm.
- G4. The 3D viewport text alternative summarises only the highest-utilisation entity and the selection. There is no per-entity status list in the text alternative, so a non-visual user cannot review the utilisation of every element from the viewport.
- G5. din4108 thermal bridges is thin (79 lines, 8 domain hits). iso16757 geometry is thin (52 lines, 11 domain hits). Both risk being generic.
- G6. din18599 `zone_name` returns the internal `zone.id` when the German label is empty, instead of the English label. A German user sees a technical id such as `zone-1`.

P3
- G7. vdi3805 characteristic-curve point labels include the raw `curve.id` and unit symbols. These are machine-oriented identifiers, not localised names.
- G8. The shared toolbar and description code use ad hoc `if locale == Locale::De { ... } else { ... }` branches instead of the `chrome(en, de, locale)` helper. This works because `Locale` has two variants, but it is inconsistent.
- G9. vdi3805 and iso16757 have no `📈️diagrams` window in the editor or viewer. vdi3805 covers its curves in the handcrafted curve window. iso16757 has a `📈️diagrams` module in its scene crate but no window showing it. Confirm this is intended.
- G10. Not verified: the full bodies of 18 handcrafted windows (listed as "not checked in full" above). A line-by-line read may find further single-language or non-specific text.
