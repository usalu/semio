# 🔎️ Precompile review: whole-graph / step-wise parity and incremental reuse (23 Dec 2026)

Source reading only. No cargo ran; nothing here is compiler-verified.
NE = `🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine`.

## Fixed

| File (under NE) | Error | Fix |
| --- | --- | --- |
| `⏱️evaluation/🦀️.rs` | Sharing compared the input **with** recorded literals against the recorded input **without** them (literals join after the channels are recorded). Removing `v: 1` from a node shared the output computed with it; a node with any literal was otherwise never shared, so the `♻️reuse` Rust counts would fail (e.g. `one-slider-in-a-chain` run 2: 0 expected) | Comparison moved between recording and literals (phase 10 → 40): wired input, then `params` (43), then wired ports (44), then definition (41). Phase 14 takes 42 when `unchanged` |
| same | A function node's `mode` / `maximum` are never part of its input or body, so changing them shared the old result | Covered by the `params` comparison |
| `🧱️model/♻️reuse/🦀️.rs`, `🧱️model/🦀️.rs` | A removed wire that delivered the default value lets a literal take over with an equal wired input | New resumable `WireEquality`, exported |
| `⏱️evaluation/🦀️.rs` | A node that lost or gained an inline tree under the same kind could share | `previous_run` requires equal tree presence |
| same, `⏱️evaluation/🧩️function/🦀️.rs` | Phase 60 reported `key.capacity()` retained bytes while quoting none; the laws grant exactly the quote | `Invocation::next_write_bytes`, quoted in phase 60 |
| `⏱️evaluation/🦀️.rs` | `next_close_work` answered 1 for a mapped job whose run quotes more | Forwards the job's quote when it has one |
| `♻️reuse` fixture | No case for a removed literal | `removed-literal` added; TypeScript oracle 12 pass |

## Doubtful (not changed)

- Parameters are compared whole, `$` metadata included: a parameter that only records editor state would re-evaluate its node (safe, slower).
- A node seeded in the previous run and not seeded now, with the same id and kind, would share the seed value: previous seeds are not admitted to `BudgetedEvalState`. The Flow host seeds by widget kind, so this needs a direct caller.
- `FlowEvalSession::evaluation_work` passes the baseline without the registry generation filter its `_with_registry` sibling applies; only tests call it.
- Phase 44 adds one scan of the wires of both trees per shared node, on top of phase 3 (O(nodes × wires) events).
- Phase 10 `function_tree` searches the whole document in one event.

## Not read, or only lightly

- `📔️registry/🗺️mapping` (only its job trait surface), `🌊️wave`, `📥️input` merge internals, `🌱️cache`.
- Flow host session, history and retirement files beyond the baseline and `FlowEvaluationWork` paths.
- `⚖️input-law` fixture against its test field by field; `🧩️functions` laws.
