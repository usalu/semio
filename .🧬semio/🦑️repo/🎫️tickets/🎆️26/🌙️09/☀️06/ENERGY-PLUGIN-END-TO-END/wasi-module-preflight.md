# WASI source module preflight

The requested wVbFvjS graph was absent; the earlier actual wB8F2Wq release graph was used as authorized. It names 1,206 units including Energy, stdio binary and stdio roots, with 1,137 distinct local entry/cfg combinations mapped from its old snapshot root to the current workspace. The repository Rust source closure reader completed 1,133 and stopped on four XLSX units at their first missing source. Run 20261227T100900298Z-20663-92172h.

The actual current missing paths below are relative to ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base. All seven paths were independently rechecked absent in run 20261227T101006936Z-23131-l4hzsi. The latter three were masked by earlier missing siblings in the same units; their unconditional declarations were checked directly.

- 👁️viewer/🎭️modes/👁️view/🪟️windows/🪟️main/cartesian-geometry.rs
- 👁️viewer/🎭️modes/👁️view/🪟️windows/🪟️main/pie-geometry.rs
- 🧬️schema/💡️inferences/🧭️cell-address/🎨️cell-style/🦀️.rs
- 🧬️schema/💡️inferences/🧭️cell-address/🪟️sheet-pane/🦀️.rs
- 🧬️schema/💡️inferences/🧭️cell-address/🔤️cell-text/🦀️.rs
- 🧬️schema/💡️inferences/🔢️number-format/🎨️inherited-style/🦀️.rs
- 🧬️schema/🗣️vocabulary/🧮️formula/🌐️notation/🦀️.rs

The Rust parser is the repository closure implementation. The manually constructed cfg set approximates the WASI target and macOS host plus the graph features, excludes cfg(test), and is not the actual rustc cfg snapshot. Two compiler-generated references were deliberately skipped; the parser stops at the first missing item per unit, source may change concurrently, and restored files may reveal further inputs. The earlier graph predates current source and any dependency changes; this is a bounded preflight rather than proof of a complete current build. No source was fabricated or edited and no Cargo/compiler was launched. The input driver is retained as wasi-module-preflight.ts for reproducibility.

## Full local preflight after restoration

The second scan identified the last masked production input, XLSX formula notation's `🔣️names.tsv`. The file was restored without overwriting on `20261227T102658433Z-64647-q3r6ju`. Two authenticated peers, g1-m22 and g1-m07, supplied the same 7,999-byte file, SHA-256 `64af6ce31a9066aa775c650cc37fb00373ce0c367e99d1d81b2b100a57c6a44c`; the other eight peers reported the exact path missing. The live file matches those exact bytes.

Managed preflight `20261227T102719710Z-65868-phkqp7` completed all 1,137 distinct local entry and cfg combinations from the earlier 1,206-unit graph with zero missing paths or closure errors. It still omits cfg-test and two compiler-generated references. The full three-component release retry `20261227T102735563Z-66532-fo9mml` captured source digest prefix `e87811a30c95` and entered admission. Actual fresh source admission, Cargo compilation and browser component receipts remain pending. See [source provenance](xlsx-peer-provenance.md) and [pane recovery](xlsx-pane-recovery.md).

The independent Rust grammar parsed all nine restored XLSX production and test source files without errors in `20261227T104126637Z-5118-nzqixg`. The restored notation table's `20261227T104351633Z-12146-9o3d2i` validated the exact digest, three-field structure, 394 function pairs, nine error pairs and known German mappings. The library comparison was not run because its package tooling remained in the host capacity queue. These checks do not typecheck the restored units or run their native tests.

A source-only current-manifest review compared the earlier actual graph with the current three Hub roots. Its non-development, feature-propagated approximation found 949 reachable local names. The three absent from the earlier graph were reached through non-WASI conditions only. The comparison retains all target clauses and has 35 unresolved workspace aliases, so it increases confidence in the targeted preflight without settling the current Cargo graph. See [current lock preflight](current-lock-preflight-audit.md).

After source restoration and the pane/style batch, the same earlier-graph preflight run 20261227T102601607Z-62512-txdp6i completed 1,136 of 1,137 distinct local entry/cfg combinations. The remaining XLSX vocabulary unit now exposes missing 🧬️schema/🗣️vocabulary/🧮️formula/🌐️notation/🔣️names.tsv. All earlier limitations, including first missing input per unit and approximate cfg, still apply.
