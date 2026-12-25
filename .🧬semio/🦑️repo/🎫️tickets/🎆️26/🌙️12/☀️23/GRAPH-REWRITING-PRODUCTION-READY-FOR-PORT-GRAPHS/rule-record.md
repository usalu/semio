# 📜️ Persisted rule record and mutations

One rule graph with a role per element replaces `lhs`, `rhs`, `Pattern` and the clause lists. Left and right are views of it, so they cannot contradict each other.

| Role | Left canvas | Right canvas | Meaning |
|---|---|---|---|
| `preserve` | yes | yes | matched and kept |
| `delete` | yes | no | matched and removed |
| `create` | no | yes | added |
| `forbid` | yes, marked | no | must not exist, grouped by `group` |

An element drawn on either canvas starts as `preserve`. The editor changes roles explicitly.

## Snapshot

`workingGraph` (unchanged child), `rule`, `parameterBindings`, `ruleLayout` (one position per variable).

- `rule`: `nodes`, `edges`, `condition?`, `groups?` (`name`, `condition?` of a forbidden group), `assignments`, `parameters`, `strategy`
- node: `var`, `kind?`, `newKind?`, `role`, `group?`, `ensure`, `ports[]` of `id`, `kind?`, `direction?` (`in`, `out`, `undirected`), `newKind?`, `role?` (`delete`, `create`; absent keeps), `any?`, `free?`
- edge: `var`, `kind?`, `newKind?`, `role`, `group?`, `ensure`, `directed`, `source` and `target` of `node`, `port?`
- `condition` and assignment `expression` are text in the rule expression language (see `expression-language.md`). `$name` reads a parameter.
- assignment: `var`, `property`, `expression`
- parameter: `name`, `kind`, `default`
- `strategy`: `mode` (`once`, `all`, `exhaustive`), `dangling` (`delete`, `refuse`), `injective`, `limits` of `steps`, `elements`, `matches`, `times?`

Defaults: mode `once`, dangling `delete`, injective, limits 1,000 steps, 16,384 elements, 4,096 matches.

## Mutations

Keyed by variable, so concurrent edits of different elements merge.

- `create-rule-node`, `change-rule-node`, `delete-rule-node` (also removes its edges, assignments and position, with an exact inverse)
- `create-rule-edge`, `change-rule-edge`, `delete-rule-edge`
- `rename-rule-variable` (graph, condition, assignments and position in one leaf)
- `edit-condition` (with `group?` the condition of that forbidden group)
- `set-assignment`, `remove-assignment` (keyed by variable and property)
- `set-parameter-spec`, `remove-parameter-spec`
- `change-strategy`
- unchanged: `edit-working-graph`, the parameter-binding and layout mutations
- removed: `edit-lhs`, `edit-rhs`

A mutation that would leave a dangling edge, a duplicate variable or an edge whose role contradicts its ends is refused by name. A preserved edge needs preserved ends.

## Compilation

`compile_rule` maps `preserve` plus `delete` to the engine's left side, `preserve` plus `create` to its right side, and each `forbid` group to one forbidden pattern.
Unfinished text (a condition that does not parse) is a diagnostic on its element. The preview keeps the last valid result.
