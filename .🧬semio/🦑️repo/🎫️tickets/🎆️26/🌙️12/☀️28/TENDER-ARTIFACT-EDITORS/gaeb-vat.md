# Mixed VAT in GAEB X80, X81 and X82

The browser and native GAEB codecs support mixed VAT in standard priced X80, X81 and X82 files. An imported mixed-rate bill needs an explicit quantity, unit price and VAT rate on every position. The first position sets the default VAT rate, and subsequent positions carry overrides only where their effective rates differ. Semio's verified companion can retain a different authoring default and explicitly entered redundant overrides without changing the source's effective rates.

The codecs check stated line amounts and any stated group or bill totals. When a VAT allocation breakdown is present, every effective rate needs exactly one complete allocation whose net and tax amounts match the positions. A source may omit optional summaries. Sources with unsupported commercial terms, alternate totals or inconsistent VAT data are refused for editable mixed-rate import. See [GAEB bid VAT](gaeb-bid-vat.md) for the checked X84 workflow. Unsupported mixed submissions remain available through commercial source review. The invitation profile stays unpriced.

Each supported mixed-rate export writes actual VAT on every item and a bill breakdown by rate. The shared neutral fixture uses 0%, 10% and 20%, includes a negative line, and exercises rounding once per rate. It yields 160.05 net, 25.01 VAT and 185.06 gross. The browser and native codecs read one another's files and emitted identical bytes for the three phase samples and an X82 VAT companion sample.

Thirty-three targeted TypeScript tests and fourteen native GAEB tests passed. Strict scoped TypeScript checking passed. Libxml2 validated the browser and native outputs for all three phases against the published GAEB 3.4 XSDs. An independent Python Decimal calculation reproduced the stated line amounts, allocations and gross totals.

[Official GAEB DA XML 3.4 schema packages](https://www.gaeb.de/de/service/downloads/gaeb-datenaustausch/)
