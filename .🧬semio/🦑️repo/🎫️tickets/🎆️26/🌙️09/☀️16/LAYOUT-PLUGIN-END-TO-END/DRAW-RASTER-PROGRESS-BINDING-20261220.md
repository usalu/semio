# Draw Raster Progress Binding

Captured source cut 3d1f2460c8fd omitted the `before` binding and failed with E0425 at Drawing export owned source line 138. The live file already contains the binding immediately before `advance_original`; a byte comparison against the captured file confirms that insertion is the only change. This preserves the existing source-authority check and detects a raster step that consumed neither fuel nor retained progress. No source was edited in this audit.

The checked-in language-neutral raster diagnostic fixture has four turns, 12 work units, 10 semantic units, and one silent turn; an independent JavaScript calculation confirmed those totals. This does not execute the Rust producer. Native compilation and Rust tests were not run to preserve the active build.
