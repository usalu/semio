# Acoustic analysis CSV artifact

The registered Acoustic room to Stdio CSV route exports every source–listener pair as one broadband row followed by six octave rows. The report includes room Sabine and Eyring RT60, direct distance and arrival time, EDT, T20, T30, C50, C80, centre time, D50, DRR, relative diffuse tail energy, and air attenuation. Room octave values are included on each pair's octave rows. Unavailable values are empty CSV cells. Text identifiers use the browser's spreadsheet formula neutralization and the native codec quotes the CSV fields. The maximum report has 448 data rows and one header.

The analysis computes one pair between cancellation checkpoints and publishes CSV through the stock Semio Stdio snapshot codec. The named artifact schema is `analysis-report`. Geometry and history stay in the editable room. The standalone Pages app continues to expose its existing analysis CSV.

## Verification

- All 86 app and artifact schema tests passed, including Ajv and d3-dsv validation of the shared browser fixture (`20261231T165528853Z-27800-odwthw`).
- All 33 standalone Rust simulation unit tests passed, including the report row and spreadsheet identifier test (`20261231T165613717Z-32695-wmipim`).
- An independent executable of the Rust engine matched all 28 pair rows in the browser-generated CSV. The same optimized run computed the model and projected all 64 pairs with maximum-length IDs in 3.679 ms on this host (`20261231T165708520Z-39184-73myir`). That timing covers simulation and projection. [Cross-implementation runner](native-analysis-report-oracle.mjs)
- The linked native tests cover payload conversion, the actual Stdio CSV Pack and natural CSV round trip, cancellation between pairs and the maximum report. Those tests remain unverified. Local Hub run `20261231T163936409Z-55634-pq40gz` is still in managed memory admission.

The simulation's source and listener bound is now publicly shared by the Hub. The existing Rust parity test was updated to supply the current humidity, air absorption, and source directivity fields. The four affected source files passed Rust syntax parsing (`20261231T165528883Z-27798-sse3s9`). The managed parity integration test remains pending.

## Retained pair projection

The media cursor now simulates each source and listener pair once, retaining a typed projection of its seven rows, the two point ordinals and a 256-byte encoded window. The full report and the cursor share the numeric projection and formatter. The cursor holds fixed arrays, preserves missing fields and the actual octave frequencies, and yields at a window boundary when needed. New linked regressions check reuse after a pair begins, exact bytes against the original encoder for all 64 pairs with maximal identifiers, and the 4,096-byte retained job limit. The two edited files passed syntax parsing. The repo-pinned standalone Rust oracle compiled the shared projector, matched all 28 pair rows against the browser CSV using d3-dsv, and projected 64 maximal-identifier pairs in 6.732 ms (`20261231T203447713Z-78550-y1qpjl`). This measurement covers numerical projection and simulation. The retained cursor and native host transport still need linked execution.

The construction audit found that the initial larger cache would exceed the 4,096-byte turn ceiling because the framework includes an inline `Option<Cursor>` candidate in addition to the cursor copy demand. The current design re-borrows the point IDs from the retained snapshot. Compile-time assertions bound both holders and leave at least 512 bytes reserved for construction overhead. The long-row regression combines formula protection, CSV quoting, multiline and UTF-8 identifiers across one-byte grants and multiple output windows. It checks that zero-byte grants preserve the cursor state. The compact cursor and test parsed successfully (`20261231T204020637Z-93542-onnn23`). Linked admission and execution remain unverified.
