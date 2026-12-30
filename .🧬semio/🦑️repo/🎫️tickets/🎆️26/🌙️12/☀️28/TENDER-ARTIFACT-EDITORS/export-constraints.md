# Cross-standard export constraints

Ran the actual current browser writers on both `demo.ts` languages (21 rows), the native `🗿️artifacts/🧪️exchange/sia-basic.e1s`, and the repository's GAEB and ONLV basic native fixtures. All five projected documents exported to GAEB X82, raw E1S and CRBX. Both demos and the GAEB/ONLV samples also exported to ONLV. Every priced case was refused as GAEB X83, which requires an unpriced request. Native SIA was refused by ONLV because position `999.199.901` has quantity `12.345`; changing it to `12.34` allowed ONLV export. This change alters the tender and is not an automatic fix.

Artificial edits to the real demo show why a single generic “convert” action is insufficient:

| Change to first item | X82 | ONLV | E1S |
| --- | --- | --- | --- |
| Code `01.000/1` | Refused invalid code | Refused invalid code | Accepted using reserve numbering |
| Code `09.001` without section `09` | Refused missing section | Accepted | Accepted using reserve numbering |
| Unit `panel` | Refused (over four characters) | Refused unsupported unit | Accepted as generic `LE` with explanatory text |
| Quantity `2.555` | Accepted | Refused (two decimal places) | Accepted |
| Unit price `1.234` | Accepted | Refused (two decimal places) | Refused (two decimal places) |
| Currency EUR | Accepted | Accepted | Refused: CHF required |

Acceptance does not imply identical native semantics. In particular SIA reserve numbering and generic-unit text are projections; CRBX's Semio companion may restore more when read by Semio. ONLV has free numbering for some structures, but still validates codes and its accepted units. GAEB requires proper parent ordering and supported section depth. X83 omits VAT and requires prices already be zero. `export-audit.md` records companion and native-only roundtrip differences, including hidden metadata.

The available language-independent ONLV/X82/E1S files in `🗿️artifacts/🧪️exchange` are Semio-authored corpus examples, not independently supplied files. The earlier `xml.md` report records BVBS X82/X83/X84 and Getzner ONLV checks, and `sia-vendor-fidelity.md` records 37 Hanno/RUWA files; those vendor files were removed after validation and were not available to rerun here. That SIA report explicitly notes none contained modern priced G6 records, so independent supplier coverage does not establish priced-amount fidelity. Previous publisher-XSD and independent ZIP checks are evidence of structural validation, not universal cross-vendor semantic compatibility.

A useful export preflight should separately list blocking issues and nonblocking projection changes by target, with affected row/code and unchanged current source; distinguish renumbering, unit substitutions, CHF conversion and precision decisions. Verify with a fresh immutable snapshot immediately before download, keep the original, and avoid silently changing quantities, prices or codes to force export. Add independent vendor fixtures when distribution rights permit, including priced modern SIA, complex GAEB sections and ONLV supplier structures; test emitted outputs in independent standard applications as well as schema validation.
