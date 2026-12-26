# DWG package recovery, 2026-12-26

The AC1024 editor referenced three missing package entries. Viewer, export and four interaction modules were already present as source. Restored manifests and roots around those sources; the viewer package was subsequently checked by the coordinator. Cargo then exposed a missing edit-foundation owner. Restored its Outcome and Arguments logic from `b6a1f16bd51` and mounted the existing edits geometry module; the helpers imported by the current edits crate are public across the package boundary.

A local path check confirms the export, interaction-support and foundation manifests, their lib roots, direct path dependencies and workspaces resolve. The support wrapper’s four module paths resolve. This is not a compilation or a whole-workspace metadata verdict; the coordinator is running the latter. No compiler was run here.

The shapes module now refers directly to the support crate’s input module. A static scan found no uses of DwgEditFault variants absent from the recovered historical declaration.
