# Procedural Wasm source-admission sample

The 2D browser run `20261216T183306574Z-30292-olp52b` admitted the first 521 of 1,172 planned units and stopped at Flow host session. The later exact audits passed that session and the restructured 2D editor. The guest's complete 1,172-unit plan was not found among the four retained plan files examined; those files belonged to other compiler cuts. The following audits therefore sample the live tree, not the complete selected guest plan or a sealed browser cut. They use the repository's `readRustSourceClosureV1` and `rustSourceCountsV1` with actual host-test and `wasm32-wasip2` compiler cfg values, but do not add package feature flags. A target that enables additional `cfg(feature)` source requires its own admission check. These numbers concern the authored source byte/file gates; embedded-input counts and their independent ceilings are separate.

The eight 2D/common Flow owners in `20261216T201616829Z-49123-bd368x` all passed the 262,144-byte / 32-file authored limits for host test, host lib and Wasm lib. Their Wasm lib closures were:

| Owner | Authored bytes | Files |
| --- | ---: | ---: |
| Generation2D host | 119,770 | 7 |
| Generation2D preview evaluation | 115,790 | 6 |
| Generation2D text I/O | 23,926 | 4 |
| Generation2D model | 84,965 | 11 |
| Procedural retained source | 204,475 | 20 |
| Flow host core | 236,996 | 26 |
| Flow evaluation source | 188,358 | 17 |
| Flow evaluation source read | 54,338 | 4 |

Flow host core's host-test variant was closer to the limit at 253,239 bytes / 28 files. The 2D preview evaluation measurement includes the moved Text custody source.

The manifest-aware audit `20261216T201922949Z-96225-r65nr1` used each crate's actual `[lib].path` and declared source boundary. Draw, narrow SVG exporter, Generation3D editor, panels, dispatch, host and text I/O, and the Flow host facade all passed the same authored limits for the three sampled variants. Draw Wasm measured 191,302 bytes / 10 files and narrow SVG Wasm 58,413 / 5. The 3D editor is especially close: Wasm and host lib are 258,941 / 14, only 3,203 bytes below the hard limit; host test is 261,452 / 16, only 692 bytes below. Its panels Wasm is 90,791 / 6 and dispatch 30,175 / 1. Generation3D host Wasm is 47,452 / 1, its text I/O 22,849 / 7, and Flow host facade Wasm 28,760 / 3.

The first attempt at the second audit waited for an unnecessary 3,584 MiB compiler-tool reservation and was canceled before any source scan. The successful audit used the repository's inherited 256 MiB capacity route. No native Cargo compilation or product source mutation was performed for this sample. Source counts are not type-check, runtime, browser, or full-plan receipts.
