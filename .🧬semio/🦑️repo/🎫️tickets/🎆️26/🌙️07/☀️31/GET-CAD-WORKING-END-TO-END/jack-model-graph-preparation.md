# Jack Model Graph Preparation

`semio-s-artifact-trinity-jack-jack` selects the Jack model as a local dependency. Its model source mounts `🤖️generated/🏢️nakagin/🦀️.rs`, while only the umbrella package had declared the graph-generation preparation; selecting the editor and model without the umbrella could therefore reach source admission before that generated module existed.

The model manifest now declares `graph-generate` using the existing umbrella script at its relative path. Both packages belong to the same actual Jack Cargo workspace, and resolve to the same script and argument vector. The preparation engine keys executed recipes by resolved script and arguments, so a selection containing both invokes that producer once. The existing script router, `GraphGenerateScript`, and project target remain unchanged. The generator determines its source catalog and output directory from the script root, independent of the selecting package directory.

The ticket-local `check-jack-model-preparation.py` failed before the metadata change and passed afterward using Python `tomllib`. An independent Bun TOML read plus the actual repo `cargoWorkspaceForManifest`, `cargoWorkspaceMembers`, and `parseCargoPreparation` APIs confirmed both members, workspace containment and identical deduplication key. No graph generation, Cargo build or selected-editor test was run in this check.
