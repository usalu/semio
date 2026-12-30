# 🌊️ Flow engine: production check (23 December)

Nothing Rust was compiled or run. "Read" below means read off the source; "executed" names what ran.

## 1. Change 1 (many extension steps per guest turn)

File: `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️extensions/🕸️wasm/📥️request/🦀️.rs` (`evaluate_invoke_clocked`). Read.

| Point | Verdict |
|---|---|
| Present | yes: a loop to reply, refusal, unfunded step, 8 ms slice, yield or cancel |
| Grant accounting | correct: each step's receipt is posted once (`normal_context_posted` skips the ones already posted), the turn's receipt is the difference of the context totals, which `ExtensionInvokeStep::admit` requires |
| Cancel | inside the guest: between two steps, at most one slice late. Across the host: `evaluateCancel` is serialised per extension actor (`🧩️module-loader/🟦️.ts`, `serializeCommandIngressForActor`), so it waits for the pending call to end or publish (256 units or 2 s), not one slice |
| Fairness between request slots | defect: while one cursor is pending, any other `evaluate` request is refused (`evaluation invocation retains another original caller`). A refusal that leaves the cursor non-empty orphans it and every later `evaluate` is refused. Patch 08 |
| Parser units | `source.step(1, …)` is unchanged; the loop calls it until the grant or slice ends, which has the intended effect |

Not traced: whether the JSON grammar cursor reports zero progress (not an error) when the remaining capacity grant of a turn is smaller than a fresh one.

## 2. Flow patches, read like a compiler against the live tree

| Patch | State | Needs | Note |
|---|---|---|---|
|`02`|already in the live tree (reverse dry run is clean)|none|tests only; imports, `#[path]` and dev-dependencies read, no fault|
|`05` list input rule|no fault found|none|phases 90 to 93 are free, `target == ["list"]` and `Value::null` type-check|
|`06` clock stride|no fault found|none|`StepContext` reaches `owe_clock_read` through `Deref`. Law numbers reproduced by a Python twin (executed)|
|`07` reply size|no fault found|stack B (`c4a-binary-lane`)|`json_to_pack` has no caller left after the whole stack|

No patch file was changed. Dry run on the live tree (executed): 05 and 06 clean; 07 two hunks fail without stack B; 08 needs 06; 09 needs 05. The chain `189b`, `c4a`, `404a`, `05` to `09` applies to a temporary copy, `brep` rejects of `189b` aside (its other files were not copied). The whole B and C list with 05 to 07 applied to a temporary copy with no rejected hunk.

## 3. Open rows of `flow-engine-gaps.md`

| Row | Live state (read) | Action |
|---|---|---|
|German operator and channel labels|closed: every extension has `🌐️translations/🔣️.json`, no entry with `en` lacks `de` (executed scan); coverage of every declared operator not checked|none|
|Cycle named, nodes outside evaluated|open and worse than listed: `project_tree` builds from `raw_dag_snapshot`, which keeps only `acyclic_wires`, so a cycle from merged edits silently drops the closing wire and the node computes from a default|patch 09|
|Cycle drops the later wire silently|same root|patch 09 (the wire is still not drawn on the canvas)|
|Published `in` values show the typed parameter|unchanged, not a lost error|not done|
|Failed reply leaves a preview latch|other sessions' editor code|not checked|

## New patches (not in `apply-c.sh`; add after `flow:07-extension-reply-size`)

- `08-evaluate-second-caller-waits.patch`: another caller waits without progress; an orphaned cursor is closed by the next caller's turns. Law `a_second_caller_waits_behind_the_pending_invocation`, fixture `🚦️two-callers`. The orphan road has no law.
- `09-cycle-fails-only-its-nodes.patch`: `FlowGraphIndex::cycles`, `FlowHost::refuse_cycles` (a member becomes a failed input node naming its cycle), fault code `cycleAmong` in English and German, `is_metadata` lets `$fault` through. Cases in the graph-index fixture (graphlib `findCycles`), the error words and `🔁️cycles`. Limits: cycles inside a cluster are unchanged; `semio-os-flow-host-core` has source limits (4000 active lines) that were not measured. The Tarjan walk matched brute force on 20 000 random graphs in a Python twin (executed).

## 4xx patches (owner: gen3d)

They apply in list order with no rejected hunk (executed). Not compile-reviewed: only `409` and the head of `407` were read, no fault seen there. `apply-c.sh --check` stopped at `2d:b5-vector-faults` when run at about 20:50; my own temporary-copy run of the same list did not reproduce it.

## Tests

**No test has a result.** Rust: none compiled or run. TypeScript: the queued `one-local-run.py` run finished with 0 passed and 4 failed, and none of the four executed a test. The runner reported `The following filters did not match any test files` inside its source snapshot for copies under `🗑️generated`; it appears the snapshot does not carry that folder (inference, not checked). My earlier explanation, a missing `.test.` in a file name, was wrong. The copies are deleted.

The tests can run through `one-local-run.py` once the patches are in the live tree:

- `🌊️flow/🖥️host/🧯️error-words/🧪️tests/🟦️.ts` (patches 09, 10)
- `🧠️neural/⚙️engine/⏱️evaluation/🧪️tests/⚖️input-law/🟦️.ts` (05, 09)
- `🌊️flow/🗿️artifacts/🌊️flow/🧬️schema/📸️snapshot/🧪️tests/🔬️graph-index/🟦️.test.ts` (09)
- `🌊️flow/🖥️host/🌳️host-evaluation-history/🧮️evaluation-steps-and-tree-building/🧪️tests/🚦️node-states/🟦️.test.ts` (10, new)
- `🔌️plugin/⚛️reactor/🔄️turn/📥️receiving/📦️completed/🧪️tests/🟦️.ts` (07)

## Job A: `Widget::InputContent` (stack E). Shape first, for gen3d

Replaces the earlier `c1` shape (dropped): built on g1-m21's byte files (`📡️replication/🎮️mutation/🧱️byte-reference`, `🫙️blob-port`). Shape only, no patch yet.

```rust
#[dsl(key = "inputContent")]
InputContent { id: String, file: semio_framework_replication_mutation::BlobReference, name: String },
```

| Point | Shape |
|---|---|
|Document and wire|`{"kind":"inputContent","id":"…","file":{"root":"<64 hex>","byteSize":<bytes>,"mediaType":"model/step"},"name":"part.step"}`|
|Kind and port|operator kind `primitive.content`, one output channel `content`|
|Value on the wire|`{"$schema":"content","root":…,"byteSize":…,"mediaType":…,"name":…}`; an importer takes it on an input of value type `content`|
|Add, replace, remove|the existing widget mutations; one edit with the import node and its wire|
|`references()`|each widget mutation leaf returns `file.stored()` for every `InputContent` it or its inverse holds (`Vec<StoredReference>`)|
|Cache key|the decoding node's key is `(root, options, decoder id, decoder version)`; `name` stays out|
|Feed to a component|the flow host reads with `BlobFileRead::step` and passes chunks on the binary lane `c4a`; components get no blob effects|

Prerequisite in the framework (owner g1-m21): `BlobReference` lacks `semio_framework_value::NativeReceive`, which `Widget` derives. One derive line; whether `DslReceiving` needs more was not checked.

### What is needed from the blob-port reactor wiring (`🐍️blob-port-wire.py`, not installed)

| Need | In the script? |
|---|---|
|The wiring installed and compiling (`tasks_blobs::blob_mailbox`, drive each turn, close with the instance)|yes, not installed|
|A mailbox for the flow evaluation when it is a tool run (`ToolRunJobRequest::blobs`, generation3d)|yes|
|A mailbox for the flow evaluation when it is a command or pending effect (flow editor, `flowEvalTick`): an accessor or a `BlobScope` around command dispatch and pending effects|no: the scope is lent to renders only, as far as the script's anchors show|
|A way to resume evaluation when a blob arrives: today a `Surface` waiter redraws, and a render cannot arm the next tick. Needed: a waiter that re-arms the instance's pending effects, or a tick on redraw|no|
|A write failure that reaches the user (a command cannot await the receipt)|shows as `Missing` with `BLOB_MISSING_TEXT`|

The second and third "no" rows block step 4 for the flow editor. No second pending mechanism is proposed.

Still to write after that: the variant (about 107 `InputImage` match sites in 66 Rust files show the surface), `references()`, the feed loop, release on replace, delete, cancel and close, the pending state (en/de), the decoder version in the key.

## Job B: bypass and disable (stack E)

Nothing like it existed (read): "preview off" only hides a preview, and `bypassed` in the cluster explode code is a local variable.

`10-node-bypass-and-disable.patch` (needs `05` and `09`): the state is the neuron parameter `$state` = `bypassed` or `disabled`. `$` keys are metadata and never operator inputs, and the existing `ChangeWidget` mutation sets it, so it is one mutation and undoable with no schema change. `FlowHost::apply_node_states` rewires the evaluation tree: a bypassed node's consumers take the source of its first wired, type-fitting input; a disabled node has failed (`nodeDisabled`), a bypassed node with nothing to pass has failed (`nodeBypassedNoInput`); dependants report it as their root cause, in English and German. Law and TypeScript twin over `🚦️node-states/🧫️fixtures`.

Not in the patch: the command, context-menu entry and shortcut that set `$state`, and how a node in either state is drawn. Only wired inputs pass through (not typed literals or defaults); nodes inside a cluster are unchanged.

## Stack E

Patches are not listed in any apply script. Order: `05`, `06`, `07`, `08`, `09`, `10`. `10` is the stack E patch of this session; `08` and `09` belong with stack C.
