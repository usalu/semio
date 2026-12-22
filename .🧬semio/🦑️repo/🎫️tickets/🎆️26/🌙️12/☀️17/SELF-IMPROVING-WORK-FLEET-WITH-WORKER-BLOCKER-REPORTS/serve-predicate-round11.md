# Serve predicate, round 11 (revised: no lock-out)

Prepared outside the live tree. Nothing in the live tree was changed except this report.

- Prepared files: `/private/tmp/claude-501/s/894398857286/scratchpad/serve-predicate/new/` (mirrors repo paths)
- Manifest: `/private/tmp/claude-501/s/894398857286/scratchpad/serve-predicate/manifest.json` (built by `build-manifest.py` in the same folder)
- Clones: `v/` (changed) and `v0/` (unchanged). Both were made with `clone.py <dir> empty.json`.

## The defect

On 12-21, g1-m11 was "ready, refreshing" (stage repo-mcp). The scheduler placed a pinned `test-file` there. The checkout worker's `begin` then refused it, because its sealed implementation could not be promoted. The client printed only "refused after accepting, by not-ready".

Three verdicts disagreed:
- the readiness record said ready;
- the agent's load report said it had headroom;
- `begin` refused.

## The rule (one pure predicate)

The module is `🌐️remote-execution/🚀️offload/🔬️checkout-test/🍽️serves/`: schema, `🟦️.ts`, `🧪️vectors.json`, `🐍️.py` and `🧪️tests/🟦️.ts`.

The input is:
- `implementation`: sealed, promoting since, or failed at with a detail;
- `previous`: `{state, serves}` or null. `serves` is `ownSourcesUnaffectedV1` of `🏛️sealed/🌳️state`;
- `readiness`: `{ready, detail}` or null;
- `job`: `{operation, capability}` or null. A null capability is a checkout test file. A null job is the worker as a whole;
- `nowMs`.

The output is `{serves, reason, detail, en, de}`. The predicate first judges the worker as a whole, in this order:
1. The readiness record says not ready: `not-ready`, and the worker does not serve.
2. The implementation is sealed: `sealed`, and the worker serves.
3. The last complete state serves: `previous`, and the worker serves with that state and says so.
4. The implementation is promoting: `promoting`, and the worker does not serve. The detail is the seconds so far.
5. Otherwise: `promotion-failed`, and the worker does not serve. The detail is the bounded cause.

Then it looks at the job. If the worker does not serve, but the job's capability is a recovery capability, the worker serves that job: `recovery`, with the detail set to the reason it otherwise does not serve. **A worker therefore never locks itself out.**

The vectors include the cases asked for:
- a promoting worker refuses `test-file` and admits `tools setup`;
- a worker whose promotion failed refuses `test-file` and admits `tools setup` and `doctor`;
- a worker that is not ready admits `tools verify`;
- a checkout test file is refused while the worker promotes;
- a serving worker admits both `test-file` and `tools setup`.

The Python oracle computes every full verdict, sentences included, from the vectors, the predicate's schema and the remote-operation schema.

## Recovery operations: derived from the catalogue and the policy, not a list in code

- The catalogue already gives every remote operation a `capability` (`⚙️operations/🔣️catalog.json`). Of the operations remote-allowed today, `tools setup` and `tools verify` have the capability `tools`, and `doctor` has `doctor`.
- A new field in the remote-operation policy (`🛰️remote-operation/🧬️schema/🔣️.json`, not included by Rust) marks recovery: `policy.recovery = {"capabilities": ["tools","doctor"], "property": "semio-serving", "value": "recovery"}`. It is described in EN and DE, and is a required member of `Policy`.
- The predicate's test derives the set from the catalogue (`remoteOperationTableV1()`) and the policy, and checks that it is exactly `doctor`, `tools setup` and `tools verify`. It also checks that every vector carries the catalogue's capability for its operation.
- A cleaner per-operation mark would be `remote.recovery: true` in `⚙️operations/🔣️catalog.json` and its schema. **That catalogue is included by Rust** (`⚙️operations/📦️packages/🦀️rust/tests/catalogue.rs` includes `🔣️catalog.json`; `⚙️operations/🦀️.rs` includes the generated `🗜️runtime/🔣️.json`), so I did not make it. The exact change would be: add an optional boolean `recovery` to the remote spec in the catalogue schema; set it on `tools setup`, `tools verify` and `doctor`; then replace `policy.recovery.capabilities` with a lookup of that flag.

## Where the predicate is wired

| Place | Behaviour |
|---|---|
| Checkout `begin` | Done. It derives the job from the request: the remote operation, with its capability from the catalogue, or a checkout test file. A recovery job runs at once, without waiting for promotion. Every other job waits for promotion of the current cut, unless the last state serves. A job that is not served is refused with the bilingual verdict. If the last state serves, the run is pinned to it. |
| Placement (replaces the load-report change) | Done. The worker re-judges itself whenever its properties are refreshed (every 15 s, `processReadiness.refreshMilliseconds`). While it does not serve, it offers the property `semio-serving=recovery`. The property renewal now accepts that property name (`👷️worker/🟦️.ts`, `workerPropertyBaseV1` names). The scheduler's `placementServesV1`, used by `placementCompatibleV1` and by the standing, gives such a worker only operations of a recovery capability. Every other job is declined *before* acceptance with `<origin> excluded by not-serving`, a closed state added to `SafeSchedulerRefusal`. It is in `waiting.excluded`, so it counts as momentary. Its sentence is in the schema, in EN and DE. |
| Agent load report | **Reverted to the live version.** Forcing `headroom:false` would also have blocked the recovery operations. The placement property does the job instead, and needs no `WorkerWhy` code, whose enum is Rust-included. |
| Readiness record and `why-not-ready` | **Blocked**, unchanged from the first round. They need Rust-included schemas (`🛰️sidecar/🚦️ready/🧬️schema/🔣️.json`, `🩺️why-not-ready/🔣️.json`), and the command runs natively in `🩺️why-not-ready/🦀️.rs`. The proposed shape: the worker writes its verdict to a machine-local record; the readiness `Status` gains `serving`; and `why-not-ready` uses it to say "ready, serving the previous implementation while the new one is promoted" or "not serving until promoted". |
| Client prints the full refusal | Done. The scheduler appends the worker's message to the closed decline as `saying "…"`: one line, no quotes or control characters, at most `limits.maximumRefusalMessageCharacters` (800). The client and the command print it. |
| Last-state port | The shape is defined (`CheckoutTestPreviousStatePortV1`: `{state, serves, environment}`), but **Stage 1 has to supply it**. Until then, `previous` is null. |

### How recovery operations run today, and what they need

- **What runs:** the remote-operation worker runs `[repo, ...argv]` with the *installed* `repo` binary (`readyRepoBinaryV1`), in the worker's checkout, with the stage environment.
- **No implementation floor:** the floor applies only to `run` (`policy.implementationFloor.operations`), so the checkout gate is the only thing that held them back, and it no longer does.
- **What the binary does with them:** the native part is used where it applies, for example the warm `tools setup` path. Otherwise the binary sends them through the sealed trampoline, which treats them like any other command and promotes the live tree first. `tools setup`, `tools verify` and `doctor` are not in the trampoline's stored-only set (`diagnosticStoredOnlyV1` / `collectorStoredOnlyV1` in `🏛️sealed/🚦️trampoline/🟦️.ts`).
- **Consequence:** on a worker whose promotion fails because the tree is broken, they can fail at that same promotion. They need to run on the last stored sealed snapshot, the installed tools, without promoting. That means adding them to the trampoline's stored-only path, or to its fallback. **The trampoline is Stage 1's area, so I did not change it.**

## Landing manifest (base = live sha at preparation; definitions first; each batch importable on its own)

1. **serve 1**: remote-operation schema (recovery policy, `not-serving`, the `saying` clause, the limit, the texts), client, command (rebased onto the live `ae7c2d4e1436`), `waiting.json`, `waiting.py`.
2. **serve 2**: the predicate module (5 new files).
3. **serve 3**: checkout worker, remote-operation worker (port type), generic worker (property renewal names), checkout-test suite, launcher-refusal worker test.
4. **serve 4**: placement `🟦️.ts`, standing `🟦️.ts`, standing test, standing `🐍️.py` (the random fleets now include recovery-only workers and operation capabilities, and the oracle models `not-serving` and the `generation` rule).
5. **serve 5**: scheduler `🟦️.ts`, scheduler suite, `waiting.test.ts`.

If batch 3 lands without 4, the scheduler ignores the unknown property, and `begin` still refuses non-recovery jobs. Every changed `.ts` file passes `landing/strict/parse.mjs`: "strict parse ok".

## Tests

All 69 files were run in the changed clone with bun, `nice -n 10`, at most 3 at a time. Result: **382 passed, 10 failed, all in 7 files, and each of those fails the same way in the unchanged clone `v0`**:

| File | Cause (also in v0) |
|---|---|
| `🔬️checkout-test/🧪️tests/wait-note.test.ts` | assertion |
| `🔬️checkout-test/🧪️tests/🎯️target-platform/🟦️.ts` (3) | assertion / missing observation |
| `🔬️checkout-test/🧭️replica/🧪️tests/lag-order.test.ts` | assertion |
| `🛰️remote-operation/🧪️tests/📦️artifacts/sealed-receive.test.ts` | `./sealed-receive.json` missing in the tree |
| `🛰️remote-operation/🧪️tests/🟦️.ts` (catalogue test) | assertion |
| `🛰️sidecar/🚦️ready/🧪️tests/🟦️.ts` (readiness main suite) | calls `repo` and fails at load in any clone (`process.routing.workspace-root-with-paired-build-and-package`) |
| `🧪️tests/💽️disk/🟦️.ts` (2, launcher back-off) | timing; v0 had one more, flaky |

The changed-and-passing suites:
- predicate: 4/4, with 20 vectors and the oracle;
- checkout-test main suite: 49, 2 skipped. It includes the new test: while promoting, the worker offers `semio-serving=recovery`, runs `tools setup` at once while `test-file` waits for promotion, and drops the property once sealed;
- standing: 6/6, including 600 random fleets that reach `not-serving`, and a case where a recovery-only worker takes `tools setup` and `doctor` and declines `test-file` as `excluded by not-serving`;
- placement: 12;
- scheduler main suite: 42;
- launcher-refusal worker: 2;
- `waiting.test.ts`: 3.

## Risks

- **15 s lag:** the property follows the verdict at most 15 s late (property refresh). A job placed in that window is still refused by `begin`, with the full message.
- **Plain checkout tests are not gated before acceptance.** A checkout test file that is not a `fleet run` operation (`repo test-file` offload) carries no operation capability, so placement cannot tell it apart. `begin` refuses it after acceptance with the full message. Gating it before acceptance needs a property that plain checkout requests carry, and those property names are in Rust-included schemas (checkout-test, offload).
- **Recovery can fail with the tree:** recovery operations still go through the trampoline's promotion (see above) until Stage 1 makes them stored-only.
- **`not-serving` is momentary:** `--on any` then waits in the queue rather than failing at once.
- **Worker text reaches the requester:** cleaned and bounded, as before.
- **Dead text:** the checkout-test schema (Rust-included) keeps the now-unused key `refusal.implementation`.
