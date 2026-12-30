# XLSX ISO date boundary audit

The snapshot component enum in schema/snapshot originally lacked IsoDate while workbook inference reads XML type d into that variant; calculation and editor already consume it. Generic Value derives make serialization part of the change.

Exhaustive matches require the variant: construction cached-value XML, ordinary cell XML and text projection; binary and text diff encoders; number-format cell-value and draft renderers; and cell-node generation. Cell-node cached formula handling has a wildcard, so preserving the date there needs a semantic check. XML output must retain type d and its text. Static receipts 20261228T054130533Z-91908-stlas4 and 20261228T054151554Z-92948-zgsv9g.

Mutation schemas with inlineString but no isoDate were found under set-cell, insert-sheet, insert-cell, replace-cells and update-array-formula; verify inline discriminators versus references. Receipt 20261228T054206607Z-93528-3c2rxz. Authoring is integrating signed owner changes; this audit made no product edits or compiler runs.
