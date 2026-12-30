# Standalone IFC Pages R213

R213 was staged December 29 at 17:11 UTC. Its eight assets total 6,514,107 bytes. Inventory SHA-256 `35c54fd1223fa5ad0faf9f65ca473acd8c2693dc0dfa3400365bd143e08a9d46`. The user retains commit and push.

The IFC4.3 occurrence authoring form creates IFC Text and IFC Identifier as distinct native types. Its multiline field preserves newlines, quotes and Unicode. Identifier width is checked in Unicode characters. An out-of-range value leaves the input available for correction and does not create an edit.

- Neutral schema and ordinary source tests passed 9 groups and 75 assertions using Ajv, including astral Unicode at the 255-character identifier boundary, rejection above the limit, invalid surrogate handling, exact parse/write and reversible diffs `20261229T171007231Z-55013-atscjh`. The neutral case previously failed at schema admission `20261229T170816562Z-15190-8pjeat`.
- Exact Chromium authored both types, verified German labels, refused a 256-character identifier and kept the IFC bytes unchanged until a valid operation, and covered Undo, Redo and reopen. Numeric, logical and earlier property creation remained green. Four tests and 69 assertions `20261229T171113130Z-78968-j85zgn`. R212 lacked the new types `20261229T171100453Z-74054-8aod3n`.
- WebIFC 0.0.81 independently verified both exact wrapper types and their values in the browser download, owned exclusively by occurrence #16 via ExchangeText. Receipt `20261229T171136019Z-87253-dc6met`. Download SHA-256 `977dcd8ff1dc3d9b6c9554a9ddf2320af18ce2c91201ecc0e1c30143b9135877`.
- Ordinary strict TypeScript `20261229T171100452Z-74056-wur2vh`, two builds `20261229T171100457Z-74055-y8snpk` and `20261229T171129340Z-84558-ugz2iq`, authentication `20261229T171135817Z-87080-ehta1w`, stage `20261229T171152493Z-93109-un5lx5`, and independent installed comparison `20261229T171211301Z-99476-y014x1`.

The last complete managed Chromium sweep is R210 with 113 tests. Managed native Rust compilation and authenticated shared IFC editing remain open. [R210 regression evidence](ifc-r210-release.md)

Stock Firefox 162.0.1 independently authored the same two properties on the staged R213 checkout and completed a real native IFC download in an isolated profile `20261229T171426763Z-51859-ggvqcp`. WebIFC validated the Firefox download separately `20261229T171441668Z-58170-1l4f3w`, SHA-256 `b1cbac81ff3f6cd23f9e715b809045f5d8403cedf205fd424dd1d708d55f414c`.
