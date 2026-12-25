# 🌊️ Second wave: what realistic port graph rules need

From `scenarios/findings.md`. The record fields land now, while the format is open. Engine, editor and adapters follow after their first green build. Same precedence as `semantics-decisions.md`.

## Record

| Field | On | Meaning |
|---|---|---|
| `newKind?` | preserved node, port, edge | the kind after the step, `kind` is what is matched |
| `role?` (`preserve`, `delete`, `create`) | port of a preserved node | add or remove a port, default `preserve` |
| `any?` | port | `id` is a name bound to any port of the node with this kind and direction |
| `free?` | port | no edge may use the matched port |
| `times?` | strategy, mode `exhaustive` | stop successfully after this many steps, outcome `completed` |
| `groups[]` of `name`, `condition?` | rule | a condition of a forbidden group over left and group variables |

List order of nodes and edges is meaningful and kept. `compile_rule` never sorts by variable name.

`RewriteInvocation` gains `selected?` (a match).

## Engine

- `Match` gains `ports: BTreeMap<(String, String), String>` (node variable and port name to port id).
- `Domain`, an optional input of `Rewrite::new` and `MatchSearch::new`: per node kind a template (ports, default properties, size), allowed pairs of port kinds, and whether a port takes only one edge. Created nodes start from the template. A match that would create an inadmissible edge is not a match, with miss reason `inadmissible`.
- Mode `all`: two matches conflict only if one deletes or changes what the other uses, or both use the same single-edge port. Sharing an unchanged element is allowed.
- `Outcome::Completed` for `times`.
- Expressions: `var.port.property` reads a port, plus `sin` and `cos`. A property that no element of the variable's kind has is a warning, `unknown-property`.

## Puzzle 2D

- `graph:out` of kind `graph.trinity`: the board as a working graph with handles, angles and the `Domain`, so a rule is edited live against real board content and the preview equals the board's result.
- Handle `angle` and `radius` are port properties. Ports are undirected on both sides of the link.
- `rewrite:in` applies runs that end `converged` or `completed`.
- The hub manifest entry of Puzzle 2D lists `rewrite:in` and `graph:out`.

## Acceptance

For each rule in `scenarios/rules`, the preview on the exported board equals the board after applying it.
