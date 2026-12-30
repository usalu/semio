# Live glTF and GIS source audit

The recent GIS Map and Terrain calls match `ViewModel::window_utility(Option<&str>) -> Option<&str>` and their consumers. The live glTF URI helper and meshopt helper are public through the checked split-crate exports. Archive source exports are testing-feature gated, matching the retained editor importer test-only mount. No further definite production visibility error was established by this source inspection.

The retained importer test root referenced a missing `🧪️tests/mode-tests.rs`. The real test and its 10-case neutral fixture are owned by `file-transaction/🧪️tests`; its `super` paths require that owner. Moved only the test module declaration to `file-transaction/🦀️.rs`. A fresh check found all 119 literal module paths in the changed I/O and retained-import files present. No Cargo build or test was run while the release remained active; the full compilation remains unverified.
