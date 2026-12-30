# 🛟️ Flow extensions against the shared direct-route rule (math, logic, primitive, list, dictionary, text, bim)

Read on 23 December, nothing compiled or run. Patch: `flow-extensions-next/01-shared-direct-rule.patch`, after `3d:170-retained-fallback-rule` and `2d:15-retained-fallback` (it needs `admit_direct`, `direct_route_bytes` and `immediate_operators` from 170). It applies to the live tree with `patch -p1 -F0`.

## Refusals and limits: editor (retained) path against direct path

No extension here has a certified route that refuses an input its direct evaluation accepts. Every retained job runs the same computation as `evaluate` (list `Bulk`, dictionary `Stepped`, math kernels, logic scans, text futures), and `OperatorPlanAdmission::immediate` refuses only a missing grant. So the limits below hold on both paths.

| Extension | Limit (both paths) |
|---|---|
| list | 1,000,000 windowed items; `MAXIMUM_MAPPED_ITEMS` of the engine for generated lists; `list.get` count 1 to 1024 |
| dictionary | nesting depth 60 |
| text | list output 100,000 items; text output 4 MiB; pattern 2,000, program 8,000, nesting 64, groups 32, repeat 1,000; 20 decimals, format depth 8 |
| math | 100,000 items (statistics, domain, random); 10,000 bins; formula 4,096 characters, depth 64 |
| logic | comparison depth 256 |
| primitive | 120,000 months; 3,660,000 days |
| bim | 20,000 nodes, depth 32, 200 grid lines |

## Operators that answered inside the asking turn

`immediate_operator!` uses: math 27, logic 29, primitive 36, list 8, dictionary 7; plus the short-text branch of the text job and the bim `Runner` (every bim operator). All go through the rule with the patch:

| Where | Change |
|---|---|
| `immediate_operator!` (flow authoring) | `admit_direct`: announced in one turn, one call in the next, cancellable between |
| text `⏱️work` | the short-input shortcut (16,384 units) is removed; every input runs as the text job |
| bim `Runner::step_plan` | `admit_direct` |

## Long lists

- Bulk, dictionary, math, logic and text jobs already yield between slices (1,024 items; 4,096 text units).
- The remaining single-call list operators do bounded work: `list.set` and `list.append` share the persistent ordered map and insert one item; `size`, `first`, `last` read one; `list.get` reads at most 1,024.
- **Open:** a bim operator is one call over the whole model (at most 20,000 nodes). It is announced and can be cancelled before it starts, not while it runs. A stepped bim runner is not written.

### What the stepped bim runner needs

A synchronous `run(&Arguments)` cannot yield, so the model walk itself has to become resumable:

1. The job: the math extension's `Kernel` / `KernelJob` shape (borrowed input per step, writer, receipts, retirement), admitted as `DirectRoute::Stepped`.
2. Decoding the input model in steps with a cursor of ranks (no owned clone of the input, which would have to be retired).
3. `walk` and the loops of the model-walking operators (8 quantity, 7 query, 1 check) as futures that yield every few hundred elements; element and data constructors stay one call.
4. Encoding the outputs in steps before the writer.

It is retirement-bearing code, where a mistake panics at run time, so it should be written where it can be compiled and run.

## Laws

- The patch adds `no_operator_answers_inside_the_turn_that_asked` (`immediate_operators` is empty) to all seven catalogues.
- Direct equals retained: list, logic, math, text and dictionary have retained-job tables over their shared cases, which now also cover the operators that used to be immediate.
- Patch `02-direct-equals-retained.patch` (after 01): the list extension's driver moves to `extensions/🧪️tests/🚚️job-driver` and primitive and bim run every shared case (its setup steps included) on both roads.

## To check when it compiles

Tests that count turns or expect `Immediate` (guest standalone tests, `🕸️wasm` tests). Draw's `direct_operator!` from patch 15 now does the same as the shared macro and can be dropped by its owner.
