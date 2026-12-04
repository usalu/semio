# Repo Build Catalogue Manifest

The managed native framework run at snapshot 14d82be8cbf3 failed while resolving `semio-framework-repo-test-file-plan`: its declared catalogue package directory had no Cargo manifest. The existing operations Rust source exports the authored `🔣️catalog.json` and is the exact dependency used by test-file planning.

Added the canonical `semio-framework-repo-build-catalogue` package manifest at the referenced path and registered it as a root workspace member. Existing catalogue source is unchanged. An integration test compares the export to the authored JSON and parses its version and language list with serde_json. Python TOML/JSON checks confirmed the member, package name, source path, version and locales. Native compile and integration test remain pending the coordinator’s managed runs; the syntax formatter was cancelled while waiting on memory admission so it would not contend with those runs.
