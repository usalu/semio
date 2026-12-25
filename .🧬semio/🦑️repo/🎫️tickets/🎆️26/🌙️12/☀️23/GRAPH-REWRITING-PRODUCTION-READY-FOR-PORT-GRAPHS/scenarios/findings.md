# 🔎️ What the rule record and engine interface cannot express

Read against `rule-record.md`, `engine-interface.md`, `expression-language.md`, the engine sources, the editor gestures and the Puzzle 2D adapter as they stood on 23 December 2026 around 21:40. Numbers come from `verify.py` (see `rules.md`); nothing was run in Rust. Ordered by weight.

## 1. A kept element cannot change kind or ports

`RuleNode` has one `kind` and one `ports` list for both sides, and `compile_rule` sends a `preserve` node to left and right unchanged. `kind` and `id` are read-only in assignments. So "replace J by L, keep the connections", changing a port kind, adding or removing a port, and changing an edge kind are all impossible, although the engine does all of them (`SetKind`, `SetPorts`, re-routed edges). `change_kind` in the rule gestures takes no side, so changing the kind on RHS silently changes what LHS matches.
Workaround (rule 05): delete and create, one rule per slot, losing ids and unassigned properties, moving 3 of 16 nodes.

Smallest extension: on `preserve` elements only, optional `newKind` on node, port and edge, and optional `role` (`delete`, `create`) on a port. `compile_rule`: left uses `kind` and non-created ports, right uses `newKind` or `kind` and non-deleted ports. The RHS canvas edits `newKind`. See `rules/proposed/retype-j-to-l.json`.

## 2. The preview is not what Puzzle 2D does

| Difference | Effect |
|---|---|
| The adapter adds every handle of the kind to created nodes (`complete_rule`); a preview on the working graph does not | rule 02: preview `converged` 2/1, board `step-limit` at 26/25 |
| The running engine graph has no `radius`, `iconKind` or `shape` for created nodes, the board document does | conditions on them are false and growth stops as `converged` |
| Board overlap avoidance moves created nodes; the engine keeps its own position | conditions on `x`, `y` of created nodes read values the user does not see |
| `rule:out` carries rule and bindings only | the selected match is lost; `once` takes the first |
| `rewrite:in` applies on arrival | no preview, no match list, no explanation on the board |
| "Rule from selection" on a trinity graph writes port directions; board ports are `undirected` | such a rule matches nothing on a board |

Smallest extension: a per-kind node template (ports with kinds, default properties) as an optional input of `Rewrite::new` and `MatchSearch::new`, filled by the domain adapter and by the preview. Add `selected` to `RewriteInvocation`. Later: the preview reads the target document's graph.

## 3. A run that does not converge cannot be used on a board

`Puzzle2dRewrite` refuses `step-limit`, `size-limit`, `match-limit` and `cycle` as a whole. The design says every run keeps its last valid graph, and the editor lets the user confirm an unfinished result. "Grow 10 times" cannot be said at all: there is no iteration count, and a generation counter needs a custom property, which the adapter refuses (`UnsupportedProperty`). Rule 03 abuses `radius`.

Smallest extension: `limits.onStepLimit: "refuse" | "keep"` in the record (`keep` ends the run as a success). Alternative: strategy mode `repeat` with `times`, bindable to a parameter.

## 4. Handles: no "free", no "any port", no compatibility

- "This handle is free" takes a forbidden node, a forbidden undirected edge and its own group. With `injective: true` the free forbidden node cannot be a matched node, so a connection from that handle to another matched node is not seen.
- A pattern port is a fixed id. The forest piece has 11 handles and a tambour 8 door slots: "any free door" is 8 or 11 rules.
- `degree` counts a whole node, not a port.
- The engine knows neither one-edge-per-handle nor the compatibility table. The preview shows a result, then the board refuses the whole run.
- The editor cannot create a second forbidden group: every forbidden element joins `forbidden`, there is no command to set `group`, and one group means "all of these together". With one group, rule 04 matches a seed whose `v7` is used (2 matches instead of 1).

Smallest extension, in this order: (a) a command and inspector field for `group`; (b) `free: true` on a pattern port; (c) port variables, `{ "id": "door", "any": true, "kind": "door tambour right" }`, referenced by endpoints and bound in the match; (d) the adapter passes an admissibility predicate for new edges to the engine, so inadmissible matches are not matches.

## 5. Geometry at handles

Handle `angle` and `radius` are not projected (`Port.properties` is empty), expressions cannot read a port, and the closed function set has no `sin` or `cos`. A new piece cannot be placed in the direction of the handle it grows from. All positions in these rules are fixed offsets.

Smallest extension: project `angle` into `Port.properties`; allow `var.port.property`; add `sin` and `cos`.

## 6. Which matches are applied

- Canonical order follows the order of `left.nodes`, which `compile_rule` takes from the variable names. Renaming a variable changes what `once` and `exhaustive` do (rule 08: a different connection is split).
- `all` treats a shared kept node as overlap: rule 07 has 159 matches and applies 20. It is greedy, so rule 08 applies 7 of 14.

Smallest extension: overlap counts only deleted or changed elements and consumed ports; canonical order sorts by the image ids, independent of names.

## 7. Forbidden patterns are structural only

A forbidden group has no condition. "Do not grow where something already is" (a piece near the new position) cannot be said; the expression language cannot quantify over unmatched nodes.

Smallest extension: an optional `condition` per forbidden group over left and group variables, for example `abs(o.x - s.x) < 48 and abs(o.y - s.y) < 48`.

## 8. The expression language: what is still missing

The new language covers every predicate and value these rules needed over matched elements: `degree(c) = 1` (07), `startsWith(c.kind, $prefix)` (11), `max` (03), `round` (08), text joining and `in`. Still missing:

| Need | State |
|---|---|
| Per-port degree or "free" | missing (finding 4) |
| Reading a port or handle | missing (finding 5) |
| `sin`, `cos` | missing |
| Anything about unmatched elements (nearby, count of a kind) | missing (finding 7) |
| A list parameter for `in` | parameter kinds are string, number, boolean |
| A parameter as pattern kind, new kind, port id or limit | missing; a condition can test a kind only on kept or deleted nodes |
| Noticing a mistyped property | total evaluation turns `s.radus - 4` into `null`: the assignment removes `radius`, the run ends `converged` |

Smallest extension for the last row: a warning diagnostic when a rule reads a property that no element of the variable's kind has in the working graph. Note also that "why it does not match" (`Explanation`) exists only for a search without any match, so it does not explain a run that stopped after one step (the second row of finding 2).

## 9. Data and tooling found on the way

- 51 of the 179 edges of the shipped Nakagin tower violate its own `kind-compatibility` table: `door tambour left` to `door capsule right` (all `Capsule Slash` and `Capsule P`). A rule that re-creates such an edge is refused.
- The shipped documents carry no kind catalogue. Manifest kinds that are not placed (for example `Balcony`) are `unknown-kind` until a kit catalogue is imported. The manifest gives `Capsule L` a `door capsule right` handle, the document a `door capsule left` handle.
- The Puzzle 2D rewriting oracle ignores conditions, parameters and `dangling: refuse`, so it cannot confirm rules such as 03, 07, 08 or 11.
- Defaults differ: record 16,384 elements and 4,096 matches, engine README 100,000 and 10,000.
