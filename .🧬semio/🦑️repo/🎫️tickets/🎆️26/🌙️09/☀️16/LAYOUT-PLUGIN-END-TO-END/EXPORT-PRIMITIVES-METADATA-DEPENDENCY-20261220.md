# Export Primitives Metadata Dependency

The normal Layout prototype cut `5e6676940b1a` failed with E0432/E0433 because frame planning directly uses the metadata-index crate without declaring it. Export primitives now declares the existing metadata-index package as a direct path dependency. The Layout artifact, bridge, Hub, and fixture-sweep locks carry the new edge; the latter three include its production dependency package block. The Layout workspace member retains its dev dependencies in its existing block.

All four locks parse as TOML and contain both the edge and package. `repo limits --strict` reports nothing near or over limits for the primitives manifest. No Cargo compilation was launched for this change; the coordinating agent owns the successor build.
