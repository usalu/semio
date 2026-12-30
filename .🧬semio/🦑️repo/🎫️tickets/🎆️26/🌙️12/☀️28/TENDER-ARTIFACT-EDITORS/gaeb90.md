# GAEB 90 and GAEB 2000 in the tender plugin

## What exists

- `formats/gaeb90.ts`: reads D81 to D86, writes D81, D83 (unpriced) and D84 (bid), CP850.
- `formats/gaeb2000.ts`: reads P81 to P86, writes P83 and P84, ANSI (Windows-1252).
- `formats/gaeb-legacy.ts`: code pages, content detection, OZ mask planning, export fitting. `formats/gaeb-bid.ts`: D84/P84 preflight.
- Wired into `exchange.ts`, `export-copy.ts`, `formats/units.ts`, `formats/numbering.ts`, `issues.ts`, `issued.ts`, `bid-exchange.ts`, `bids.ts`, `worker.ts`, `app.ts`, `supporting.ts`, `app.webmanifest`.
- Tests: `🧪️tests/gaeb-legacy.test.ts` with `gaeb-legacy.json`. Ticket scripts: `gaeb90-fixture.py` (composes the fixture without our writers), `gaeb90-check.py` (independent minimal reader), `gaeb90-ui.mjs` (Chrome).

## Downloads without approval

The task asked for sample files to be downloaded. The coordinator then withdrew that, because downloads need the user's approval and there is none. Everything below was fetched with `curl` before the correction, is untrusted third-party data, was never executed, is in no fixture, and lies in `🗑️generated/gaeb90/dl/` of this ticket until the user decides. Some of it has its own licence (Landrix is GPL-3.0 or commercial) and the sample bills look like real project data. `pypdf` was also installed from PyPI into the session scratchpad.

| Files | Source |
| --- | --- |
| `freiebuch.pdf`, `freiebuch.txt` (extraction) | https://www.bvbs.de/wp-content/uploads/2018/07/Das-Freie-GAEB-Buch.pdf |
| `freiebuch-mwm.pdf` | https://www.mwm.de/download/ftp/docs/Das_freie_GAEB_Buch.pdf |
| `merlin.pdf`, `merlin.txt` | https://angerland-data.de/pdf/2025/GAEB-Schnittstelle_M27.pdf |
| `g31.pdf`, `g31.txt` | https://www.gaeb.de/wp-content/uploads/2022/11/Fachdokumentation_GAEB-DA-XML_3.1.pdf |
| `mohr.html` | http://www.mohr-it.de/Hilfe/GaebStudio/position.html |
| `gaeb-rs.json`, `Polaris.json`, `Dangl.AVA.Examples.json` | `https://api.github.com/repos/{benjosua/gaeb-rs, GianlucaKo95/Polaris, GeorgDangl/Dangl.AVA.Examples}/git/trees/HEAD?recursive=1` |
| `gaeb-sample.d83`, `gaeb-sample-hansdach.D83`, `gaeb-priced-sample.D84`, `gaeb-priced-sample-hansdach.D84` | https://raw.githubusercontent.com/GianlucaKo95/Polaris/HEAD/polier_pro/src/lib/__fixtures__/ + name |
| `polaris-gaeb90.js` | https://raw.githubusercontent.com/GianlucaKo95/Polaris/HEAD/polier_pro/src/lib/gaeb90.js |
| `dangl-GAEB2000_DE.P86`, `dangl-GAEB2000_EN.P86`, `dangl-GAEB90_DE.D86`, `dangl-GAEB90_EN.D86` | https://raw.githubusercontent.com/GeorgDangl/Dangl.AVA.Examples/HEAD/GaebFiles/ + name without `dangl-` |
| `dangl-gaeb2000.p83`, `dangl-gaeb90.d83` | https://raw.githubusercontent.com/GeorgDangl/Dangl.AVA.Examples/HEAD/test/Dangl.AVA.Examples.Tests/Resources/ + name without `dangl-` |
| `codec.rs` | https://raw.githubusercontent.com/benjosua/gaeb-rs/HEAD/crates/gaeb-core/src/codec.rs |
| `elektro.D83`, `elektro.P83` | https://raw.githubusercontent.com/ReToLPZ/gaeb_excel/HEAD/50_18_142_50_18_142_Elektroinstallation.D83 and .P83 |
| `klartext.P83` | https://raw.githubusercontent.com/ReToLPZ/gaeb_excel/HEAD/tests/sample_klartext.P83 |
| `serve.py`, `serve.d81` | https://raw.githubusercontent.com/weyer-data-engineering/gaeb-serve/HEAD/ `src/gaeb_serve/gaeb90.py` and `tests/fixtures/tender.d81` |
| `radar.ts` | https://raw.githubusercontent.com/Tschoelll/lv-radar/HEAD/src/lib/boq/gaeb90.ts |
| `landrix.p83`, `landrix.d84` | https://raw.githubusercontent.com/LandrixSoftware/GAEB-for-Pascal/HEAD/tests/data/legacy-formats/ `request.p83` and `bid.d84` |
| `LandrixGaebDA90Mapping.pas`, `LandrixGaebDA2000Mapping.pas`, `LandrixGaebDA90Parser.pas`, `LandrixGaebDA2000Text.pas`, `LandrixGaebCharsets.pas` | https://raw.githubusercontent.com/LandrixSoftware/GAEB-for-Pascal/HEAD/source/ + name |

`gaeb90-real.mjs` (ticket folder) runs our readers over those files. It is not part of any test.

## Verified against what

No GAEB 90 or GAEB 2000 file exists in the repository.

### Published descriptions, readable as web pages

| Statement | Page |
| --- | --- |
| 80 columns, record type in 1-2, CP850 | https://www.gaeb-online.de/gaeb-d83-d84-erklaert.html |
| Records 00, 01, 02, 21, 25, 26, 99 | same page (illustrative; its reading of 02 differs from ours) |
| Position type normal/basic/alternative, group and running number 0 = basic, 1-9 alternative; Bedarf E without and M with total; GAEB 90 short text 70 and long text 55 columns; unit 4 characters; free quantity | http://www.mohr-it.de/Hilfe/GaebStudio/position.html |
| P keywords `#begin`/`#end`, `[Key]…[end]`, `[Menge]` with decimal comma, `[ME]`, `[Bedarf]`, `LVGlied` with `Typ` and `Laenge`, `LVBereich`, `Position`, `OZ` | https://mercura.ai/tools/gaeb-viewer/p83 |

Seen only as search-result summaries: OZ mask in columns 63-71, edition in 72-73, `ZZGruppeNr` and `ZZLfdNr`.

### Own fixtures

Writers equal records composed by `gaeb90-fixture.py` byte for byte, and `gaeb90-check.py` reads them back. Both were written by the same agent from the same column table, so they prove consistency, not conformance.

### Downloaded material only (pending the user's decision)

The following is in the code and is supported by no page or repository file listed above:

- Every column position beyond record type, record number and OZ mask: record 00 (phase 11-12, number 14-28, lot flag 74), 01 (title 3-42, date 43-50), 08, 10, 11/12/31, 21 (OZ 3-11, types 12-14, group 15-17, variant 18, markup 20, repeat 21, free quantity 22, sign 23, quantity 24-34, unit 35-38, bidder supplement 43, status 62), 22/23 (price 13-23 with three decimals, total 25-36, free quantity 38-48, discount 49-55), 24, 28, 30, 32, 41, 99 (net 3-14, discount 15-21, VAT 22-25, gross 26-37, lump sum 52-63, count 70-74).
- The meaning of records T0/T1/T9, 04, 06, 10/33, 22, 24, 27, 28, 30, 32, 41/42, 70-89, 79.
- The code page heuristic (files exist in CP850 and Windows-1252) and tolerance of one extra column.
- P structure: `PrjInfo`, `VergabeInfo`, `AG`/`AN`/`Adresse`, `LVInfo` fields, `Hinweis`, `Beschreibung`, `Kurztext`/`Langtext`, `LangtextTA/TB`, RTF texts, `&#nn;` entities, continuation indent, the `n|n` trailer after `#end[GAEB]`, `[EP]`/`[GB]`, `FrMenge`, `Entf`, `Beauftragt`, `ZZVGruppeNr`, `UnterBeschr`, `ZuschlPosition`, the list of ignored keys.
- The test fixture follows the same layout, so it inherits these.

Observed on the downloaded files before the correction (not repeatable as evidence without approval): the D83 and P83 of one 386-position bill decoded to equal codes, quantities, units, Bedarf flags and titles (46 long texts differ only in supplement markers); a D84 applied to its D83 gave exactly its stated net and gross; D86/P86 totals matched. A later change (positions outside a declared section now fail, faster decoding, trailer handling) was not rechecked against them.

### Neither

- Writing a section description as long text directly after record 12, and as a `Hinweis` without `Kurztext` in P.
- Acceptance of our output by any other AVA program.

## Not covered

- P81 writing; P81 reading is untested. No real D81, D82, D85 or P81, P82, P84, P85 file was ever seen.
- Markup positions, lots, discounts, free quantities, bidder text supplements and price components are not modelled: they add commercial warnings and block pricing.
- D84/P84 carry one VAT rate. Text supplements cannot be filled in.
- Alternatives 1 to 9, group numbers up to 999, OZ up to 9 (GAEB 90) or 14 (GAEB 2000) characters.
- The bid format D84/P84 is preselected from a note kept in this browser (`localStorage`), so another device starts with X84.

## Run

`node --test` on all plugin test folders: 651 pass. `tsc --noEmit --strict app.ts` is clean. 10,000 positions write and read in both formats in about 1-4 s. Chrome: a D83 renamed to `.txt` imports, exports as D83 and yields a D84 (`gaeb90-ui.mjs`); P83/P84 were not clicked through. The full `test.mjs` (with its browser suite) was not run.
