# Puzzle browser producer import

The Puzzle browser producer imports the guest-IO command at module load. That command referred to the removed readCatalogBuildTargetsV1 export; the catalog-view owner already exposes readCatalogBuildSelectionV1().entries, which validates the published source-target rows. The current published catalog contains one Puzzle source target with package ID semio:puzzle. The command now consumes that existing owner API and retains its exact unique target and package checks. No compatibility alias was added.

A focused real producer import reproduced the missing export in run 20261228T135646647Z-53670-5kwu2y. After the fix, the import and existing guest-IO model-authority test passed (2 tests, 12 assertions; 20261228T135706421Z-54419-i76rgc). No Wasm compiler or browser build was run.
