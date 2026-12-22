# Spill references

Excel displays a spilled range as A2# and stores the formula reference as _xlfn.ANCHORARRAY(A2). XlsxWriter independently generated five matching saved spellings, and OpenPyXL reopened those formulas verbatim. The independent ZIP also showed the dynamic-array storage details: a cell metadata index, a sheet metadata part, a workbook relationship and an array owner rectangle.

The calculator resolves a reference at its matching physical owner when the owner is stable or refreshed. Projection tests cover a same-sheet 2×3 owner, explicit worksheet and absolute references, scalars that consume its values and exact rectangle, and rejection of a child cell or missing owner. A stale affected owner remains unresolved while its caches are pending. Updating the size of an existing owner after an input mutation and writing new Excel dynamic-array metadata are separate integration work.

[Microsoft spill range operator](https://support.microsoft.com/en-gb/excel/spilled-range-operator)
[XlsxWriter dynamic array formulas](https://xlsxwriter.readthedocs.io/working_with_formulas.html)
