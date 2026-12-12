# 🔎 Stock-Input Placeholder Audit (2026-12-10)

Read-only audit of multi-step sites whose steps were bulk-patched to `input: "stock"`.
`P = ✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/`

## To fix (chain each step to `{previousStepId}#0` unless a branch is intended)

| File | Lines | Issue |
|---|---|---|
| `P/🧬️schema/🧪️tests/🔬️unit/🦀️.rs` | 124-125 | `a..d` all `stock` → `stock, a#0, b#0, c#0` |
| `🗿️artifacts/🧊️process3d/🧪️tests/🔬️unit/🦀️.rs` | 17, 19 | generated steps `"0".."n-1"` all `stock` → index-aware `"(i-1)#0"` |
| same | 186-187, 207 | `a, b` both `stock`, test asserts an `a → b` edge → `b: a#0` |
| `P/✏️editor/🧪️tests/🔬️unit/🪜️timeline-drop/🦀️.rs` | 46, 49-51 | clone `machine:step-2` inherits `stock` → `step-1#0` |
| `P/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` (clipboard) | 20-21 | `first, second, third` all `stock` → chain |
| same (copy-encoding law) | 158, 161 | 13 steps all `stock` → chain |
| `P/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs` | 89-92 | doc stock is `root-stock`; 12 steps with empty ids all `stock` → unique ids, `root-stock`, then chain |
| `P/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧰️support/🟦️.ts` | 27 | same as the Rust sqlite row |

## Outside the rule but stale

- `🧪️tests/👥️two-human/🔀️two-peer.json` + `👥️two-peer.test.ts`: toy document without `input`/`measure` (see DESIGN.md follow-ups).
- `P/✏️editor/🧪️tests/🧫️fixtures/mixed-capability-replay.json`: old `catalog/machine/capability` step shape, no `input`.

No forward references (an input naming a later step) were found.
