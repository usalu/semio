# Worksheet navigation and release verification

Go To Cell is now available in the Base, Strict and Transitional XLSX editors. The English and German inputs accept one A1 address on the displayed sheet, with optional absolute markers and surrounding whitespace. The retained operation verifies the source worksheet and originating editor window before selecting and revealing the cell. It uses the common workbook discovery step and skips the worksheet content scan. The operation changes selection without adding an undo entry.

The grid extends its virtual row and column counts for addresses beyond the used range while retaining XLSX bounds. The table-cell selection carries the originating operation, table, window and normal cell identity. Repeating navigation to the same address produces a new reveal without changing the address or stealing browser focus. The mounted publication writes interaction state before it emits the completion witness with the emitted UI scope. Navigation uses the full default completion scope, so a jump within the same sheet can publish the expanded grid. Direct cell selection still uses the existing engagement-only refresh.

## Verification

- The isolated native source probe compared Find and Go To command encodings and exercised the authored address and extent cases. Its command harness stands in for the Rust runtime and is independent of the native Cargo gate.
- The language-neutral address and extent cases include four accepted references, ten refusals and three extent cases. The ticket's openpyxl oracle agreed on worksheet addresses.
- Four shared table-cell pick encodings and eleven rejections passed the independent Ajv schema check. The React DOM suite passed all fourteen cases, including grid expansion, both scroll axes, repeated reveals and focus preservation.
- The Go To native cargo laws still await compiler capacity. The mounted application behavior and WGPU path still require release verification.

## Release state

The exact release build and the component-description run remain queued behind the repository capacity gate. The fleet observation expired without a recent replica cut. The Pages checkout remains at its existing build and was clean when last checked. The updated component provenance and browser deployment are pending.

The [viewer chart work](viewer-presentation-1227.md) adds cached scatter previews with explicit source admission limits. The [pane mutation plan](pane-mutation-plan.md) records the source-side freeze pane and inverse work and its remaining application integration.
