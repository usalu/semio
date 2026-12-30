# Browser SIA vendor fidelity

Validated 37 public vendor samples against the browser reader.

| Corpus | Files | Quantity positions | Priced positions |
| --- | ---: | ---: | ---: |
| Hanno IfA92 `.01s` | 8 | 41 | 0 |
| Hanno IfA18 `.crbx` | 8 | 0 | 0 |
| RUWA IfA18 `.crbx` | 21 | 211 | 0 |

Seven Hanno legacy files require OEM CP850 decoding. Hanno's modern archive variants omit the G5 and G6 records and corresponding position keys present in the paired legacy files. Their G2/G3 records are catalogue text and remain sections. The RUWA archives supply position units in G5. None of the vendor samples contain a modern priced G6 record.

The browser reader keeps each G6 record's explicit unit, with the position's G5 unit as the fallback. It rejects conflicting G5 units, unknown position types, missing type A quantity fields, incompatible nonzero price statuses, duplicate or unsupported VAT records, nonzero discount terms, and malformed UTF‑8 in modern streams even with a BOM. Raw E1S writing validates the source Tender before encoding. Neutral discount references and the vendor B0 project structure profile now pass preservation without permitting calculated discount amounts, unknown monetary summaries, or ambiguous edits. ZIP attachments and references retain their original names and attachment bytes. The ZIP container is regenerated, so compression and ZIP attribute metadata can differ.

The 20 focused Node tests passed, including edits to an independently compressed package with neutral B0 and C records. Strict TypeScript checking of the application passed. A separate Python `zipfile` control inserted synthetic amount rows into the Hanno NPK 344 package. Browser preservation changed only the two signed numeric fields. Python verified the edited ZIP checksums, member names, untouched E1S fields and byte equality of the original logo. The vendor packages were used for validation and removed from generated workspace output.

Catalogue-only exchange cannot reconstruct CRB catalogue text or missing positions. Legacy `.01s` is readable, while source-preserving amount edits require modern IfA18. An edit with unmodelled payable conditions, calculated totals, or ambiguous breakdowns still produces an explicit refusal. The native Rust implementation was outside this browser assignment.

- [Hanno CRB NPK sample tenders](https://www.hanno.ch/ausschreibungstexte/crb-npk-musterleistungsverzeichnisse)
- [RUWA IfA18 files](https://www.ruwa-ag.ch/de/produkte/technische-unterlagen/musterleistungsverzeichnisse/ifa18-dateien)
- [CRB NPK user guide](https://public.crb.ch/dam/jcr%3A720c92a5-fb4c-473d-9b57-947caf7bc401/NPK_Wegleitung_Anwender_D2025.pdf#page=6)
- [CRB NPK editor](https://www.crb.ch/de/normen-standards/normpositionen/web-applikation-npk-editor)
- [IfA18 detailed quantities in BauPlus](https://help.bauplus.ch/436.html)
