# 📝 CAD text property correction

The property command now compares TEXT content and dimension text overrides exactly and accepts empty strings, leading asterisks and whitespace. Other property types retain their existing normalization. Mixed text inputs use a placeholder separate from the value. Their blank blur carries a mixed-state argument and does nothing; a localized Clear text button explicitly applies an empty value to the selection. Text commits remain on blur.

The language-neutral fixture text-property.json covers case-only TEXT and dimension edits, a leading asterisk, an empty string and whitespace. Interaction regressions check mutations, actual entity contents, mutation inverse and replay, and untouched mixed blur versus explicit clearing.

Validation: the focused repo test-rust request did not complete and was cancelled while pending. No compilation, browser reproduction, or independent DWG-reader verification was completed in this pass. Existing interaction tests reference serde and serde_json, while the editor Cargo manifest does not declare them; this may affect test compilation.

SQLite independently verified the five exact-value and replay cases in repo run `20261227T003449038Z-90469-1lamoy`. This checks the scalar semantics, and does not include native DWG serialization. The editor manifest and its DWG workspace lockfile now declare the existing serde and serde_json versions as test-only dependencies. Bun verified both lock entries in run `20261227T003508657Z-91977-w0jm9w`. Tree-sitter parsed the changed Rust source and tests in run `20261227T003449087Z-90473-knefe3`. Both native property regressions were queued again in session 41483.
