# Picker Source Scan

The mounted retained Package link scan previously called its Store-bound picker qualifier only if an eligible ready no-proxy link already had a blake3 prefix. An absent or different prefix therefore bypassed the qualifier. It now runs the same exact Store-source qualifier for every ready no-proxy link with empty artifact kind/reference, rejecting a missing prefix, malformed lowercase digest, or invalid link ID. This is a source-scan validation change; it adds no host authority and does not change placeholder rendering.

The existing actual Store-source test exercises current and stale parent authority, and an additional neutral fixture covers eleven valid and invalid picker-link cases. PICKER-SOURCE-SQLITE.py independently checked all eleven with SQLite constraints. Rustfmt parsed the changed app files but the formatting check reported differences; Rust runtime tests and typechecking remain unrun.

The previously added Source-funded retained-wire backing is still mounted in LayoutExportToolJob and the scoped Original read session is not available. This change does not collect image bytes or complete faithful Picker export.
