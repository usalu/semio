# 🧪️ Port graph rewriting conformance suite

Written from the specification, never from the engine source. Authority: `../semantics-decisions.md`, then the engine crate's `README.md`, then the other contracts.

| File | Content |
|---|---|
| `cases/*.json` | curated cases |
| `expressions/values.json` | expression text, tree and value on one fixed graph and match |
| `expressions/syntax.json` | texts to accept (with tree) and to refuse (syntax errors, limits) |
| `expressions/defaults.json` | default strategy |
| `oracle.py` | reference semantics on networkx |
| `author.py` | source of all inputs and hand derivations; rewrites both folders |
| `generate.py` | seeded random cases as JSON lines |
| `ambiguities.md` | contradictions and remaining gaps |

`uv` creates the environment in its own cache, outside the repository, from the header of each script.

```sh
uv run --no-project oracle.py --check
uv run --no-project author.py
uv run --no-project generate.py --seed 1 --count 500 --out <file outside the repository>
uv run --no-project oracle.py --judge <engine output>
```

## Case shape

`name`, `hand`, `ambiguities`, `graph` (`nodes`, `edges` with the fields of the interface), `rule`, `bindings`, optional `selected` and `cancelBeforeAdvance`, `expect`.

- `rule` is `engine::Rule` in camelCase. `forbidden` entries are `{group, pattern}`. `conditionText` and `assignments[].text` stand beside the trees. `condition` and `kind` are absent when unset. A `strategy` without `limits` or other members means the defaults.
- Expression trees use the engine README forms (`literal`, `parameter`, `property`, `unary`, `binary` with `operator`), plus `{"in": {value, options}}`, `{"call": {function, arguments}}` and `{"degree": {var}}`. The last three are this suite's shape.
- Outcomes: `{"kind": converged|step-limit|size-limit|match-limit|cycle|cancelled|refused}`; `cycle` adds `start`, `period`; `refused` adds `code`.
- `expect.diagnostics`: `{code, element, severity}`. With an error nothing else is expected; with warnings only, the rest is too.
- `expect.matches`: the match set in canonical order; if `expect.truncated`, its first `limits.matches` entries.
- `expect.result`: `outcome`, `steps`, `stepMatches` (the matches of every step), `warnings` (of the run, one per assignment) and the exact `graph`, ids included, nodes and edges sorted by id, ports in node order.
- `expect.explanation` (only without matches): `reason`, `elementOneOf`, `maxPartialSize`, `group`, `partialOneOf`.

## Consuming from Rust

1. Iterate `cases/*.json` in file name order. Decode with a test-local decoder into `engine::Node`, `Edge`, `Rule`.
2. With an error diagnostic, `Rewrite::new` must fail with each listed code. With warnings, `diagnose` must list them and the run proceeds.
3. Drive `MatchSearch::advance` with budget `1` and with a large budget; `matches()` must equal `expect.matches` including order, and end `Truncated` exactly when `expect.truncated`.
4. Without matches, compare `explanation()` with `reason` and `group`; check `element` against `elementOneOf` and the size of `partial` against `maxPartialSize`.
5. Build `Rewrite::new(graph, rule, bindings, selected)`, call `cancel` first if `cancelBeforeAdvance`, then `advance` until `Done`, again with both budgets.
6. Require the same outcome, `steps().len() == steps`, the same matches per step, the same `warnings()`, and `graph()` equal to `result.graph`.
7. Alternatively write one line per run, the case object plus `"actual": {"matches", "outcome", "steps", "stepMatches", "warnings", "graph"}`, and run `oracle.py --judge` on the file.
8. Expression vectors: `parse(text)` must evaluate to `value` (absent and `null` are the same), `parse(print(parse(text)))` must equal `parse(text)`, and every `reject` text must give a `SyntaxError`.
9. `Limits::default()` must equal `expressions/defaults.json`.

Differential testing: generate with a seed, run steps 3, 5 and 7 on each line, and keep a failing case by copying its inputs into `author.py`.

## What validates what

- Every `expect` is computed by `oracle.py`; `author.py` aborts if a hand derived claim disagrees.
- Injective structural matches are computed twice, by brute force and by networkx VF2 monomorphism, and must agree. Cycle isomorphism is networkx.
- Expression and application semantics have no third-party counterpart: they rest on the hand derived claims in `author.py`.
- The default element limit of 16,384 is checked only as a value. `rename`, `suggest` and `tokens` are not covered.
