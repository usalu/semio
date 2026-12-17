# VDI 3805 published catalogue specimens

Five supplier ZIPs were read in memory and counted independently with the Python standard-library CSV and ZIP implementations in `20261213T200613502Z-90050-9pn5mg`. Only the text catalogue members were read. The source URL, archive and member hashes, sizes and counts are recorded by [the witness script](vdi-published-specimen-census.py).

| Supplier | Part and edition in the 010 record | Numeric record rows | Function declaration and definition rows |
| --- | --- | ---: | --- |
| Roth Werke | 29, 2013-08 | 36,041 | 6 type 600, 378 type 610 |
| IVT | 29, 2013-08 | 36,181 | 24 type 600, 216 type 610 |
| Uponor | 29, 2020-07 | 48,316 | None of types 600 or 610 |
| Roth Werke | 32, 2013-11 | 153,791 | None of types 600 or 610 |
| Roth Werke | 18, 2013-09 | 3,010 | None of types 600 or 610 |

None of these sampled members contained the four exact Part 29 identifiers published in corrections 29-0001 through 29-0004. The two samples carrying function records declare the previous Part 29 edition. The edition-matched Uponor catalogue contains no function declaration or definition records in the independent structural count. It therefore supplies a 2020-07 text specimen and no independent outputs for the four corrected functions. The record counts do not infer field definitions, applicability, script semantics or any runtime verdict. Headers are used ahead of filenames where they disagree. All five members fail strict UTF-8 decoding, and the witness uses a one-to-one byte mapping for structural counts.

The available public Part 1 excerpt confirms that design algorithms may be exchanged as product-specific functions. The full current Part 1 framing and authoritative representative corrected functions plus expected outputs are still needed before the runtime can verify `VD-29-FUNCTIONS`. Preserve the source-backed interface declarations and the open execution status. The Part 32 and 18 archives are candidate real fixtures for scoped future import checks. [VDI Part 1 publication excerpt](https://www.vdi.de/fileadmin/pages/vdi_de/redakteure/richtlinien/inhaltsverzeichnisse/3331572.pdf#page=3) · [VDI Part 29 publication](https://www.vdi.de/mitgliedschaft/vdi-richtlinien/details/vdi-3805-blatt-29-produktdatenaustausch-in-der-technischen-gebaeudeausruestung-rohre-kanaele-und-formstuecke) · [BDH correction index](https://www.vdi3805.eu/vdi-richtlinienarbeit/korrekturen-zur-vdi-3805/) · [Roth Werke specimen index](https://www.roth-werke.de/roth-datenservice) · [IVT specimen index](https://ivt-group.com/service/downloadbereich/) · [Uponor specimen index](https://www.uponor.com/de-de/service/produktdatensaetze)
