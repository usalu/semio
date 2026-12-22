# Natural Publication Document Admission Dependency

Draw held cut e340 failed to resolve semio_plugin_document_media in the picker of semio-plugin-instance-natural-publication. The live picker still names OriginalDocumentArchiveAdmission directly, including its empty constructor. The document-media crate owns and exposes that type; the picker crate's manifest lacked a direct dependency. Its other direct picker crate references were checked separately.

The natural-publication manifest now declares the existing local document-media package. A neutral JSON fixture with Bun TOML parsing and SQLite package-name oracle failed on the missing path before the change, then passed one test with six assertions, including resolution to the actual package manifest. This confirms the dependency declaration and path, not compilation of the full WASI graph.

The held e340 cut cannot contain the live fix; a fresh cut is necessary. The natural-publication package's declared Cargo workspace is the repository root, and both root Cargo.lock and 🌎️hub/Cargo.lock currently retain its previous dependency list. Both require supported Cargo settlement before locked capture; 🧰️framework/Cargo.lock currently has no entry for the package. No Cargo build, workspace lock edit, or app launch was performed.
