# Splitting `semio-s-artifact-draw-drawing-editor-tests` (a9ff, 26 December)

Script `🧩️prepared-copies/split-editor-tests.py` (`check`, `names`, `apply`). `check` passes; nothing applied, nothing compiled.

| crate | holds | tests |
|---|---|---|
| `…-editor-archive-tests` | archive-load and check-in laws with fixtures | 13 |
| `…-editor-gesture-tests` | gesture and utility laws (fill laws) | 33 |
| `…-editor-command-tests` | command and image import laws, history edit sweeps | 13 + the sweeps of the law macro |
| `…-editor-surface-tests` | canvas, panel (window) and window-config laws | 29 |

88 named tests before, 88 after (static count per law file; the script fails if a name is lost). Module paths are unchanged, so test names are too. After the run, compare with the real lists (`--list`), which also covers the macro's tests.

The crates are new ones and are named by what they hold; the name `…-editor-tests` ends. **Their true size is not measured.** The gate asks for the largest peak ever recorded under a crate name, so these names start without one; a1a6fa0ee0903358a compiles `…-editor-archive-tests` first, alone, watching memory, and what is measured then counts.

Writes: 4 new mount files, 3 new crates and the renamed one, `🔒️dependencies.json`, the `rust-package-commands` test (window-config runs in the surface crate), members and lock entries of the drawing workspace (entries copied from the existing crate: same dependencies; verify with the offline lock), the native package list and its fixture (52 → 55), `📋️build-owners.json` (`…-tests-3` is missing there already). Removes `🔬️unit/🦀️.rs`, which would be orphaned.

## Shared helpers
No support crate yet. Prelude and harness stay one source, mounted by `#[path]` as `…-tests-2`/`-3` already do; they are compiled once per crate. A support crate needs their `pub(super)` items opened up, which I did not risk without a compiler.

## What drives the memory: not measured
- Not the number of tests (88) and, as far as the sources show, not `include_bytes` (five fixtures, the largest 209 KB).
- Likely: the mounted app (`VcsArtifactApp<EditorApp<DrawingPlayApp>>`) and the framework code generic over it, instantiated in the test crate, and the three large generic laws of `history_edit_acceptance_law!`.
- Consequence: each of the four crates still instantiates the app, so a part is not a quarter. Measure `…-editor-archive-tests` (archive-load alone) first. If it stays near 8 GB, the cure is non-generic helpers (`drawing_app`, dispatch, settle, close) in a support library so the instantiation happens once; the command crate isolates the sweeps.

## State at 22:13
The split was applied at 22:12 in its first form (`…-editor-tests`, `-4`, `-5`, `-6`; not by me). The content names above are on disk as `🧩️prepared-copies/rename-editor-tests.py` (`check` clean, not applied): run it before compiling any of the four. It also moves the `rust-package-commands` window-config run to the surface crate (it now points at a crate without those tests and would run none) and adds the three new manifests to `🔒️dependencies.json`. `split-editor-tests.py` is spent.

## Measured (a1a6fa0ee0903358a)
`…-editor-archive-tests` (13 tests, debug=0) compiles clean; rustc peak 6,535 MB. Splitting by laws alone does not shrink the peak enough: the generic instantiation of the mounted app drives it. Next step: non-generic helpers in one support library.

## The lasting cure: one test-support crate (prepared, not applied)
Script `🧩️prepared-copies/apply-editor-test-support.py` (`check` passes; `apply` writes). Apply only after the night order; never compiled.

### What the test crates instantiate today (read from the sources)
- The app type `VcsArtifactApp<EditorApp<DrawingPlayApp>>`: `new_app_with_registry::<EditorApp<_>>` and, behind `PluginApp`, everything the test touches of it: publication, maintenance, archive load and hydration, retained jobs, close.
- `dispatch_original_fixture_command<A, M>`, `settle_registered_typed_operation<P>`, `dispatch_fixture_action<P>`, `settle_framework_reserved_admission<A, M>`, `admit_document_archive_load<P>`, `take_fixture_result_page<P>`, `close_registered_fixture_app<P>`, `settle_history_verb<A, M>`.
- The three generic sweeps of `history_edit_acceptance_law!` (command crate only).
- In every test: the async state machines that embed all of the above.

### What the script does
- New crate `semio-s-artifact-draw-drawing-editor-test-support` at `✏️editor/🧰️test-support`, the house way (store has `🧰️test-support`; features stay `testkit`). No `#[doc(hidden)]`: the crate is test-only.
- The prelude's `context` module moves there (no copy; the prelude re-exports it), so all six editor test crates link one mounted fixture.
- Non-generic drivers as inherent methods on `DrawingAppFixture`, boxed futures: dispatch, settle, action, admitted, renew, publish, maintain, admit/poll/acknowledge archive, result page, completion, diagnostic, close, snapshot, snapshot_ref, document_pack, bind_instance_id. Inherent methods win over `Deref`, so existing `app.snapshot()` calls stop instantiating without being edited.
- The archive-load laws are rewritten onto the drivers (mechanical; the script fails if a generic call is left). This is the pilot.

### Visibility
Nothing is widened for the pilot: the context, `DrawingApp` and the fixture are already `pub`. Moving the harness (next step) needs its `pub(super)` functions `pub`.

### What it does not promise
The support crate itself instantiates the whole app, so it probably costs about what the archive crate costs now (6.5 GB, unmeasured for this crate), once instead of in every test crate. The test crates should become small; gesture, command and surface still call generics through harness and laws until those are moved the same way. Lowering the one remaining peak needs `dyn` boundaries in the framework.

### Measure, later (heavy runs, not tonight)
`cargo llvm-lines -p <crate> --lib --tests` before and after, or nightly `-Zprint-mono-items=eager`, through the repo's cargo tool.

### For glTF and others
Same pattern: one `🧰️test-support` crate per editor that owns the mounted fixture and exports non-generic drivers; test crates never name the framework's generic test functions.

`…-editor-gesture-tests` (debug=0): rustc peak **2,382 MB** (a1a6fa0ee0903358a); the archive crate 6,535 MB. So the gesture part was split off cheaply, and my guess of about 6 GB for it was wrong. The mounted app alone does not explain the archive crate's peak; what does is not measured (to compare: its thirteen long async laws against the gesture laws).

## One target per editor test crate (27 December, 07:06)
In the draw package project (`📦️packages/🦀️rust/📋️project.json` + `📜️script.ts`), run with `--source=snapshot` so that another machine's half-arrived change does not break the build (`--snapshot=last` retries):

    repo run @semio-tech/draw-drawing-rs:test-gesture --source=snapshot [level] [test name filter] [nextest flags]

`test-archive`, `test-gesture`, `test-command`, `test-surface`, `test-editor-2`, `test-editor-3`, `test-commands`, `test-interaction`, `test-session`. Same arguments as `:test`; no `graph-generate` and no `native-coverage` before them. Not yet run once.
