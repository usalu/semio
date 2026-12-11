# DIN V 18599 PV Evidence Editor

The existing revision-safe text draft now displays labeled peak power, performance factor, and January–December irradiation values in English or German. Saving parses all fourteen values together; the words `remove` or `entfernen` explicitly remove evidence. Invalid, incomplete, negative and nonfinite input is rejected. Decimal commas are accepted. The existing publication-revision conflict behavior remains in use.

The neutral PV fixture is used by a focused Rust test, which compares the parser result with serde_json's independent decoding in both locales. The browser route test fills the same fixture through the labeled draft, reloads it and removes it.

An independent harness (`🧪️pv-editor.py`) compiled the unchanged production parser with rustc and used Python's JSON parser to compare its output with the neutral fixture for both locales. It also checked incomplete input, a negative factor, a custom factor of 1.2 and both removal words. The new custom-factor test failed before removal of the arbitrary cap and passed afterwards.

The browser route test ran no cases because no hosted origin was configured. The Rust test could not start: the repository's generated-source preparation failed in the unrelated authorizer schema (`$defs.SealedEntries` missing). These results do not prove the changed editor works in Play or that the Rust crate compiles.

The shared staged form supports grouped controls in command staging, but no directly reusable embedded aggregate draft with the existing publication-revision contract was identified. The localized multiline draft is an interim usability improvement and remains a text editor, not fourteen individual inputs or a separate removal button.

## Annex B.1 source audit and next UI

[DIN V 18599-9:2018-09's catalogue](https://www.baunormenlexikon.de/norm/din-v-18599-9/942b0d0c-0d01-4a08-8625-395876dfb6b0) identifies normative Annex B, pages 68–69, and its visible B.1 excerpt confirms the three technology groups and the unventilated row. The full standard is paywalled, so this is not a direct verification of every cell. The [2023 dena guide, page 197](https://www.dena.de/fileadmin/dena/Publikationen/PDFs/2023/LEITFADEN_ENERGETISCHE_GEBAEUDEBILANZIERUNG_NACH_DIN_V_18599.pdf#page=197) says to select by mounting ventilation and technology and corroborates 0.70 and 0.80 as the crystalline endpoints. The [energie-m reproduction](https://energie-m.de/tools/pv-ertrag/beratung/pv_systemleistung.html?component=com_energie&tmpl=inline) attributes the following complete matrix to B.1; the remaining cells require confirmation against a licensed copy before treating the whole matrix as verified normative data:

| Mounting | Crystalline, CIS, CdTe | Amorphous triple, HIT | Organic |
| --- | ---: | ---: | ---: |
| Unventilated | 0.70 | 0.75 | 0.90 |
| Moderately ventilated | 0.75 | 0.77 | 0.89 |
| Strongly ventilated or freestanding | 0.80 | 0.80 | 0.88 |

For a future change, offer explicit technology and mounting selections with no default, edition and source clearly shown, and an explicit choice to insert the selected factor into the same local PV draft. Keep a custom evidence option and commit all monthly values together with the existing revision check. Do not silently overwrite a dirty draft or claim that arbitrary custom values satisfy a particular regulatory scheme; the [KfW FAQ](https://www.kfw.de/PDF/Download-Center/F%C3%B6rderprogramme-%28Inlandsf%C3%B6rderprogramme%29/PDF-Dokumente/6000004865_Infoblatt_BEG_TFAQ_Effizienzhaus.pdf#page=103) specifies the table values in its own funding context. The 2018 standard is superseded by [DIN/TS 18599-9:2025-10](https://www.dinmedia.de/de/vornorm/din-ts-18599-9/389788611), so the edition must remain explicit.
