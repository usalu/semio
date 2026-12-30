# 🧊️ Generation3d session, 2026-12-22

## Verdict so far

- No 3D Rust verdict. No browser journey has run (no server origin received from the parent).
- TypeScript self-test modules without a test-file runner rule: 17 of 17 pass after the semantic-wire law was narrowed (see below).
- The 56 runner-owned TypeScript and fixture test files: 56 passed, 0 failed, 0 skipped (`repo test-file`, run `20261222T021404700Z-29940-engugy`, 501 s).
- The three `.feature` cases (example-geometry, io, mutate) were not run: their Rust adapters need a Cargo build.

## TypeScript modules without a runner rule

These are called by `📦️packages/🦀️rust/📜️script.ts` or are exported laws that `repo test-file` refuses ("No rule ... gives ... a runner"). Run with:

```bash
repo "./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/generation3d-owned-laws.ts"
```

Passing: flow-eval-tick, flow-eval-resolve budget, set-widget-input (405), edit-mesh-selection (86), add-widget (597), navigate-graph (47), snapshot-fixture-asset (5), terminology (4195), mode-panels, tick-addressing, interaction-scope, preview-window transient, example geometry, io authority (18), status-contract, gesture-rearm.

## Semantic-wire law: the law was stale, not the code

History (read-only git):

| Commit | Date | Cargo manifests in generation3d | Schema tree |
|---|---|---|---|
| `0c3e78944afc` | 2026-10-14 | 2 | law tightened; no value derives, representation impls in `🚪️io/📝️text/🔣️value`, `list_delta!` in `native` mode |
| `b84bf526c7ba` | 2026-10-16 | 89 | family split into crates; io text crate still implements `ToValue` for geometry crate types (orphan-rule violation) and `GeometryDependency` has no `ToValue` for `InferredField::Dependency: ToValue` |
| `7b2365ac08c4` | 2026-10-25 | 91 | value derives back on the types (28 files), `values_only` |
| `ccac6866cc11` | 2026-11-01 | 90 | geometry impls back beside the type |

The split came after the law and makes its derive ban impossible: a foreign trait can only be implemented in the type's crate, and `InferredField::Dependency: ToValue` and the mutation derives require the traits. Generation2d has no equivalent law and derives the values in its schema (28 files).

Narrowed in `🧬️semantic-wire/🟦️.ts`, each rule now with refused and admitted sample sources:

- representation crossing: `.to_value()` and friends are still refused, except inside `ToValue`/`FromValue` trait impls;
- hidden list codec: refused is `list_delta!` without `values_only`/`native` (that spelling adds the DSL record codec); before, `values_only` itself was refused;
- canonical tree: hand-written `ArtifactCanonicalJsonTree` impls and `fn canonical_tree_*` are refused; consuming `&dyn ArtifactCanonicalJsonTree` (original-field dependency digest) is admitted;
- admission: `export function parse*` refused, except identifier grammars `parse*Id` (`🔌️graph-ports/🟦️.ts`);
- removed: the `ToValue`/`FromValue`/`CanonicalJsonTree` derive ban.

Unchanged: wire cases, twin parsers, gumball helper, replay check, reexport check. After the change: 17 of 17 modules pass and `repo typecheck --no-importers` on the law passes (run `20261222T024452937Z-9598-hpah0q`).

No Rust changed, so there are no crates to compile for this and nothing that feeds the running component build.

## Fleet Rust attempts (preview-eval unit test)

All refused, none executed:

| Run | Target | Refusal |
|---|---|---|
| `20261222T021439862Z-32130-ei19d8` | any | no eligible worker (pinned g1-m17, absent) |
| `20261222T021456927Z-33134-2pentq` | g1-m20 (TypeScript batch) | worker checkout unavailable: working |
| `20261222T021505771Z-33770-8iek95` | g1-m01 | scheduler has no registration |
| `20261222T021524694Z-34852-vw2wq9` | any, darwin-arm64 | no eligible worker (pinned g1-m17, absent) |

Blocker `g1-m02-287` reported.

## Static journey check

Read against source, not executed. Found consistent: the terminology keys the matrix uses (`status_*`, `value_field`, `preview_canvas`), the Box Fillet and Mesh Workbench example labels, graph row counts (5 and 7), the Inset slider (0.1, step 0.01), the `STL Mesh`/`STL-Netz` format labels, and the `mod+shift+e` editor keybinding (`🦀️.rs:465`). No defect found, no source changed.

Not checked statically: shell-owned ids (`playground.navbar.*`, `framework.panel.*`), the export dialog, and everything that depends on the Wasm guest at run time.

## Shell-owned journey ids (static, not executed)

Checked by a read-only helper; the role claim and the export items re-read here.

- Defect fixed: the `inspection` row asked for `role: "tab"` / `selected`. Panel tabs get `role="tab"` only when nested under a parent (`🧭️PanelTabBar/🟦️.tsx:434,587`); artifact, inspection and history are top-level dock leaves (`🧱️dock-model-and-persistence/🟦️.ts`), so they are `aria-pressed` buttons. The row now uses `button` / `pressed`.
- Match in source: `playground.navbar.fixture`, role switch ids with `aria-pressed`, `framework.panel.*` ids, the `ui.*` catalogue keys, `mod+shift+e` (editor `🦀️.rs:465`), the `format` argument labelled "Format" and the `STL Mesh`/`STL-Netz` options.
- Undetermined until a browser runs: rendered DOM of the intro skip button, undo/redo buttons, the export dialog and its Execute button.

## 2026-12-22, engine batch: verdicts so far

- Journey suite law and 3D workflow tests, run `20261222T155118678Z-37502-ud8kea`: workflow 7 pass, 0 fail; suite law 30 pass, 1 fail. The failure is `generation2d journey suite > every journey file declares exactly its own journey` (2D session's area). All generation3d laws pass. No journey ran in a browser.
- Fixed on the way: a spelled `fill` text in the `build` row (now two key presses, 24 steps at 2500 ms, likely too tight for a browser run), widget id pattern, asset folder lookup.
- Rust: `geometry-solids` and `mesh-engine` libraries compile (parent's run `cargo-27660.log`); tests are job `165114-37248`; the brep and 3D mesh crates are job `165127-37999`. No verdict for them yet. Flow brep extension and generation3d cannot compile until the flow engine files arrive from the other machine.
- Fix details per area: `generation3d-fix-*.md`, `generation3d-review-*.md`, `generation3d-merge.md`, `generation3d-integration-brief.md`, gap list `generation3d-engine-gaps.md`.

- Journey suite law (31 pass, 0 fail) and 3D workflow tests (8 pass, 0 fail), run `20261222T193215375Z-96118-j5xptq`, after the journey splits. 3 of 4505 files it used changed on the live tree during the run. No journey ran in a browser.

## 2026-12-23 evening, gen3d session

- Read-check of the 25 `3d:3xx/4xx` patches: no compile fault left that was found; nothing compiled. Fixed: `300` (viewer export job id), `303` (journey row over 60 s), `401`/`402` (test compile faults), `412` (law manifest entries). Stack B dry run passes (38 patches, after 21:05).
- TypeScript laws `generation3d-owned-laws.ts`: 17 of 17 modules pass.
- `repo test-file` run `20261223T193946850Z-34955-t52eie` (59 files), stopped by request after about 40 (build needs the memory): 37 pass, 3 fail. `📚️roster` and `👁️show-modes`: fixed by queued `414` (live lines overwritten). `📐️tessellation-request`: stale source path (builder moved to the shared flow preview); test fixed, **not rerun**. About 19 files not run.
- From now on local tests only through `one-local-run.py` (paused at the time of writing).
- Product gaps: `generation3d-production-gaps.md` (read only). Patches `420` (per-node preview visibility) and `421` (STEP in import/export dialogs) in work.
- Stack E (`generation3d-next/apply-e.sh`, shared with kernel3d and gen2d): 420 preview off, 421 STEP import law, 422 inspector outputs, 423 retained wire guard for 3D, 424 frame all/selection, 430-436 byte-file transfer and hub admission (being reworked onto the other machine's `byte-reference` module), 425+ 3MF (in work). None compiled.
- 21:37 another machine's batch landed in generation3d import/export; `3d:300` rejects, stack B being merged with it (parent told not to capture B until it passes).
- 21:50 content refs: client upload/fetch dropped (the other machine writes it); ours are `430` (hub refuses until byte trees complete) and `431` (announce/status/file frames). `440`-`444` file ingest written. `432/433/435/436` held. Note left in `REMODEL-PLUGIN-END-TO-END`.
- Subagents for `450` (bypass/disable UI) and `425/426` (3MF) hit the API usage limit once; resumed.
- 21:55 stack B merged with the other machine's import/export batch (`415-one-format-list`, `300.md`); reported. Still rejecting B `--check`: `2d:18` and `flow:20` (live changes by others). Live tree misses three leaf files of that batch (`freeze-without-missing-leaves.py` for a frozen copy). Stack E: `420`, `440`, `442` in rebase; `426` with the 3MF job.

## 22:15 stop point (on the parent's instruction)
- Written, uncompiled, listed in `generation3d-next/apply-e.sh`: `420`-`424`, `425`/`426` (3MF), `430`/`431` (hub), `440`-`444` (ingest), `450` (bypass/disable UI).
- Dry run of B-E: only `2d:18`, `b4`, `b5`, `b6` and `flow:20` reject (live changes by others).
- Not done, held until stack B is compiled and landed: content-reference step 6, gaps 6, 7, 10, the second merge with g1-m21's dxf/step rows.
- Open: 18 test files and the fixed tessellation test wait in `one-local-run.py` (`🗑️generated/gen3d/testrun2.log`), not run. No browser journey has run. Nothing in B-E compiled.
- Queued run `20261223T213057692Z-39601-nfvn49` (the 18 remaining files): 15 passed (incl. the fixed `📐️tessellation-request`), 3 failed: `👁️show-modes` and `📚️roster` (fixed by queued `414`), `〰️brep-curve` TS oracle (1 disagreement; reported to kernel3d). 5 files changed on the live tree during the run.
