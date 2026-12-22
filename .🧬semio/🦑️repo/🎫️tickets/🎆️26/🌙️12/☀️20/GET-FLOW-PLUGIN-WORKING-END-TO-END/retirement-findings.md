# ♻️ Flow retirement and wasm source contracts (2026-12-22)

`R` = `✏️editor/🎮️commands/♻️retirement/🧪️tests/🟦️.ts`, `ED` = Flow `✏️editor`, `P` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`, `RF` = `P/📬️completion/♻️retirement/🚫️refusal` (read only by the Flow retirement tests).

Verdicts: **a** = guarantee still holds elsewhere, assertion updated. **b** = guarantee lost (product bug). No **b** was found. No Rust was changed.

## Retirement suite

| Line | Group | Verdict | Evidence | Change |
| --- | --- | --- | --- | --- |
| 16 | effect leases | a | `ED/🧵️retained/📤️effect/🦀️.rs:19` leases `snapshot`, `config`, `history`, `children` as `ArcLease`; `ED/📤️host-only-retained-route/🦀️.rs:153,161` retains the decoder root and payload; `:116` `admit_complete` | `R`: expect `ArcLease` for each shared lease, `decoder_close` and `payload_close` |
| 20 | retained scene parts | a | `🌊️flow/♻️retirement/📸️snapshot/🦀️.rs:20` moves the typed scene into `ArcLease`; a wrong-typed owner stays on `content`, which `🏪️store/🪆️child/📥️lifted/♻️retirement/🦀️.rs` retires | `R`: expect `take_local_owner` → `ArcLease`, `into_parts` |
| 21 | child close witness | a (deliberate shared change) | `P/📜️declaration/🪆️child/🛬️lifted/👁️read/🦀️.rs:24` counts aliases only to drop an alias another holder keeps, with its own law test at `:81`; `:49` still returns through `try_return_to_registry_witness` | `R`: `Arc::strong_count` forbidden outside `ChildContentReadAliases`; expect the witness call |
| 26 | emit fields | a | `P/📜️declaration/📨️emission/🦀️.rs` `Emit` derives `RetireOwned`, so `artifact_mutation_pages` and `ephemeral_writes` are covered | `RF` fixture and schema: two fields |
| 27 | effects, `Effect` derive | a | `🧰️framework/🔨️modules/🎠️kernel/🦀️.rs:154-156`: `RetireOwned` derive, another derive sits between | `RF`: current variant list; `R`: regex allows further attributes |
| 28 | preparation fields, fault | a | `P/📜️declaration/📨️emission/🛬️lifted/📦️preparation/🦀️.rs` closes the new `authority` in both owners; `♻️retirement/🦀️.rs` keeps the fault in `ControlledRetirement::retain` | `RF`: `authority`, `last_work`; `R`: `retain` |
| 29 | `RetireOwned` for `$set` | a | `🏪️store/🧶️config-record-macros/🦀️.rs:22` derives it on `pub enum $set` | `R`: read that file, expect the derive |
| 32 | natural-file fields | a | `P/📜️declaration/📥️natural-file/🦀️.rs` `close_owned_turn` admits `pending_snapshot`, `pending_genesis`, `pending_paged`; `pack_export` is checked in `terminal_is_empty` | `RF`: five fields |
| 33 | refused completion | a | same file: `admit_owned_retirement(slot, …)` takes the slot only on admission; `complete` refusal is kept in `pending_completion_rejection` | `R`: expect both |
| 34 | lifecycle step errors | a | preparation returns `Result<PluginLifecycleStep, PluginLifecycleFailure>` | `R`: new error type |

`RF` schema also gained the `naturalFilePendingSources` property that the fixture already had (the schema forbids extra keys).

Command: `repo test-file "./✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/♻️retirement/🧪️tests/🟦️.ts"`
Result: **1 pass, 0 fail, 204 expect() calls**.

## Wasm unit suite (`OF/🧩️extensions/🕸️wasm/🧪️tests/🔬️unit/🟦️.ts`)

Command: `repo test-file "./🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/🧪️tests/🔬️unit/🟦️.ts"`
Result: **31 pass, 4 fail**. All four assert Plugin, Procedural or MCP code, so nothing was changed.

| Line | Assertion | Code today | Reading |
| --- | --- | --- | --- |
| 57 | Plugin source contains `cx.with_retained_loan(state.mounted_policy.close,\|cx\|pages.close_original(cx))` | `P/⚛️reactor/🏃️runtime/📥️staging/♻️reactor-lifecycle/🧯️cleanup-pumps/🦀️.rs:387-392`: `let policy=state.mounted_policy.close; … cx.with_retained_loan(policy, …pages.close_original(cx)…)` | Same policy, refactored; assertion looks outdated |
| 87 | generation3d passes `preview_tessellate_invocations(…, tolerance, source, effect)` | `🌀️procedural/…/🧊️generation3d/…/🧵️preview-eval/⏱️tick-and-resolve/🦀️.rs:259` passes `…, source, issue, effect` | New `issue` argument; assertion looks outdated |
| 142 | `@semio-tech/framework-os-mcp/schema` parses `InferenceRetainedPolicy` | the import fails: `parseUiStateInput` is re-exported by `🌉️mcp/📦️packages/🟦️typescript/🧬️schema/🟦️.ts` but absent from `🌉️mcp/🧬️schema/🟦️.ts` | Real break of that public entry (stale generated schema or half-synced); MCP owner |
| 148 | `InferenceRunInput` rejects a request missing `documentGeneration`, `revision`, `cancellationId`, `workUnits`, `maximumElapsedMilliseconds` or `retainedPolicy` | `🌉️mcp/🧬️schema/🔣️.json` requires only `artifactId`, `inferenceSchema` (`InferenceSubmitInput` only `documentId`) | Schema and test disagree on whether these are mandatory; MCP owner must decide |

## Not verified

No Rust was compiled or run. The Rust tests that read the `RF` fixture use only `receivingCases`, which did not change.
