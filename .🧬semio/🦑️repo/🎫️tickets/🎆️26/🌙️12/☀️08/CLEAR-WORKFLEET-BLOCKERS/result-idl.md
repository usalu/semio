# IDL Result (12/11)

## Finding
`InputProps.presentation` was NEVER written (git log -S, ticket greps, .cache/f/lost: only the paint use + TS test in commit 0aa75758822). Implemented end to end.

## Done
- Contract Rust: `InputProps.presentation: Option<UiText>` (ordinal 14, camelCase wire `presentation`), field catalog + ordinal law test (13 stays publication_revision, 14 presentation), builder `InputBuilder::presentation`, text-estimate bytes, round-trip test literal.
- Kernel JSON twin `InputProps` (kernel/return/json/ui) gets the field.
- Retained graph: `UiInputNode.presentation: Option<String>` + `UiInputNode::idle_presentation() -> Option<&str>`; `input_node` reconcile maps it.
- Schema-first/TS twins: schema table row `InputProps` v5 -> v6 (+ doc), generated mirror `manifest/generated/ui-contract` hand-synced, typed wire reader/preflight key + output, typed fixture expected rows (`presentation: null`).
- React: `InputView` shows `presentation` while idle (blur-commit, not focused, draft == published, not file/color; type switches to text, placeholder suppressed so an explicit empty presentation stays empty); focus reveals canonical value.
- Fixture `🧪️tests/🧫️fixtures/♿️editable-controls/idle-presentation.json`.

## Verified-by
- `repo test-file .../editable-controls/🟦️.tsx`: 134 passed (incl. both idle-presentation tests).
- cargo check of semio-ui-contract, -contract-builder, semio-plugin, semio-ui-wgpu-paint --tests: see coordination line (run was queued behind peers at write time).

## Not done / notes
- Not run: Rust tests of schema projection (generated-mirror equality test), contract typed-wire TS tests; generated mirror was edited by hand, not via `repo run @semio-tech/ui-contract-rs:generate`.
- Earlier builder `--tests` error `serde_json` unresolved appeared once under `-p` multi-select; not caused by this change.
- No repo/native code changed: no INSTALL REQUEST.
