# Compiled help MSVC source custody

The compiled-help generator previously read the operation catalogue and backend registry at build-script runtime. The physical compiler closure omitted these two inputs, so its reported size excluded 223,196 bytes that could change the generated help. Adding them to the inline build script would cross its existing 262,144-byte boundary.

The generator now lives in the build-only `semio-framework-repo-cli-help-catalogue` package. Both catalogues enter that package through compile-time includes. Its closed compiler source inventory therefore includes their exact bytes. The locked MSVC release unit graph has a single direct edge from the CLI build script to the generator. The CLI library still receives the generated help files through its existing Cargo output boundary.

## Physical MSVC release envelope

The audit used the pinned Rust compiler's host and MSVC target configuration, the locked release unit graph, and the actual generated assets. Across 355 first-party compilation units it found no source-limit excesses, unresolved files, or missing generated outputs.

| Compilation unit | Files | Source bytes | Active Rust lines |
| --- | ---: | ---: | ---: |
| CLI library, including all 13 generated inputs | 187 | 3,123,462 | 17,836 |
| CLI build-script compilation and execution, each | 7 | 143,272 | 362 |
| Help generator library | 4 | 229,570 | 122 |
| CLI binary entry | 1 | 10,707 | 198 |

The CLI library has headroom of 5 files, 22,266 bytes and 664 active lines. The generator and build script both fit the existing 262,144-byte limit. Independent SHA-256 calculations matched every row in the generator's four-file physical inventory. The operation catalogue accounts for 216,116 bytes and the backend registry for 7,080 bytes.

## Output parity

A focused optimized compile ran the actual generator from its private artifact directory, without using the checkout as its working directory. Both emitted files matched byte-for-byte against the earlier help build and the integrated CLI build script's outputs.

| Generated asset | SHA-256 |
| --- | --- |
| `build-help.rs` | `08f6940fe1f5dac39aef71e7059bdf83c69a384bdcdf0c658bbaae43a9827f90` |
| `build-help-index.json` | `c6ddd1b02eb880b427530abd249d25b29679b0622f2ec3293354721afbad79a0` |

The audit verified one workspace membership and one CLI dependency in the live lock. The build-only library uses the workspace's existing JSON dependency. Windows runtime execution was outside this verification.

[Controlled generator proof](./verify-compiled-help-custody.py) · [Physical source audit](./audit-native-source-envelope.mjs)
