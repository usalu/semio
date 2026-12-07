# Dependency generation leak on the dependencies image (2026-12-05)

## Symptom
Snapshot lane runs failed with "The dependencies image cannot hold one more generation: 1792 MiB needed, 964 MiB free". `.cache/b/d/m/j` held 15 generations (about 1.5 GiB each) for 6 pointers.

## What pinned the 7+ extra generations (measured with the repo's own readers)
| Generations | State | Pinned by |
| --- | --- | --- |
| `52aeaab1`, `a2aa07de`, `adc0a314` (hub, teaching, semio-tech) | ready, **current in the pointer** | the pointer only: every binding of their receipts names `/Users/ueli/.l/3f08/s/bim-native-finals/...`, a snapshot lane that no longer exists (0 of 17 source links exist) |
| `da63ccc9`, `75a4a7f0`, `6d8da0ff` | ready, retired by the pointer 57 h ago | live `node_modules` links of the checkout (`readBoundDependencyGenerationsV1`); they are what the checkout and the native build run on |
| `0269efd2`, `0b589c94`, `afeae949`, `b31b26cc`, `f1f36937`, `faee0767` | unfinished (no `bindings.json`), 1 to 8 minutes old | nothing live (no hold, no pin, no process): the 600 s pressure grace of the unfinished rule and the "newest unfinished is resumed" reservation; they are failed installs of the lanes `repo`, `repo-2..4`, `main`, `compile-health` |

No lease, `installed.json` or `adopt.json` keeps anything counted as pinned; those files are receipts only.

## Root cause
1. The generation key hashes the absolute `sourceRoot` and the absolute paths of every input (`inspectJavascriptDependencyInputsReadV1`), and the ready receipt (`bindings.json`) binds the absolute links of one root. Every snapshot lane root therefore gets its own 1.5 GiB generation per scope, although lock and toolchain are unchanged.
2. The pointer is per scope, not per root. A lane publishing a scope makes its generation current and retires the checkout's, which stays bound by the checkout links; the next checkout sync flips it back. When the lane is deleted, its generation stays "current" forever (a pointer-current generation is never collected), so every vanished lane leaves one dead 1.5 GiB generation per scope, while the checkout runs on retired, bound ones.
3. Lanes admit builds concurrently (the build lease is per workspace) against a budget of two building generations, so a burst of lanes overcommits the image and leaves unfinished 1.5 GiB trees behind.

## Fix done (goal 2: pin accounting)
- `♻️collection/🟦️.ts`: `readDeadDependencyGenerationsV1` finds ready generations whose bindings all point at links that no longer exist while a live, bound generation of the same scope exists; `repointDeadDependencyGenerationsV1` moves the pointer of such a scope to that live generation (same as the next sync would, bytes kept, dead one lands in `retired`). The planner treats dead generations as not current, not retained and immediately due; the collector repoints before removing and keeps any generation a pointer still names. A generation with an unreadable receipt, a link whose absence is not certain, or no live sibling is never dead. Process-table and pin-lease checks still apply.
- `💾️storage/🟦️.ts`: the admission collector (`collectJavascriptDependencyGenerationsV1`) repoints dead generations first, so the "cannot hold one more generation" path also frees them (they fall out of `current` and are due under pressure).
- Tests: `♻️collection/🧪️tests/🟦️.ts` (3 new tests) with the language-agnostic fixture `💀️dead-roots.json` (6 rows) checked against the Python oracle `🐍️dead-roots.py`; `bun test` of the collection file 23 pass, concurrent file 20 pass.

## Not done (goal 1: lane reuses the checkout generation)
A root-independent key is not a local change: the ready receipt binds one root's absolute links and `Existing current Store ready semantics changed` is thrown when a ready receipt differs from the expected one, so sharing a generation across roots needs a multi-root receipt (per-consumer link records separate from the content receipt), a per-consumer bound registry for the collector, and verification that tolerates other consumers' links. Until then, lanes should not share the scope pointer without the dead-generation rule above, and the admission should serialize generation builds per store (budget: 2 building generations). Both are follow-ups; nothing was changed in the key or receipt formats.

## Reclaim (supported collector, `repo cache gc --area=dependencies`)
- Free space in `.cache/b/d/m` before: 965 MiB (`df`, 97 %). 
- Run 1: 4 unfinished generations retired (aged past the 600 s pressure grace), free 11.0 GiB.
- Run 2: 3 dead generations (`52aeaab1`, `a2aa07de`, `adc0a314`) retired and the hub, teaching and semio-tech pointers moved to `da63ccc9`, `75a4a7f0`, `6d8da0ff` (what the checkout links to): free 12.6 GiB (58 % used, 8 generations left; two young unfinished ones, `0269efd2` and `b31b26cc`, go on their own). Net 11.6 GiB free more than at the start. No current or checkout-bound generation was removed.
