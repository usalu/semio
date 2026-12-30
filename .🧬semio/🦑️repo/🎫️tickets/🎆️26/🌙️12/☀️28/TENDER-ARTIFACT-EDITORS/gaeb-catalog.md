# GAEB catalogue estimates

The browser accepts X80 universal bills, X81 specifications and X82 estimates. The [GAEB DA XML 3.4 release](https://www.gaeb.de/de/produkte/gaeb-datenaustausch/versionen/gaeb-da-xml-version-3-4-stand-2026-09/) distinguishes those phases. The application uses the namespace and exchange phase from the file even when its extension is XML. In source editing a different phase is rejected before replacement.

## Working with prices

When importing a catalogue, expand a position to inspect its low, mean and high unit prices. The selector lists the recalculated net amount and number of positions using each choice. An explicit unit price, including zero, takes precedence. For a position without an explicit unit price, an absent low or high falls back to the catalogue mean. Absent means use zero. The selection applies across the document. The estimate uses the source quantities and tax rate. Users can choose another scenario while recalculation runs or close the dialogue to cancel. Prices and amounts change only on accepting an import.

Keep the original file in History to inspect another scenario in a separate project. The ordinary Tendering document stores selected prices. A fresh export produces a new bill. To retain catalogue ranges use **History → Apply supported edits to original**. The browser updates an existing explicit unit price or adds it before the catalogue range and checks totals. Unsupported structures are refused. The native reader uses explicit prices followed by the mean. The interactive range selector and original XML patching are browser workflows.

X80 and X81 exports include prices by default. Choose **Omit prices, totals and VAT** to remove structured pricing from the XML and supplemental fields. Descriptions and free text can still contain monetary information. Check them before sharing. The unpriced request workflow remains X83. A GAEB X80 container without a bill has no editable positions in this implementation.

## Verification

- The [phase audit](gaeb-phases-audit.md) records the initial misclassification. The [browser checks](gaeb-phases.md), [native checks](gaeb-native-phases.md) and [host checks](native-phase-profiles.md) cover the corresponding changes.
- The language-neutral catalogue fixture exercises three phases with and without explicit unit prices. Ajv validates the extracted rows. The [independent calculation](verify-catalog.py) validates the three fixtures with the official 3.4 schemas and recomputes line totals with Decimal. Each phase produced CHF 399.31, CHF 449.63 and CHF 549.00 net for the three scenarios. Invalid ranges, duplicate values, excess precision, explicit zero prices and out-of-range estimates have regression coverage.
- The browser suite opens each editor URL, checks the file handler, rejects source-phase substitution and tests priced and unpriced downloads. It changes quantities in retained X80 and X81 originals, compares catalogue scenarios, checks price selection after reload and verifies that the original remains available in a separate import. A WebKit run carried the previous export’s price suppression into the next file. The export controls now initialize explicitly and the suite checks that the next priced phase contains unit prices.
- The fixtures were generated and cross-validated. They do not prove complete interoperability with every vendor or conformance for every optional element in the standard.
