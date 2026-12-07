# Layout Viewer Render Integration

Viewer and Editor Preview now call the same Layout renderer for glyphs, linked images, frame order and Drawing composition. Viewer supplies its addressed Page and Camera configuration and uses the component’s package font catalog. Blueprint supplies the authoring overlays it owns.

The framework Viewer adapter now accepts retained rendering queries through the same scheduler entry as Editor. That includes owner creation, demand, bounded advancement and retirement. The focused source contract went from missing all four hookups to passing eight assertions against an independent SQLite fixture. Both changed Rust files parsed with the pinned formatter.

The Layout engine now owns the existing host canvas layer projection. The Editor keeps transform overlays and calls the extracted implementation. The moved Drawing member source now uses the Drawing model's read registration, and Viewer already restores the same model-backed member roster as Editor. Domain tests for these relocations still need native execution.

The retained render producer and its TypeScript outline implementation now live together in the Layout engine. The producer preserves the original snapshot identity and the admitted Drawing child source. The direct scene projection uses the same layer encoder. The native regression checks the actual glyph paths and fixture-linked PNG data without authoring metadata. It has been authored and still needs execution.

The independent outline suite ran after relocation and passed. It compares transformed glyphs with OpenType.js and Sharp, including 24 pixel comparisons, 12 cancellation cases, and eight refusal cases. The new browser fixture is ready and checks the stock story against Editor Preview and an empty page, then checks two authored linked-image colors in Viewer. It has only been syntax checked. See [Viewer Fidelity Browser Acceptance](layout-viewer-fidelity-browser.md).

The current sealed browser build predates this integration. Native compilation, the real browser result, and profiling the cost of the initial display-list preparation are still pending.
