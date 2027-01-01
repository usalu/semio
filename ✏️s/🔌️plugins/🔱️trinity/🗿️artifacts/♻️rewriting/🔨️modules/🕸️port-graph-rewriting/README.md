# 🕸️ Port graph rewriting

Rewrites port graphs with two-sided rules. Every run goes through `advance(budget)` and keeps the last valid graph.

- Shapes: [schema](🧬️schema/🔣️.json). Vectors: [vectors](🧫️vectors). Independent oracle: [oracle](🧪️tests/🔮️oracle/🐍️.py).
- This page is the language-neutral definition. An implementation in any language must agree with it.

## Graph

- Node ids are unique among nodes, edge ids among edges, port ids within a node. An edge endpoint names a node and optionally one of its ports.
- Invalid graphs are refused with `duplicate-id`, `unknown-node`, `unknown-port` or `non-finite-number`.
- The size of a graph is its node count plus its edge count.

## Matching

A match maps every left node variable to a node and every left edge variable to an edge.

- A node matches a pattern node when the kind agrees (absent means any) and, for every pattern port, the node has a port of that id whose kind and direction agree (absent means any).
- A pattern port with `any: true` does not name a port: its `id` is a name bound to one port of the node whose kind and direction agree. The names of one pattern node are bound to different ports, also different from the ports that pattern node names literally, whatever `injective` says. The bindings are part of the match (`ports`: `var`, `port`, `id`), and everything that names the port of that variable means the bound port: edge endpoints, right ports, port expressions, forbidden patterns and ensured groups.
- A pattern port with `free: true` only fits a port that no edge of the graph uses. `any` and `free` mean nothing on created nodes.
- An edge matches a pattern edge when the kind agrees and its endpoints are the images of the pattern endpoints. A pattern port must equal the edge port; no pattern port accepts any port or none. With `directed: false` the edge may also run from the image of `target` to the image of `source`.
- `injective: true` requires distinct nodes and distinct edges. `false` allows any coincidence.

A match is applicable when all of these hold.

1. No forbidden pattern extends it. Each has a `group` name and an optional `condition` over left and group variables; an extension counts only when that condition is `true`. Variables named like left variables are bound to the match, the others are free, and every constraint of the forbidden pattern applies, also on bound elements. With `injective: true` the free elements differ from each other and from every element of the match.
2. No element is the image of both a preserved and a deleted variable.
3. The condition is exactly `true`.
4. With `dangling: refuse`, no edge outside the match touches a deleted node or a removed port.
5. With a domain, every edge the match creates or re-routes is admissible (below).

**Canonical order** is lexicographic over the ids of the images of `left.nodes` in declared order, then of `left.edges` in declared order, then of the port ids bound to the `any` ports in the declared order of nodes and ports. Ids compare by code point.

The match set of a graph is every applicable match in canonical order.

## Domain

A run or search may be given a domain: `nodes` (by node kind a template of `ports`, `properties`, `width`, `height`), `links` (allowed pairs of port kinds, `source` to `target`; absent allows any) and `exclusivePorts`.

An edge a match creates or re-routes is one that applying it adds, or whose endpoints it changes. It is admissible when both hold.

- With `links`, if both ends name a port, the pair of the port kinds after the step is listed. An end without a port is not restricted.
- With `exclusivePorts`, after applying the match no other edge uses one of its ports. A port a re-routed or deleted edge leaves is free.

A match with an inadmissible edge is not a match. Ensured groups that are reused create no edge.

## Strategy

A match whose application would leave the graph unchanged is **skipped**: it is not part of a step, does not block other matches and uses no fresh id, in every mode. It still is a match and counts towards `limits.matches`.

| Mode | Behaviour |
|---|---|
| `once` | Apply `selected` if given, else the first match that changes something. A `selected` match that is not in the match set gives `refused` / `selected-match-invalid`, also when the set is empty. |
| `all` | With more than `limits.matches` matches give `match-limit` without a step. Else go through the matches in canonical order, apply each to the graph as the step has it so far, and keep those that change it and conflict with no kept one (below). All kept ones are one step. |
| `exhaustive` | Repeat: apply the first match of the current graph that changes something, as one step. |

Two matches of one `all` step conflict only if one of these holds. A rejected match changes nothing and uses no fresh id.

- One deletes or changes a node or edge the other uses (its matched elements and reused ensured elements) or changes. Adding an edge does not change its end nodes, so sharing an unchanged element is allowed.
- With `exclusivePorts`, both use the same port: a port named or bound on the left, or one an edge is attached to.
- One attaches an edge to a port the other matched as `free`.

`once` and `all` end in `converged`; without a match that changes something there is no step.

`exhaustive` ends, in this order of testing:

1. `completed` when `times` steps have been made (`times: 0` ends before any step).
2. `converged` when no match changes anything.
3. `step-limit` when a match would change something and `limits.steps` steps have been made.
4. `size-limit` when the next step would give a graph that is larger than `limits.elements` and larger than the current one. The step is discarded.
5. `cycle` when the graph after step `k` is isomorphic to the graph after an earlier step `j` (step 0 is the input). `start` is the largest such `j`, `period` is `k - j`. The engine compares with at most the 8 latest earlier graphs of an equal structural hash.

A step is tested for `completed` and then `cycle` right after it is made. `size-limit` also applies to `once` and `all`.

`selected` only applies in `once`. Defaults: mode `once`, dangling `delete`, `injective: true`, limits 1000 steps, 16384 elements, 4096 matches. `directed` defaults to `true`, `ensure`, `any` and `free` to `false`.

**Isomorphic** means there is a bijection between the nodes and one between the edges that keeps node kind, ports (by id, with kind, direction and properties) and properties, edge kind, properties, endpoint nodes and endpoint ports, and each of name, x, y, width, height that the rule reads or assigns anywhere (by field name). Ids never count.

## Applying one match

A variable on both sides is preserved, one only on the left is deleted, one only on the right is created. All values are read from the graph before the step.

1. Evaluate every assignment.
2. Delete the images of deleted edge variables, every edge touching a deleted node, and every edge outside the match on a removed port. Delete the deleted nodes.
3. Preserved nodes: a right `kind` replaces the kind (the new kind of a persisted rule; the left `kind` is what is matched). A port id on the left but not on the right is removed. A port id on the right that the node lacks is appended (kind `""` and direction `undirected` when absent). A right port that exists takes the right kind and direction when given.
4. Reuse ensured groups (below).
5. Create the remaining nodes in the order of `right.nodes`.
6. Create the remaining edges, and re-route preserved edges, in the order of `right.edges`.
7. Apply assignments in order to preserved and created elements. `null` removes a property. On nodes, `name` is the node name and takes a string, `x`, `y`, `width`, `height` are node fields and take numbers; any other value, `null` included, leaves such a field as it is, counts as no change and is reported once per assignment as the warning `invalid-field-value`. On edges everything is a property. `id` and `kind` are read only.

### Endpoints

The node of a right endpoint is the image of its variable. Its port is the right pattern port. Without one, when the left pattern edge of the same variable has an endpoint with the same variable, it is the port the matched edge had there (the same side first) unless that port is removed; otherwise there is none. For a left edge matched backwards the sides of the matched edge are swapped; when both directions fit, it counts as forwards.

A preserved edge is re-routed when the computed endpoints or the right kind differ from the edge. With `directed: false` swapped endpoints do not differ, and the edge keeps its own order. A re-routed edge keeps its id and properties.

### `ensure`

Created elements with `ensure: true` form groups: two belong together when an ensured edge joins two ensured nodes, and an ensured edge belongs to the group of its ensured end. Groups are handled in the order of their first node in `right.nodes`, then groups without a node in the order of `right.edges`. A group is reused only as a whole; otherwise all its elements are created in steps 5 and 6, and a group with an edge to a node that is yet to be created is never reused. A reused element does not take part in step 7.

- A node agrees when the right kind agrees, every right port is present and agrees, and every assignment of the variable already holds (a field write that would be ignored holds). With `injective: true` it is none of the images of the match and no node reused before, else no deleted image.
- An edge agrees when the right kind agrees, it joins the nodes of its right endpoints (swapped too with `directed: false`), a right pattern port equals the edge port, and every assignment of the variable already holds. With `injective: true` it is no image of the match and no edge reused before.
- Among several agreeing choices the one with the lexicographically smallest ids wins: node variables in declared order, then edge variables.

### Fresh ids

One counter per run starts at 0. For each created element it increases until `<variable>-<counter>` is unused among nodes (or edges), and that is the id. Created nodes come first, then created edges.

### Created elements

Kind is the right kind or `""`, the name is `""`, ports are the pattern ports in order. With a domain template for the kind, the node starts with the template's ports and properties and takes its width and height (not those of a replaced node); pattern ports then override kind and direction of the port of their id or are appended. Let `D` be the deleted node variables in the order of `left.nodes`, and `i` the position of the variable among the created node variables of `right.nodes`. When `i < |D|`, the node takes x, y, width and height of the image of `D[i]`. Otherwise `x = cx + 80 * (i - |D| + 1)`, `y = cy + 80`, width and height are 0, where `cx`, `cy` are the means over the images of `left.nodes` (0 without any). A created node with an `offset` whose `from` names a left node instead takes x and y of that image plus the offset; x and y are the middle of a node. If its box then overlaps the box of a node of the graph at that moment, it gives way downwards: over the nodes whose x range overlaps, by ascending top edge, `y` becomes the bottom edge plus 40 plus half its own height whenever the boxes overlap. An unset width counts as 96, an unset height as 48. Assignments override.

## Expressions

| Form | Meaning |
|---|---|
| `{"literal": v}` | the value |
| `{"parameter": "n"}` | the binding `n` |
| `{"property": {"var": "a", "property": "p"}}` | `id`, `kind`, `name`, `x`, `y`, `width`, `height` or a property of a matched element |
| `{"port": {"var": "a", "port": "p", "property": "k"}}` | `id`, `kind`, `direction` or a property of a port of a matched node |
| `{"degree": {"var": "a"}}` | the number of edges at a matched node, a self loop once; `null` for an edge |
| `{"unary": {"operator": "not" \| "negate", "operand": e}}` | boolean or number |
| `{"binary": {"operator": o, "left": e, "right": e}}` | see below |
| `{"in": {"value": e, "options": [e]}}` | whether the value equals an option; `[]` is `false` |
| `{"call": {"function": f, "arguments": [e]}}` | see below |

Evaluation is total: it never fails and never stops a run. An absent element or property is `null`.

- `equal` and `notEqual` compare typed values structurally. Integer lexemes are compared exactly, including inside arrays and maps. An integer equals a binary64 number when that number represents the same exact value. Byte values compare by their byte sequences and references compare by ID.
- `less`, `lessEqual`, `greater` and `greaterEqual` compare two numbers or two strings. String order is by code point.
- `not`, `and` and `or` treat only `true` as true.
- `add` joins two strings. Arithmetic involving an integer and integral operands uses checked signed integer arithmetic on magnitudes up to 2¹²⁸ − 1. Whole quotients remain integers. Fractional division or mixed decimal arithmetic uses binary64 when its integer inputs are exactly representable. Division by zero, an out-of-range result or incompatible operands give `null`. `modulo` keeps the dividend's sign.
- `min` and `max` return the selected value using exact numeric ordering. `abs` and `negate` work on arbitrary integer digits. `floor`, `ceil` and `round` return an integer unchanged and apply the corresponding binary64 operation to a decimal number. `sin` and `cos` use binary64 when their input is exactly representable.
- `length` counts string characters, array items or bytes. `contains` tests a substring or an array item. `startsWith` and `endsWith` take two strings. `coalesce` returns the first value other than `null`. Invalid arguments give `null`.

An expression tree is at most 512 deep.

## Why a rule does not match

A search that ends without a match explains itself, by the first of these that holds:

1. `kindMissing`: no element has the kind a left variable requires.
2. `noCandidate` (empty graph) or `portMissing`: no node satisfies a left node variable.
3. `notConnected`: the left side does not embed even when variables may share elements.
4. `notInjective`: it only embeds with shared elements.
5. `forbidden` with the group, `conditionFalse`, `dangling`, `inadmissible`: the latest of these filters that rejected an embedding, in the order of applicability (rule 2 counts as `dangling`).

`partial` is a largest partial match the search reached (a rejected embedding for the filters), `element` the variable that could not be bound (none for the filters).

## Diagnostics

| Code | Severity | Cause |
|---|---|---|
| `unbound-variable` | error | an expression reads a variable that is not on the left, or an assignment targets a variable on neither side |
| `duplicate-variable` | error | a variable is declared twice on one side, or as node on one and edge on the other |
| `unknown-node` | error | a pattern edge endpoint is no node of its side |
| `unknown-port` | error | a pattern edge endpoint port is not declared on that pattern node |
| `duplicate-port` | error | a pattern node declares a port id twice |
| `assignment-to-deleted` | error | an assignment targets a deleted variable |
| `read-only-property` | error | an assignment targets `id` or `kind` |
| `non-finite-number` | error | a number is `NaN` or infinite |
| `unbound-parameter` | error | a parameter has no binding (reported when a run or search is created; the element is the parameter name) |
| `invalid-expression` | error | an expression is deeper than 512, or its text does not parse |
| `invalid-field-value` | warning | reported by a run, see step 7 |
| `unknown-property` | warning | reported by a run before its first step: an expression reads a property (not `id`, `kind`, nor on nodes `name`, `x`, `y`, `width`, `height`; on ports not `direction`) that no element of the variable's kind in the input graph, and no template of that kind, has; once per variable |
| `kind-missing` | warning | a created element has no kind |
| `unconstrained-ensure` | warning | an `ensure` node has no kind, port or assignment |

A forbidden pattern may use nodes of the left side as endpoints without redeclaring them. The `element` of a diagnostic is the edge variable for `unknown-node` and `unknown-port`, else the offending variable. Each cause is reported once per element.

## Work units

One unit is one candidate element, one effect, or one comparison step. `advance(n)` does at most about `n` units; how a run is cut into calls never changes its result.
