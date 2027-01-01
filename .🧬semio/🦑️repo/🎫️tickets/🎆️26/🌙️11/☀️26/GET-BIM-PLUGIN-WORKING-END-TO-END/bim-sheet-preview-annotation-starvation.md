# Sheet rich-preview annotation starvation

The live sheet viewport gesture source takes the first 32 annotation records before checking the viewport frame. A drawing with 32 off-frame annotations followed by a visible 33rd annotation displays none of that text in the rich preview. The underlying drawing is not changed. The case is relevant to cropped Arrange previews; uncropped Place has a frame around the drawing bounds.

A SQLite recursive-CTE oracle constructed 32 annotations at x=-1 followed by one at x=5 against frame x=[0,10]. It returned preview=0, visible=1. Governed light run 20261231T182727419Z-3830-5rukpx. This is a geometry/order model, not an execution of the Rust UI.

The source is ✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️gestures/🖼️viewports/🦀️.rs. Its live SHA-256 was ed81206c52e5135189a8eb0de83053b58c253580ef27fb0e572d26fcf46af466; the frozen overlay plan contains the same path with postimage 66c1220d3bba5775ed9fde99bc39243dc8297eb9aa191d8a9538a39a77226990. No source was modified.

Moving the limit after filtering would scan arbitrarily many records synchronously on each pointer turn. Raising the prefix limit only moves the starvation boundary. A complete fix needs a revision- and crop-bound spatial index or funded resumable scan that yields across turns, invalidates and retires on crop, scale or source changes and cancellation, and bounds both examined records and emitted labels. This is the same scheduling and ownership gap documented in bim-sheet-preview-starvation-1937.md. Tests should include off-frame prefixes, empty labels, source/crop changes, cancellation and eventual output under bounded per-turn work.

The repo tool registry did not expose rg to governed light execution; bun was used for inspection. The blocker-report MCP call failed with corrupt event log: g1-server staged append size.
