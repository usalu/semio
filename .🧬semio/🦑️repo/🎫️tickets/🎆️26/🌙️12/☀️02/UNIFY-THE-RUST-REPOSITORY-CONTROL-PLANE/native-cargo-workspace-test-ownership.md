# Native Cargo Workspace Test-File Ownership

The public Rust planner now resolves direct Rust test-file requests in anchored Cargo workspaces with literal member declarations. It reads workspace membership, excludes, package paths, inherited edition, and local dependency membership through the checkout's physical source capability. The planner discovers library and integration targets and follows literal Rust module paths, conventional module roots, and literal includes. It returns a command only for a proven unique target. Conditional and ambiguous matches receive the existing localized diagnostics. Workspace patterns or source forms beyond the bounded proof continue through the retained owner.

The planner reuses observed manifests, targets, and module edges across files in a single request. It opens source data through the existing anchored reader and bounds the workspace closure, directory discovery, total input bytes, and module traversal. It checks cancellation during the walk. The native path launches neither Cargo nor Bun. The comparison below uses Cargo as a separate oracle.

## Independent Cargo verification

The private workspace suite recorded ten selections, each exercised through the actual public launcher in English and German. Pinned Cargo metadata confirmed the two explicit packages and the third package added through a local path dependency. Real Cargo-built test harnesses independently identified normal library and integration modules, the duplicated shared module, an automatically discovered integration test, and the feature-selected modules. The oracle compiled both the default feature set and the optional feature variant. The native planner refused ambiguity, feature-dependent ownership, and an orphaned test. Ajv validated the same neutral fixture and rejected a row with competing selection and refusal claims.

The real checkout's pinned Cargo metadata returned all 694 literal workspace members. The staged public launcher resolved the tracked TODO unit test to `cargo test -p semio-framework-repo-todos --lib` in five runs. Python checked the Cargo package manifest, target root, and the root's literal test module declaration. Every invocation produced the native route marker. The exact final debug launcher was SHA-256 `116faf381db7f82ff90e5f18e0e35f35c4a0b45c4a05e8bb7e7e40d02f7e9b07`. Its five checkout runs took 5.96–7.48 seconds under shared build load.

## Reuse and source limits

The optimized focused planner recorded 0.50–2.74 seconds for the same tracked TODO file over five runs. For two tracked TODO and YAML test modules, five balanced interleaves after a warmup round measured a 515 ms median for one two-file request and 1,028 ms for two one-file requests. The single request reused the anchored evidence. These timings use the focused optimized artifact SHA-256 `5df9b566c16e3207b27ea97c012b2b1a83cfa181f52c5988956c0af850c862e8` and do not measure installed release startup.

The locked Rust test-file planner suite passed all 20 tests. The pinned Windows MSVC source audit covered 355 units with no source excess or missing generated inputs. The changed leaf used 14 files, 205,231 bytes, and 2,010 active lines under its existing limits. Runtime proof ran on macOS ARM64. The release installation is owned by the coordinated release process.

[Independent Cargo and public launcher check](./verify-cargo-workspace-targets.py) · [Focused planner build](./compile-cargo-workspace-evidence.py) · [Previous target-ownership measurements](./cargo-test-file-target-ownership.md)
