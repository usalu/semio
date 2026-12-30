# Flow engine and non-geometry extension gaps (flow-core, 2026-12-22)

## Current state (16:17): g1-m22's engine wins

g1-m22 keeps the design of the neural engine and the simple extensions. The sections after this one describe this session's earlier work and are history where they concern N or E.

Read from the files that have arrived. Missing on disk: `N/⏱️evaluation/🧩️function/🦀️.rs`, `N/📔️registry/🗺️mapping/🦀️.rs`, `F/🗃️operators/✍️authoring/🦀️.rs`. Nothing compiled.

| Requirement | Verdict | Evidence |
|---|---|---|
| Error stays with the node, names the root cause | met | `N/🦀️.rs` `refusal`: `node \`X\` failed: …`, an answer carrying `source` passes through unchanged; input validation is a per-node `Invocation::failure` |
| Dependants are not dispatched | met | `collect_neuron_input` returns the refusal instead of an input |
| Functions call extension operators within the budget | met in the walk; bodies unverified | `walk`: one `spent` counter and `keep_answers` pending calls at every depth, deduplicated by node hash; `function` module missing |
| Longest list, last item repeats, empty gives empty, nested lists, whole for untyped and collection ports | met by its mapping fixtures; implementation unverified | `N/📔️registry/🗺️mapping/🧪️tests` |
| Extension runs in waves, progress and partial results for long lists | unknown | `mapping` missing. Its limit is 65 536 items and 8 levels. To check: a contributed stub mapped in `Registry::dispatch` would ask for one item at a time under the item's hash |
| Unchanged tick keeps the published result | met (our host change, still in place) | F evaluation steps `publish_held_baseline` |
| `count` only for variadic outputs | met (our host change, still in place) | F snapshot host, evaluation source, dag conversion |
| Connect list output to single input | met | `channel_compatible`, `maps_lists`; host, board and renderer carry our list rule |
| Global error shown over an older result | met (our host change, still in place) | F evaluation steps |
| Cycle named | partly | one global error listing the nodes; nodes outside the cycle are not evaluated |
| German operator and channel labels | missing in `OperatorInfo` and `ChannelSpec` | its list crate references `🌐️translations`, so it may be in progress |

### Compared with the contract sent to the 2D and 3D sessions

Same: item ports, longest list, last item repeated, empty list gives empty outputs, lists of lists, whole for undeclared and collection ports, scalar ports must declare value types.

Different: the limit is 65 536 runs (not 100 000) and 8 levels; a list with a gap is refused; a failing item reads `item N: …`; an operator can declare that it forwards lists whole; the registry also refuses a list whose declared item types do not fit (host, board and renderer do not see item types). Waves of 64 and published partial results are not confirmed in the new engine: do not rely on them.

### Patches

- `flow-core-item-ports.patch`: an engine law that reads the shared `item-ports.json`, so evaluator and connect twins cannot drift. Not applied: the engine's file set is incomplete.
- No patch for the unknown rows until `mapping` and `function` arrive.
- This session's superseded lacing module, laws, fixtures and oracles are in `flow-core-replaced-engine/`, and so are the extension fixtures and oracles (`extension-oracles/`), removed once g1-m22's own `🧫️fixtures/🔣️.json` and `🔮️oracle` covered every extension; the math retained fixture is back to its original rows.
- `flow-core-change.patch` (rebuild with `flow-core-patch.py`) holds the fixes kept on top of g1-m22's files; `flow-core-watch.py` reports replacements.

---

## Earlier record


Paths: **E** = `✏️s/🔌️plugins/🌊️flow/🧩️extensions`, **F** = `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow`, **N** = `🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine`.

Line numbers refer to the sources before the fixes. "Fixed" means written, not compiled: see [Verification](#verification).

## Fixed: wrong results

| Gap | Evidence | Fix |
|---|---|---|
| `list.get` always returned one item: the host injects `count` as a bare number, the operator only read a number dictionary | E/📃️list/🦀️.rs `read_number`; F/🗿️artifacts/🌊️flow/🧬️schema/📸️snapshot/🧾️host/🦀️.rs:71 | list readers accept both forms |
| Negative or non-numeric index read, overwrote or removed item 0 (`as usize` saturates); wrap with `-1` gave item 0 | `Get`, `Set`, `Remove` | whole-number index, refused outside the list, `rem_euclid` wrap |
| `list.append` overwrote an existing item in a list with a gap; `list.set` created gaps | `Append`, `Set` | append after the largest index; set only inside the list |
| Every neuron with authored output ports got `count`, clobbering an operator's own `count` input (series, `brep.xform.linearPattern`) | 🧾️host/🦀️.rs:70, F/🖥️host/📥️evaluation-source/🦀️.rs:33, 🗺️dag-node-conversion/🦀️.rs:43 | injected only for variadic-output operators |
| A tick with nothing changed replaced the published evaluation with an empty one in a fresh host | F/🖥️host/🌳️host-evaluation-history/🧮️evaluation-steps-and-tree-building/🦀️.rs:61 | the host republishes the held baseline |
| `sqrt(-1)`, overflow, `ln 0` returned NaN or infinity silently | E/🧮️math/⏱️retained/🦀️.rs `advance` | refused: `result not finite` |
| Divide, modulo and remap refused legitimate tiny values (`< f64::EPSILON`) | E/🧮️math/🦀️.rs:157,167,210 | exact zero check |
| `math.random` without a seed used the clock: not cacheable, and `SystemTime::now` traps on `wasm32-unknown-unknown` | E/🧮️math/🦀️.rs:218 | seed is required (its channel default is 0) |
| Story elements and building stories were ordered as text (`10` before `2`) | E/🏗️bim/🦀️.rs `list_from_variadic`, `collect_elements_and_spaces` | numeric order |
| BIM elements accepted zero, negative and non-finite dimensions | element operators | refused |
| `dictionary.keys` returned one comma-joined text, ambiguous for keys holding commas | E/📖️dictionary/🦀️.rs `Keys` | returns a list of texts |
| `dictionary.set` could overwrite `$schema`; `dictionary.has` reported it | `Set`, `Has` | reserved |
| `list.range` had no upper bound (a large count froze the app) and was really a series | E/📃️list/🦀️.rs `Range` | bounded at 100 000; renamed `list.series`; new `list.range(start, end, count)` with the 3D catalogue's meaning |

## Fixed: missing operators

- list: `series`, `range`, `sort`, `slice`, `concat`, `dispatch`, `crossReference`, `repeat`
- logic: `less`, `lessOrEqual`, `greaterOrEqual`, `equal` (tolerance), `and`, `or`, `xor`, `select`
- text: `lower`, `trim`, `length`, `contains`, `replace`, `split`, `join`, `format`, `parseNumber`
- math: `clamp`, `interpolate`, `asin`, `acos`, `atan2`, `radians`, `degrees`, `ln`, `exp`, `pi`

## Engine (N, owned since the ownership extension): written, not compiled

| Gap | Now |
|---|---|
| An input validation error of one node aborted the whole walk | the fault stays with the node; dependants answer `{error, errorSource}` without being dispatched |
| A failed node's `{error}` flowed downstream as data; a missing source channel became a value | root cause and source node are inherited; a wire from a missing channel is a fault of the consumer |
| A cluster dropped pending extension calls and ran outside the budget | the cluster walks on the shared dispatch counter and keeps its pending calls; its answer is the inner fault when a boundary failed |
| A global walk error was hidden behind an earlier result | always published |
| No list matching | lacing contract below |

### Lacing contract

A fixed input port that declares value types without `list` and whose cardinality is not a collection is an item port. A list wired to it runs the operator once per item (extension operators too: one dispatch and one pending invocation per item, cached per item). The longest list decides the number of runs, shorter lists repeat their last item, one empty list means no run, and every output (declared or authored variadic) is then an empty list. Every output is a list; lists of lists lace level by level. Undeclared, collection, wildcard and variadic ports take the value whole, so every scalar port must declare value types (`drawing_channel` in the draw extension declares none). At most 100 000 runs per node; the budgeted walk stops between runs, publishes the leading finished runs, asks at most 64 extension runs per wave, and is cancelled by not ticking further. A source declaring `list` may be connected to any item port (registry, flow host, board engine, renderer; shared fixture `N/🧪️tests/🧫️fixtures/🔌️item-ports.json`).

## Open (engine)

| Severity | Gap |
|---|---|
| Medium | `OperatorInfo` and `ChannelSpec` carry English only; no operator has a German label (cross-cutting, to be announced before changing) |
| Medium | The retained walk (N/⏱️evaluation, playbook) has no defaults, no fault isolation and no lacing |
| Low | No numeric progress for a laced node: only the growing output lists |
| Low | A laced node rebuilds the hashes of its finished runs on every resumed tick |
| Low | Node hash does not separate `null`, `false` and `{}` |
| Low | The port-types fixture has no `list` row yet |

## Open, outside this scope (other sessions)

- One failed extension reply can leave a preview window's latch in flight (2D/3D editor retained commands); unverified beyond reading.

## Open, in scope

| Severity | Gap | Note |
|---|---|---|
| Medium | The published `in` values show a typed parameter instead of the wired value (F/🌉️bridge/🦀️.rs:298 and 📤️publication/🖼️display) | cold and paged projections must change together and need the synapses; not done without a compiler |
| Medium | A cycle created by merged edits drops the later wire silently (F/🖥️host/🌳️host-evaluation-history/📝️dag-sync-widget-properties-and-canvas-settings/🦀️.rs:82) | needs a per-node cycle error |

## Parallel rewrite of the extensions (g1-m22, since about 15:33)

g1-m22 is rewriting the flow extensions live and its versions replaced this session's (kept under `.cache/f/lost/`). Its catalogue is larger and covers the operators added here, so nothing was merged back over it; the extension rows under "Fixed" above describe the replaced versions and have to be re-checked against the new sources. At 15:55 nine modules of the math crate were declared but absent, so it could not compile. The fixtures and oracles `E/*/🧪️tests/🧮️operators` and `🧫️fixtures/🧮️operators` follow the replaced semantics (the list ones are no longer referenced by a Rust test).

## Stale generated files

The extension descriptors (`E/*/🧩️component/🔣️.json`, `🛂️.descriptor.semio`) and the hub composition descriptors still list the old operator set until a component build describes them again.

## Verification

See the final report of the session. No Rust verdict exists unless a run id there says so.
