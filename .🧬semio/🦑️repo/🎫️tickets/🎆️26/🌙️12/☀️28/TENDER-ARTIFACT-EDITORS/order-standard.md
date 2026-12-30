# Standard-only GAEB X86 export

`inspectOrderStandard` removes the Semio companion comment from the X86 prolog and reopens the resulting bill. Existing vendor comments, agreement terms, XML fields and the source encoding declaration are retained. The preservation workflow can encode the returned text with the original XML transport.

The order importer checks the contract fields, both addresses, stated line totals and VAT summaries. The export inspection also checks the owner against the bill client and matches currency, net, VAT, gross, position quantity, unit price and effective VAT against the input bill. The shared inspection reports field changes, including regenerated identifiers, text normalization and explicit versus inherited VAT.

The language-neutral fixture records expected field changes and rejection cases. The TypeScript tests independently parse the exported standard XML with `fast-xml-parser` and check its party and financial fields against the source and fixture. Focused Node test execution passed 40 tests across the X86, inspection and order preservation suites. Strict TypeScript checking passed for the new implementation and tests. The `repo` wrappers did not return results during verification, so both checks used the installed runtimes directly.
