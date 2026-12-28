# Worksheet name XML validity

The workbook command planner accepted U+FFFE and U+FFFF in added and renamed worksheet names. XML 1.0 excludes both characters, so serializing the resulting workbook produces an invalid workbook part. The shared planner now rejects them with the existing localized invalid-name fault. The language-neutral workbook command fixture exercises both add and rename; its existing replay checks the resulting workbook with Calamine after each command.

Python's independent XML parser rejects both fixture names. The audit's delayed repaint and filter publication findings remain unverified in this pass. The repository test-file routing request and targeted Rust replay are waiting on machine capacity; no browser verification was performed.
