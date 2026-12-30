# Worksheet navigation and build preparation

Find and Go To Cell now publish a cell selection scoped for reveal in the originating worksheet window. The selection operation no longer changes the separate worksheet navigator. That matters when a pinned window displays one sheet while other windows follow a different navigator choice. Both operations require a worksheet window and check that any captured window configuration belongs to it. The framework verifies captured window configuration at worker admission. A mounted race test for a repin after admission is still outstanding.

The Go To parser now passes the owned address argument to the borrowed address resolver. The worksheet test declaration now expects the locale argument carried by the command. Corrected three invalid fixture references and restored the missing neutral interaction-scope fixture. A scan verified the existence of all 461 literal Rust fixture references under XLSX.

The isolated native source probe compiled the actual Go To parser, A1 resolver, cell ID, interaction target construction and addressed table-cell codec against a minimal host. It passed four accepted addresses, ten refusals and a scoped publication. Openpyxl independently agreed with the 14 address cases and with the ordinary cell coordinates inside the publication scope. The native app and mounted reactor tests remain pending.

## Last used cell

Ctrl+End in Excel targets the lower-right cell of the area that contains data or formatting. [Microsoft Support](https://support.microsoft.com/en-gb/excel/locate-and-reset-the-last-cell-on-a-worksheet)

Four neutral cases now cover empty sheets, independent row and column extremes, a formula without a cached value, a styled empty cell and the XLSX limits. They exercise selected-worksheet extent from SpreadsheetML. Openpyxl agreed with all four persisted worksheet dimensions. The browser still uses the grid end until the authored used-end coordinate reaches the shared table contract. Modified data-edge arrows remain open.

## Release

The local release and descriptor commands remain live in capacity admission. A Darwin fleet attempt with a recent replica cut opened the content session and could select a worker. It is still preparing the pins and lock at its six-minute poll. It has not returned a release component or provenance model. The Pages checkout has not received a new build.

The [viewer report](viewer-presentation-1227.md) records bounded clustered-column previews and independent verification. The [viewport audit](viewport-steady-state-1227.md) identifies whole-sheet preparation on repeated viewport renders. Frozen bands and WGPU keyboard selection are under active integration.
