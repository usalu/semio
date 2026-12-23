# ⚖️ Whole-graph and step-wise evaluation parity (23 Dec 2026)

Status: **Rust written, never compiled or run. TypeScript side run and green.**

NE = `🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine`, FL = `…/🔨️modules/🌊️flow`.

## Which path is live (read from the code)
| Caller | Path |
|---|---|
| Editor session (`evaluate`, `flowEvalTick`) | `FlowEvaluationCommandWork` → `FlowEvaluationWork` → `BudgetedEvalState` (step-wise) |
| Run output (`flowRunOutput`) | evaluates nothing; reads `session.eval_json()`, which the step-wise path publishes |
| Headless (`FlowHost::evaluate`, `evaluate_cold_step`, `tick_cold`, `evaluate_function`) | `Evaluator::walk` (whole graph, `collect_neuron_input`), also behind the name `evaluate_channels_budgeted` |

So the live editor used the deficient path while headless runs and most tests used the other one.

## Findings
| Claim | Verdict |
|---|---|
| Variadic inputs not grouped into their slot | **confirmed**, fixed |
| Channel defaults not injected | **confirmed**, fixed |
| `Immediate` plan refused | **refuted now**: phase 15 already runs it through `Registry::dispatch` in one step (was true before the functions work) |
| Input validation (cardinality, list shape) | missing for job and extension operators, fixed |
| Unknown kind, no implementation | different node messages (`ValueError` text), fixed in `dispatch_job` |
| Boundary nodes (`input`, `output`) | walk let recorded literals and `$` keys override wires; step-wise did not. Both now follow wire > literal |
| Params versus wires, dictionary wires, absent channel, refused sources, parked waves, cluster and call bodies | same by reading; covered by the shared cases |

## One law
`NE/🧱️model/🧮️evaluator` now holds `variadic_port_id`, `declared_operator_info`, `missing_default` and the resumable `InputValidation` (one channel or list item per event). `validate_neuron_inputs` and `validate_channel_value` run the same cursor to completion.

Step-wise order per node: wires (variadic into a separate slot dictionary) → slot entry → defaults, one entry each → validation, 32 events per step → inputs recorded → params. New phases 35–39 quote their copy and capacity bytes in `next_step_demands`; the slot dictionary is an `EvalOwners` field, so close retires it.

## Still different (speed, not results)
- Step-wise looks `NeuralCache` up only for extension requests; local operators are shared from the previous run instead (see below) and errors are never shared. The walk caches both.

## Tests
`NE/⏱️evaluation/🧪️tests/⚖️input-law/`: 27 shared cases, `🟦️.ts` (independent reading, Graphlib and Ajv), `🦀️.rs` (module `input_law` of `semio-os-kernel-neural-engine`: walk and step-wise at copy 1 and 65536, with declared and registry metadata, equal channels and equal extension requests).

Run: `sh ts-tests.sh input-law <three files>` → input-law 27 pass, functions 44 pass, budgeted corpus 1 pass. The functions oracle's boundary rule was updated to wire > literal.

## Not proven
- Nothing in Rust: compile errors are possible; the parity test, `function_laws` and the budgeted allocator law have not run.
- Allocations of `Immediate` dispatch, default text clones beyond the string bytes and validation messages are not all in the progress receipts.

## Incremental step-wise evaluation

### Trace
`evaluate` / `flowEvalTick` → `FlowOriginalIntake::receive_evaluation_work` → `FlowEvalSession::evaluation_work_with_registry` → `FlowEvaluationWork` → `BudgetedEvalState`. Before: the previous channels arrived but were never read, the previous snapshot was not passed and `dirty` was empty, so every local operator ran on every tick. Now all three `FlowEvaluationWork` creators (both session functions and `FlowHost::evaluate_step`) add `.with_baseline(previous_snapshot)`, under the same registry generation condition as the channels.

### Rule
A top-level node shares its previous output (alias, no copy) when all hold: not named in `dirty`; same id and kind in the previous tree; previous output is not a failure; wired and default inputs, recorded parameters and the ports its wires fill equal the previous ones; a function node additionally has an equal definition (see `precompile-review-evaluation.md`). Everything else is evaluated.

- `dirty` now means "forced"; the live path passes it empty. `compute_dirty_set` is not used here: its downstream closure would prevent the equal-output cut-off.
- Cut-off needs no extra mechanism: an equal re-evaluated output gives downstream nodes an equal input.
- Undo, held, released and peer rows change inputs by content, so exactly the affected nodes run. Artifact reads carry `revision` and `content` as parameters; no operator declares time or external state.
- Errors and unanswered extension requests are never shared (no successful previous output).
- Held values: the local path inserts nothing into `NeuralCache`. The session's last-run baseline does hold a held run; sharing from it is by exact content. Releasing therefore re-evaluates the held node and what differs downstream; it is not free.
- Comparison is resumable (`DictionaryEquality`, `DefinitionEquality`, model `♻️reuse`), fixed-size cursors, at most the granted bytes per step; entries both runs share are skipped. Cancellation and close are unchanged: the cursors own nothing, the previous tree is a retained lease in the state's owners. `evaluated_neurons()` exposes the count.

### Limits
- Inside a re-entered function body every node runs (no per-body baseline). An unchanged function node is shared as a whole.
- A function whose body calls another function by name is always re-entered; dictionaries nested beyond 32 and definitions beyond 8 levels count as changed.
- The whole-graph walk (headless) is unchanged.
- Each tick still assembles every node's input and compares it; only operator work is saved.

### Cases
`⏱️evaluation/🧪️tests/♻️reuse` (fixture, Rust test, Graphlib oracle): 11 cases with evaluated counts per run, each compared with a cold run. Oracle: 11 pass; input-law: 27 pass. No Rust was compiled or run, so the Rust counts and the new phases 40–44 are unproven.

## Review doubts 1 and 2 (`precompile-review-calls-errors.md`)

### 1. Values inside an open level: confirmed, solved by recording the live evaluation
The level walk left every local inner node without a row on the step-wise path. The interim re-run (computed twice, blocking, not cancellable) is removed.

Design:
- `LevelRecorder` (`⏱️evaluation/🪜️levels`): the open path (`LevelPick` per step), the number of instances asked, and `LevelRecord`s keyed by level path and instance, each a shared lease of the body run's channels (rows are its neurons). Nothing is copied.
- Step-wise (`observing`, phases 80–83) and walk (`Evaluator::observing`) keep the channels of a body run only when its path and instance are open and asked. Demands, cancellation and close follow the phase machine.
- A call above an open level with nothing recorded runs again; its recorded inner nodes are the baseline, so only unrecorded nodes dispatch. Everything else is shared. A covered level is shared with its records.
- Session (`cluster-levels`): a request prunes records that no longer belong to it; closing releases all. An unrecorded level owes one normal evaluation (progress and cancellation as any other). Records from a run that did not converge are shown, not reused.

UI: React dropped the row flag `provisional` for inner nodes; `clusterLevel` now puts the inner ids in `capabilitiesJson.evaluation.provisional` (16 pass). The native renderer has no inside-cluster view, so it draws no inner rows and no mark for them.

Proof by counts (`⏱️evaluation/🧪️tests/🔭️levels`, TS 2 pass, Rust written, not run): 1,000-node cluster: 1,003 dispatches without a level, exactly 1,000 on opening, 0 while open and on close; nested `c/d`: opening `d` dispatches its 5 only; every Rust turn asserts `progress.fits(grant)`.

Limits:
- Row JSON of an open level is built when the scene is rendered, outside any grant (as the scene's other projections); only the evaluation is grant-bounded.
- Rows appear when the evaluation publishes, not per inner node while it runs; `done`/`total` count instances.
- `more` is always false: a repeat's records name all rounds that ran.
- A level whose call never runs (no items, refused input) is retried by each evaluation while open.
- Levels open on inline and named functions reached by node id.

### 2. Deep recursive faults: confirmed
Each recursion level wrapped the fault two or three times, past the 256 path entries of the retained hash cursor. `caused` now goes through `bounded_fault` (first 4 and last 4 levels around one `omitted` level with a count, worded in English and German) and every failure message through `bounded_message` (first and last 240 bytes). Both evaluators share this code.

Cases: `⏱️evaluation/🧪️tests/🪜️fault-path` (11 pass), error words (7 pass), functions oracle (52 pass) including `each-recursion-hits-limit` (failing self-recursive `each` at depth 256, message and fault chain) for walk, step-wise and TS; the TS oracle checks the message, not the fault chain. Rust tests written, not run, so the step-wise grant at that depth is unproven.
