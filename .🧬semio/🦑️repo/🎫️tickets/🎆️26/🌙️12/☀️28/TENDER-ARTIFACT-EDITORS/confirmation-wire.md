# GAEB X87 confirmation exchange

GAEB DA XML 3.4 X87 uses the DA87 namespace and exchange phase 87. The native contract fields, party addresses, priced hierarchy, and VAT totals used by Tender follow the same schema structure as X86. The X87 schema differs in optional commercial and text structures outside this subset.

The browser decoder retains the phase even when the file has an incomplete contract header. Verified companion metadata restores editable fields in generated confirmations. Revising an external confirmation preserves its XML transport, original phase, and unchanged amounts. Contradictory totals and missing position prices are rejected.

The native editor exposes a separate English and German confirmation command. It accepts the contract details used for an order, verifies both the native document and contract by decoding the output, and publishes the XML as a host download.

All 16 focused browser-side exchange and order revision tests passed, including independent parsing with fast-xml-parser. Libxml2 validated three X87 and three X86 outputs against their September 2026 GAEB DA XML 3.4 schemas. The wider TypeScript format suite passed all 136 tests.
