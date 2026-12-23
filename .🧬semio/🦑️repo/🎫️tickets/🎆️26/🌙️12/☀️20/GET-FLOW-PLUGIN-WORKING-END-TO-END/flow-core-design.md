# Flow core design: lists, functions, loops, errors

Binding for the core agents. Extension authors only need `flow-extension-contract.md`.

## Findings that led to this (22 Dec 2026)

- The browser evaluates a graph with `BudgetedEvalState` (neural engine, `⏱️evaluation/🦀️.rs`). Its phase 14 refuses every neuron that has a nested tree ("original cluster requires its retained invocation cursor"), so one cluster fails the whole graph. The plain evaluator (`Evaluator`) supports clusters.
- A missing output channel (phase 43) also aborts the whole graph instead of the one node.
- No list is ever mapped over a single input; `validate_neuron_inputs` refuses it.

## 1. Lists over single inputs (registry)

Implemented in the registry dispatch, plain and step-wise, so it holds for every extension and costs one call per node.

- A channel is **mapped** when its cardinality is not a collection, it is not the variadic input, it declares value types that do not include `list`, and it receives a dictionary with `$schema: "list"`. An untyped channel or one that accepts `list` receives the list whole.
- Several mapped channels run in step. The count is the longest list; a shorter list repeats its last item. Any empty mapped list gives empty lists on all outputs. Not mapped inputs are constant.
- Items that are lists themselves map again, to a depth of 8.
- Every output channel becomes a list of the item results, in order. An output that is a list per item becomes a list of lists.
- A failing item fails the node; the message names the item, counted from 0.
- At most 65,536 items per node; above that the node is refused with a clear message.
- Step-wise: one item after another inside the given budget, progress is items done of items total, cancel stops at the next boundary.
- Connecting a list output to a compatible single input is a valid wire.

## 2. Functions and loops (evaluator)

A neuron with a nested tree is a function. `params.mode` selects how it runs; absent means `once`.

| mode | behaviour |
|---|---|
| `once` | inputs go to the input boundaries, output boundaries come back |
| `each` | runs once per item, same rules as section 1; every output is a list |
| `filter` | input `items`; body gets `item` and `index`, answers boolean `keep`; outputs `kept` and `rejected` |
| `fold` | inputs `state` and `items`; body gets `state`, `item`, `index`, answers `state`; outputs `state` and `history` |
| `repeat` | body outputs feed the inputs of the same name; boolean output `again` decides after each round; `params.maximum` rounds (default 1,000, at most 1,000,000); reaching the maximum with `again` true is an error of that node |

- Every function accepts two reserved optional inputs: boolean `when` and `otherwise`. With `when` false the body is **not evaluated**; every output is `otherwise` (absent when not wired). This is the lazy branch that lets recursion end.
- Kind `call` runs a function defined elsewhere in the document; `params.function` is the id of that cluster, `mode` applies as above. Recursion is allowed to depth 256; deeper is an error of the calling node.
- Nested functions, nested loops and extension operators inside bodies work at any place. Independent iterations (`each`, `filter`) collect all their pending extension work in one wave; `fold` and `repeat` advance round by round.
- Results of body nodes use the same cache as all other nodes.
- Progress and cancel work between any two body nodes.

## 3. Errors stay at their node

- A node that fails holds an error answer; the rest of the graph is evaluated.
- A node whose input comes from a failed node or a missing channel is not called. It holds an error that names the source node, so the UI can show the cause.
- Only a damaged document (cycle, unknown wire end) refuses as a whole, naming the nodes.

## 4. Proof

Each rule gets a language-neutral JSON case. The same cases run in the plain evaluator, in the step-wise evaluator with a budget of 1 and with a large budget, and in an independent TypeScript interpreter written only for the test.

## 5. Reading, creating and updating other artifacts

Audit result (22 Dec 2026): Flow has no such node. The plugin runtime declares `artifact-read`, `artifact-write`, `registry-query` and `link-resolve`, but on the native host the only handler always faults (`UnwiredRouterEffectHandler`) or the import is `not_wired`; in the browser no answerer for these requests was found yet. Working access exists only in the workspace gateway and in the shell/hub document sessions. The `outputAction` and `outputExport` widgets only store a label.

### Nodes

| node | inputs | outputs |
|---|---|---|
| `artifact.read` | `artifact` (reference, picked from the space or wired) | `artifact`, `content`, `revision`, plus one typed port per field that the author opens |
| `artifact.create` | `kind`, `name`, and typed inputs of the chosen kind | `artifact`, `revision`, `applied` |
| `artifact.update` | `artifact`, `mutation`, and the typed inputs of that mutation | `artifact`, `revision`, `applied` |

They work for every installed artifact kind, without a list of kinds in Flow: kinds, schemas and mutations come from the runtime descriptors. An artifact reference is its own value (`$schema: "artifact"`, reference plus pin: live or a fixed checkpoint), so references travel on wires and in lists.

### Rules

1. **Evaluation stays pure.** A create or update node evaluates to an *intent*: target, mutation, inputs, and their hash. It never writes by itself.
2. After an evaluation has settled, the host compares intents with what was last applied and sends only the differences, as normal mutations through the target's own event log, in one transaction per run, undoable there.
3. **Parametric identity.** A create node owns the artifact it created. The first run creates it; later runs update the same one. In a list, item *n* of the node owns its own artifact; items that disappear are reported and only removed by explicit action.
4. **Exactly once.** The mutation id is derived from Flow document, node, item, target and input hash. Repeats, reloads and several collaborators evaluating the same graph give the same id, and the event log keeps one.
5. `apply` is `live` (coalesced while dragging) or `manual` (button on the node). New nodes start `manual`.
6. Reads follow the source: a change of the source re-evaluates the readers. A graph that would read what it writes itself is refused at the node, not run in a loop.
7. The acting person's own rights apply. A missing right, a deleted target or a conflict is an error of that node.
8. The state "last applied" is recorded as events in the Flow document, not kept in memory.
9. `outputAction` and `outputExport` run through the same path: a button that runs an action, and a real file.
