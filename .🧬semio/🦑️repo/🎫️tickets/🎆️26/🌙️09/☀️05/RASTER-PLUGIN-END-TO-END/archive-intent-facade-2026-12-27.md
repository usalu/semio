# Archive intent dependency

The Raster WASI compiler output for snapshot 70c689444833 reported one error: E0433, unresolved semio_plugin_document_media at typed-operation-unit line 817. The live and snapshot typed-operations manifests both lacked the direct dependency.

The instance-docs crate already depends on document-media and exposes an archive-load method using its intent type. Its public facade now re-exports ArchiveLoadIntent; typed-operations uses that existing facade. No dependency or lock edge changes.

The neutral JSON fixture and Python standard-library TOML/SQLite oracle failed before the change (run 20261227T022204268Z-32250-6hss08) and passed afterward (run 20261227T022402560Z-38260-a37bg6). This validates the public path and existing manifest and lock edge; the Raster WASI build remains the integration verification.

Canonical stage lock identified 252 dependent workspaces and waited on capacity. The source-only design avoids lock regeneration. The staged landing stalled after tool-image capture; it was stopped before the guarded targeted edit.
