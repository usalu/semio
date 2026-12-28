# Terrain editor host test limit

`repo limits` against the editor manifest reports the host test unit at 4,900/4,000 active lines and 286,020/262,144 physical source bytes. The largest portable separate test file identified is the configuration direct-vector suite (209 lines, 14,452 bytes); relocating it alone would leave both limits exceeded. Existing mounted tests are already independent integration targets. Other command tests use private implementation functions and the internal test context, so moving them into integration tests unchanged would require exposing private implementation or a wider structural split.

No source files or manifests were changed; no Cargo build was run. A complete green result still requires a design that reduces the host test unit by at least 900 active lines and 23,876 physical bytes while preserving private API and test coverage.
