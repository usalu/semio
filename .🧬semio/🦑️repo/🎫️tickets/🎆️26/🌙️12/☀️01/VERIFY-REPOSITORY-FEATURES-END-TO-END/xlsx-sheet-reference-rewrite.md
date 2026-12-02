# XLSX Sheet Reference Rewrites

Renaming or removing a local worksheet could alter an unquoted external workbook qualifier with the same sheet name. Rename substituted the local destination name into the link. Removal could leave a workbook prefix followed by an invalid reference. The same token loop could alter reference-like text in a structured table column.

The rewrite now shares the existing bracket scanner with shared-formula translation. It preserves brackets, nested column selectors, and adjacent external worksheet qualifiers, including workbook-indexed sheet spans. Ordinary local references in the same expression still follow the existing rename and removal behavior.

The neutral fixture covers eight external or structured operands, each alongside a local reference. Eight formulas passed an OpenPyXL workbook save and reopen. A Rust harness using the current source matched 1,344 OpenPyXL-tokenized cases for bare rename, quoted rename and removal. Repo limits found no overages, with base mutations at 3,997 of 4,000 active lines. The managed formula suite and browser publication still need current-source runs.

The workbook index and sheet span syntax follow the [Microsoft XLSX formula grammar](https://learn.microsoft.com/en-us/openspecs/office_standards/ms-xlsx/3d025add-118d-4413-9856-ab65712ec1b0). Excel also documents [workbook names in brackets and quoted external paths](https://support.microsoft.com/en-us/excel/create-workbook-links).
