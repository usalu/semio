# Rewriting topology mutation consolidation

The create, change and delete operations for rule nodes and edges now contain their existing diff and inverse modules within each component source. The mirror retains each public component reexport, preserving the public diff and inverse paths. This removes twelve compiler input files without moving trait implementations across crates.

Static checks confirmed one diff and inverse module per component and removal of the twelve former files. The release owner coordinates compilation and mutation behavior tests after the remaining groups are consolidated.
