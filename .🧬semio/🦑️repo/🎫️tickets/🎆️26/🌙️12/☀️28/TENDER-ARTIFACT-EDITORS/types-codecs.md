# Position types in the standards codecs (TypeScript)

## Native, metadata, lost

| Standard | Native | Semio metadata only | Not carried / limits |
| --- | --- | --- | --- |
| GAEB X80-X83, X85-X87 | `ALNGroupNo`/`ALNSerNo` (0 = base), `Provis` WithoutTotal/WithTotal, `Remark` <-> `note` in place | codeless *section* (written as Remark, plain readers see a note) | group > 999 or variant > 9 refuses the export |
| GAEB X84 | bid lines with UP and IT, totals over counted lines | none: X84 has no ALN/Provis, types come from the request on merge | a stand-alone mixed-VAT X84 cannot verify sums that exclude uncounted lines; the merge does |
| ÖNORM ONLV | `eventualposition` (excluded), `wahlposition` and `normalposition_einer_variante` with `zz` + `variantennummer`, `zztabelle`, note as `position` with `vorbemerkungskennzeichen` and `nr="NOTE-nnnnnn"` | `included` (written as a counting kind); `excluded` on an alternative; group of an excluded base | group > 99 or variant > 9 refuses the export |
| SIA 451 (CRBX, set) | note as a text-only row | kind `note`, `provisional`, `group`, `variant` (companion) | plain E1S: every position looks regular, a foreign reader adds uncounted lines into its sum |
| Tendering | everything | | |

Plain-standard differences show up in the export inspection, reopen comparison and review (`bill-comparison.ts`, `review.ts`, `reconcile.ts`, `issued.ts` compare the three new fields).

`PerfDescr` is now a note too (it had the same codeless-section defect).

## Verified

- `🧪️tests/options-exchange.test.ts` + `.json`: all ordered pairs of X80, X81, X82, X83, ONLV estimate, ONLV request, CRBX, Tendering; X84/X85/X86/X87; ONLV/CRBX/E1S/SIA-set bids; independent parsing with fast-xml-parser. The pair and bid tests use CHF because SIA requires it.
- `verify-position-types.mjs <xsd-dir> <out-dir>`: flat, nested-with-notes and mixed-VAT bills in X80-X87 plus one referenced X85 validate with `xmllint` against the XSDs from `lv.zip`.
- Full unit suite: 811 of 811 pass.
- Existing tests changed to the new behaviour: `commercial.test.mjs` (WithoutTotal is modelled, no warning; an unrelated X84 is rejected by its totals), `xml.test.mjs` (a plain reader sees a note, not `NOTE-000001`).

## Not verified

- **ÖNORM has no schema validation.** The official XSD (`schema_a2063_2021-03-15.zip`, free at austrian-standards.at, Download Library, supplements to A 2063) was not downloaded: a download needs the developer's permission. Element names come from the public MIT viewer https://github.com/thoresenleo/lv-viewer (reader code and example files: `eventualposition`, `wahlposition` with `zz`/`variantennummer`, `zztabelle`/`zzgruppe`/`varianten`/`variante`, `normalposition_einer_variante` as a name). Still to check against the XSD: the children of `normalposition_einer_variante` (written with `zz` and `variantennummer` 0), the zero-padding of `zz`, the content of a `zzgruppe` without alternatives, the order of `zztabelle`.
- "Garantierte Angebotssumme" is not in the model; it and any other `pzzv` kind stay a commercial warning.
- ALNSerNo 0 as the base position is convention; the XSD documentation does not state it.
- **SIA:** no native marker is written. Secondary vendor material names quantity types (Mengenarten) Q/R for eventual positions and W for per positions, but the column layout of the official IfA18 description could not be read. Foreign E1S files using them are still read as regular, counted positions.
