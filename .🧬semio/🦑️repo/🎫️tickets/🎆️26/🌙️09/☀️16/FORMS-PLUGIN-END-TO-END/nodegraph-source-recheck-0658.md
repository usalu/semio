# NodeGraph release source check, 06:58 UTC

The existing Forms path audit was run from the exact semio-os-node-graph manifest. Receipt 20261227T065654941Z-62850-pmwz81 reports 443 reachable normal/build local manifests and zero missing paths; including dev gives 1022 manifests and zero missing paths. No glTF path was found.

The repository Rust source closure reader checked the NodeGraph library under a wasm32 non-test cfg: 7 files, 98,877 bytes, 1,522 active lines, no unresolved source (20261227T065714440Z-63859-ckwft8). A bounded diagnostic walk of the 443 local normal/build manifests ran the same source reader on their explicit or default library roots under the same wasm cfg and reported zero failures (20261227T065812796Z-66871-iioy02). This improves on the prior 04:43 recheck, which could not establish the next release source blocker after the SQLite and raster metadata recovery.

These are static checks, not Cargo resolution or a build: target-specific selection, exact enabled features, host build scripts and proc macros, generated content, type errors and source changes after the sample remain outside the proof. The metadata test-only module was not considered. No compilation or production source change was made.
