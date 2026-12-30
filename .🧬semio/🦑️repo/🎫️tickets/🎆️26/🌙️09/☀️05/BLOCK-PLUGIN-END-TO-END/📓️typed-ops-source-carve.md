# Typed operations paid tag capture carve

The typed-ops authored source cap failed at 262,479 live bytes. The original source-independent tag capture has moved from `🧾️typed-operations/📥️staging/⌨️typing/🏷️tag/🦀️.rs` to `⌨️original-typing/🏷️tag/🦀️.rs`, called by a thin mounted adapter with caller-owned capture and admission slots. The mounted adapter only resolves the app ID when a tag is selected, preserving the original lazy path. Original Source binding, tag capture, funded steps and paid retirement continue to use their existing owner APIs. The original-typing package explicitly depends on the existing plugin tool-machine crate.

The live typed-ops file fell from 3,444 to 1,241 bytes, an estimated 2,203-byte reduction; against the reported measured pre-change total this is 260,276 bytes, below 262,144 but above the requested 245 KiB margin. An unrelated unmounted old `🎟️original` copy and its duplicate test tree were removed after confirming the live original-typing test and both JSON fixtures match (the single Rust test path difference only reflects the file location). This deletion does not change the measured compiler closure.

`🐍️verify-typing-tag-carve.py` compiles the complete live original-typing crate and extracted helper against a coherent matching set of actual pinned native dependencies. It passed in `20261229T174747541Z-6401-ucaod8`. This is a metadata compilation, not a full typed-ops adapter compile, actual actor custody test, feature-graph/lock check, or release build. Those remain required.


## Actual-source compiler checks

The full live retained-command-operation owner, including `retirement-run.rs`, passed metadata compilation against the matching pinned native graph after compiling the current result-page source into a temporary local artifact to supply its newer `RetainedRange` variant. The exact call expression extracted from the live TypedCtx retirement adapter also compiled against the rebuilt live owner and actual pinned `remaining_plugin_turn_grant` callback (`20261229T175625024Z-88656-7myhwn`). This is not a full TypedCtx retirement method or runtime custody proof.

The complete live original-typing owner and extracted tag helper were rebuilt against the coherent pinned graph; the actual TypedCtx bundle and async mounted tag adapter then compiled with that rebuilt owner (`20261229T175540344Z-54386-1txgeq`). The narrow root includes only those actual modules, not the complete typed-ops crate. No lockfiles or release build were changed by these checks.
