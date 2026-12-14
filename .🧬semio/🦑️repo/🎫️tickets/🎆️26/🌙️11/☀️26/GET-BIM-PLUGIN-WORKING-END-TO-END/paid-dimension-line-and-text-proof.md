# Paid Dimension Line And Text Proof

The first authored dimension emits seven source-ordered lines followed by two span text records. The independent language-agnostic oracle verify-first-dimension-lines.mjs checks both retained IFC captures and rejects a changed tick endpoint.

Private candidates under generated: ifc-original-dimension-linework-pinned.rs (SHA-256 122bf71bcdaf2d4d760108e04978a96a372038829e97a83fae97ea1dfcd0bbf5), ifc-original-dimension-line.rs (SHA-256 1094317400efd56cd4bf293f644209b925aa61e4b1d3043bb5e0be76d29133c6), and ifc-original-dimension-span-text.rs (SHA-256 d346774134510ed1c200ee11beb178e3ab9ac01dfbc087d4f9aa4b73ba100823). Each passes the Rust parser; none is typechecked or integrated. The span formatter currently accepts precision through nine and scaled magnitude through one billion.

The writer requires scoped access to the existing grid point and committed grid product; mounting also needs the small source-to-graph adapters and an integration fixture with 64-unit turns.
