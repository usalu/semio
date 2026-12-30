# Swiss offer export

The E1S and CRBX bid exports write bidder price status `A` in G6 records for positive, negative, and zero prices. The signed cents field encodes an offered zero explicitly. The existing estimate convention uses `F` for planner amounts and a blank status for zero. [SORBA IfA18 manual, page 27](https://support.sorba.ch/hc/de/article_attachments/115011563905#page=27)

The export uses one effective VAT rate across all billable positions. It writes the existing C203 percentage fields at two-decimal precision and uses the existing implicit rate for 0%. It refuses other currencies, commercial warnings, section amounts, and quantities or prices outside the supported numeric precision and range. E1S is reopened to verify quantities, prices, and VAT. CRBX is reopened to verify the canonical document, preserving the existing ZIP comment and JSON attachment options for the Semio companion. The writer uses the existing header and trailer format.

The language-neutral fixture records expected G6 and C203 wire fields. The tests inspect those fields independently of the Semio parser and use `fflate` to extract the CRBX member for a byte comparison with the standalone E1S. They also reopen both companion forms, cover UTF-8 project and position text, and check errors for unrepresentable offers. CRB certification was outside this task.

Sixteen focused Node tests passed across offer export, SIA set exchange, and SIA preservation. The strict TypeScript check passed. The repository wrapper stalled, so these checks ran using the local Node and TypeScript executables.

```sh
repo test-file -- './✏️s/🔌️plugins/📑️tender/🧪️tests/sia-offer.test.ts' './✏️s/🔌️plugins/📑️tender/🧪️tests/sia-set-exchange.test.ts' './✏️s/🔌️plugins/📑️tender/🧪️tests/preserve-sia.test.ts'
repo typecheck -- './✏️s/🔌️plugins/📑️tender/🧪️tests/sia-offer.test.ts'
```
