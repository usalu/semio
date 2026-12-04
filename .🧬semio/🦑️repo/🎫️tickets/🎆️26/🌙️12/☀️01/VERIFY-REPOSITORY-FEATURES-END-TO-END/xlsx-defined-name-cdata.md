# Defined Name CDATA Projection

The workbook defined-name reader previously omitted XML CDATA segments. A mixed text/CDATA name `SUM(<![CDATA[Sheet!$A$1]]>,2)` was projected as `SUM(,2)`, changing inputs to the mutation recalculation path. `project_defined_names` now includes CDATA in document order.

The neutral JSON fixture and shaped Rust test use the actual projection expression. They failed before the change and passed afterward; OpenPyXL independently reads the same workbook name as `SUM(Sheet!$A$1,2)`. This is source-level validation; native and mounted end-to-end execution remain unverified.
