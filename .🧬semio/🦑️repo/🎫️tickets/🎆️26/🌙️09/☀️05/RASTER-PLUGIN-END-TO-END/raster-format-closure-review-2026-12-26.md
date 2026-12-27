# Raster format closure review

This source review did not compile or measure the component. The earlier memory reports remain relevant; this review does not establish a build-memory improvement.

The Raster editor depends on `semio-s-artifact-raster-raster-io-formats` in `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml`. The formats crate declares PDF and drawing export in the sibling `🚪️io/🏭️format-bridges/📦️packages/🦀️rust/Cargo.toml`.

The editor's `🎞️reserved-import/📂️file/🦀️.rs` uses its JSON deserializer and append mutations. `📤️export/🧵️work/🦀️.rs` directly dispatches SVG, PDF and JSON document exports through it; pixel formats use the separate `semio_framework_pixels_export::ImageRowEncoder`. Thus PDF is an exposed export, not an unused edge that can simply be removed.

`🚪️io/📤️export/🧵️serializers/🗿️artifacts/📖️pdf/🔖️1.7/✳️any/🦀️.rs` calls stdio PDF's `encode_pdf` and snapshot types. `🚪️io/🏭️format-bridges/🏛️vector-and-gif-bridge/🦀️.rs` registers drawing import and export conversions, constructs SVG output through drawing dispatch, and converts a DWG drawing into a raster document. Drawing export is therefore used by the SVG path and the DWG conversion bridge, although this review did not establish which browser import routes expose DWG.

The existing row encoder is a narrower pixel export owner, but it does not replace PDF, JSON, or SVG document serializers. No already-wired light facet was verified that preserves all exposed formats while removing the PDF/DWG closure. A split would require proving and testing each advertised import/export path, registry registration and output parity before changing dependencies; it is not justified as an emergency release-build shortcut.
