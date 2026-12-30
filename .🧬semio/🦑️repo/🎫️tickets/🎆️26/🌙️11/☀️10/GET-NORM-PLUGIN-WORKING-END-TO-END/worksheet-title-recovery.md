# Worksheet title cursor recovery

Restored and reexported a bounded title validator matching the existing workbook name rules: Unicode control and forbidden character rejection, whitespace-only and boundary apostrophe rejection, and the 31 UTF-16-unit limit. It charges one work unit per Unicode scalar, retains cursor/source identity, and checks changed UTF-8 boundaries.

A standalone Rust harness passed 19 language-neutral fixture cases at budgets 1, 2, 7 and usize::MAX. An independent openpyxl 3.1.5 oracle passed ten overlapping valid and forbidden-character cases. Openpyxl does not enforce all of the existing editor policy, so the remaining policy cases were derived from the existing canonical implementation and exercised by the Rust fixture. Full Cargo verification remains with the parent.
