# Native ÖNORM ONLV codec parity

The Rust decoder now assembles split XML text such as CDATA and entity boundaries, handles person and company names through the same shared projection as TypeScript, recognizes the ONLV date component before timestamps and offsets, and preserves paragraph and line-break structure. It recognizes the same A 2063 namespaces and bill phases. It explicitly rejects foreign formats, document type declarations, multiple bills, excess nesting and distinct VAT rates within one allocation list. It reports the position and field when a numeric value is malformed.

The writer validates the hierarchy before generating native service groups. A recognized native group hierarchy requires headings. Other supported codes use free numbering, including Swiss position codes. It refuses to round quantities and unit prices to the two decimal places required by ONLV. Text and companion expansion observe the native size limit. Integral section-only companion values use the same JSON spelling as TypeScript, and restored companion fields are restricted to the shared model fields permitted by the XML bridge. Full XML replay remains mandatory after applying the companion.

Seven Rust tests passed. The native writer emitted byte-identical XML to TypeScript for the basic tender, nested fixture, and free-numbered fixture exercising integral section companions. All three native exports passed the official 2021 ONLV schema in libxml2. Both independently supplied Getzner draft files also passed that schema and produced identical shared data in Rust and TypeScript. The HB draft contains 136 rows and the HT draft contains 118 rows.

The encoder emits ÖNORM A 2063-1:2021 cost estimates. The decoder projects supported bill phases to the shared tender model. The projection preserves a single VAT rate and does not model vendor catalog structure, clauses or commercial fields outside that model.

- [Official Austrian Standards ONLV schemas](https://www.austrian-standards.at/en/products-solutions/additional-services/download-library/supplements-oenorm-a-2063)
- [Getzner HB draft ONLV](https://www.getzner.com/media/9346/download/hb-022_abk-020.onlv?v=5)
- [Getzner HT draft ONLV](https://www.getzner.com/media/27592/download/ht-013_abk-020.onlv?v=1)
