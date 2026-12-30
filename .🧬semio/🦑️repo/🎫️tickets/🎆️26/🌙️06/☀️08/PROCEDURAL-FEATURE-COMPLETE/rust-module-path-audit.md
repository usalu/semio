# Rust module path audit

A bounded live-tree scan of Procedural, the plugin runtime, Flow and UI inspected 4,442 Rust files and 3,451 explicit path declarations referring to module files. The first pass resolved paths from the containing file directory and reported 14 candidates (20261227T000351049Z-46270-lfpwf4).

Twelve candidates are nested inside modules with their own path attribute. The two reactor companion paths resolve from the turn directory. The ten Flow representation paths resolve from the explicitly declared text, binary or SQLite snapshot folder. The remaining two declarations load absent glyph-rasterization and glyph-packing test modules under cfg(test). They do not enter a normal dependency build. The typography test repair is being investigated independently.

This scan verifies path presence only for the inspected explicit declarations. It does not resolve implicit modules or type-check Rust targets.
