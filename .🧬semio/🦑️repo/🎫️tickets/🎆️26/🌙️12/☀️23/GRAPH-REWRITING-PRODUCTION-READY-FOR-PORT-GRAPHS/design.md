# ♻️ Port graph rewriting: architecture contract

This is the contract every work package of the ticket builds against. Change it here first, then in code.

## Starting point

- A rule matches one node or one directed edge. The LHS and RHS windows draw one box per clause, not the pattern graph.
- `rewritten_graph` applies the rule once, synchronously, inside `render` of the After window.
- Edge matching scans all edges for every candidate node. There is no adjacency index.
- Reaching a limit is an error that discards the work done so far.
- Puzzle 5D has a `rewrite:in` adapter. Puzzle 2D has none.
- Several editor labels exist in English only.

## Rule semantics

- The persisted rule is one graph with a role per element (see `rule-record.md`). Both sides are views of it. Elements are identified by a variable.
- A variable on both sides is preserved, one only on the left is deleted, one only on the right is created. The canvases therefore are the rule.
- A pattern node has a variable, an optional kind (absent matches any), and named ports with an optional kind and direction. A pattern edge joins two endpoints (`variable`, optional port) with an optional kind and a direction policy (`directed` or `either`).
- Forbidden patterns (negative application conditions) extend the left side by shared variables.
- A predicate filters matches. Property assignments run on preserved and created elements and may read matched values and parameters.
- `ensure` on a right-hand element reuses an existing equal element instead of creating one. It replaces `merge`.
- Matching is injective by default. Deleting a node with unmatched edges follows the dangling policy: `delete` those edges, or `refuse` the match.

## Application strategy

| Mode | Meaning |
|---|---|
| `once` | the selected match, or the first in canonical order |
| `all` | a maximal set of non-overlapping matches of the current graph, in one step |
| `exhaustive` | repeat until no match remains |

Every run ends in one named outcome and always keeps the last valid graph:
`converged`, `step-limit`, `size-limit`, `cycle`, `cancelled`, `refused`.

- Limits (steps, nodes plus edges, matches) are part of the rule with safe defaults.
- A cycle is reported only after a structural hash hit is confirmed by a bounded isomorphism check. Fresh ids do not hide it.
- The engine only runs through `advance(budget)`. No API runs to completion without a budget.

## Engine

- A crate of its own with the smallest possible dependency closure, so its tests build in seconds.
- Kind index, port adjacency index, and a search plan ordered by selectivity. Indexes are updated incrementally by each step.
- Deterministic: canonical match order, deterministic fresh ids.
- Output: ordered graph effects, matches (variable to element), a trace of steps, and progress.

## Editor

- Left, right, before and after are real port graph canvases. Drawing, connecting, deleting, renaming and kind changes edit the rule directly.
- Colour plus a non-colour cue marks preserved, created, deleted, forbidden and matched elements.
- Before shows all matches and the selected one. After shows the result, partial while running, with a step scrubber and the named outcome.
- Every edit supersedes the running preview. Input is never blocked by it.
- All text exists in English and German.

## Puzzle 2D

- A `rewrite:in` port and adapter like Puzzle 5D, publishing one undoable group of native Puzzle 2D mutations.

## Acceptance

1. Interactive edit to first preview: under 16 ms of work per turn, first partial result within 100 ms on a graph of 1,000 nodes.
2. A growing rule and an oscillating rule both stop with their named outcome while the editor stays responsive.
3. Language-neutral vectors pass in our engine and in an independent third-party oracle.
4. Puzzle 2D end to end: author a rule, preview, apply, undo.
5. Native tests pass, and the editor is exercised in the running app.

## Preview mechanism (decided)

Copy the `previewEval` run of Procedural Generation 2D (`🌀️procedural/🗿️artifacts/🌀️generation2d/…/✏️editor/🕹️play-app-editor/🦀️.rs`: `pending_effects`, `build_tool_run_job`, `render_with_request_context`, and its preview-eval crate).

- `pending_effects` compares a digest of rule, bindings, strategy, selected match, working graph and provisional generation with the digest of the running preview, and starts, restarts or finishes the run. This covers undo, redo and remote edits.
- The instance operation owner keeps the engine session (`Rewrite`) and the last partial result. Preview state is local-only and never enters document history.
- Render reads the retained session through `render_with_request_context`, which also carries hover and selection. The comments in the rewriting editor that call this impossible are outdated.
- While a new run has no result yet, the last result stays visible and is marked as outdated.
- Not used: retained render work. An instance has one slot for it and its tree stays private until it completes, so it cannot show partial results.

## Scope decisions after the feature research

- In this version: the explanation of a missing match (see `engine-interface.md`).
- Next, once one rule works end to end in the app: a document with several named rules and a budgeted sequence over them.
- Later, not needed for production use of single rules: state space exploration, quantified rules, exchange formats of other tools.
