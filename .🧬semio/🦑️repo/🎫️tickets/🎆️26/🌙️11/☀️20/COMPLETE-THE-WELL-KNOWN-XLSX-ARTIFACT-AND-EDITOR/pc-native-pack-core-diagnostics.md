# PC native Pack Core diagnostics

The managed native run `.cache/f/runs/20261212T112939595Z-2097-oe2oy0/output.log` stopped compiling `semio-framework-pack-json-core`. Its final summary says 24 previous errors and 17 warnings. The rendered distinct `error[E0277]` diagnostics identify four types, each repeated at the generated retirement cursor/seed/birth bound sites: `JsonSpanCursor` at `source-spans.rs:218`, `JsonStructureCursor` at `source-grammar.rs:177`, `JsonNonblankCursor` at `source-nonblank.rs:41`, and `JsonDecodedTextBlock` at `source-text-blocks.rs:23`. Each invokes `artifact_retire_leaf!` but does not implement `Copy`; `🌱️value/♻️retirement/🦀️.rs:218,243,265` requires `Copy + Send + static` for this leaf owner. The compiler suggests deriving Copy for some types, but a copyable cursor or source-bound block requires a separate custody/authority review before accepting that change. The errors stop compilation before the later staged implementation can be validated.

All four diagnostic lexer files are absent in the live Pack JSON tree. Their bytes in native overlay `/Users/ueli/.lv/o/3f08/st-agent-c74633` exactly match the `pc`, `pd`, `pf`, and `pr` staged trees:

| File | SHA-256 |
| --- | --- |
| `source-spans.rs` | `91cfa0ae77773994da17b8311615fa0bccda79ebfbea2a7aa78ee328fe217398` |
| `source-grammar.rs` | `d17ca64d2023f6ab3116a862ff9e3ba84d2b35e7c56ff2a79df79df1af079f58` |
| `source-nonblank.rs` | `cd966a10de8093577a9b7b5beeb76cd6f3f72d7e66aa383c87ef62aa4f09f8cb` |
| `source-text-blocks.rs` | `b3e2fd1b936ba9f9050c175a55f926c727d7e57c968916aecfdfe6f14822bc7e` |

The first three also match the earlier `🗑️generated/native-json` source files. This is an inherited staged-source defect, not evidence that the existing live Pack Core itself already failed on those absent types. The existing Value retirement implementation is byte-identical between live and native overlay, SHA-256 `513bd5743ba854151bf4487313b08b3d6696a2197fbf6acaf9b36ec54eb326d6`. Live Pack Core facade SHA-256 `71b4fa751f30d2392c1ff2b017c553d6e995ccc47ec3bdc62de19d6757cb59cc`; composed overlay facade `b040ca7e996993355d16d898588c793ad68cc8967e13ed89501fa4396c8ad9a0`, which mounts the staged sources. No native run was retried and no live source was changed.
