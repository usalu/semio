# Scoped release acceptance (`--scope=norm`)

Patch: `release-scope.patch` (not applied; `git apply --check` passes, 23 December about 06:25). Nothing was compiled. **Apply directly before the release build, between runs, on the coordinator's word.**

## What it does

- The full acceptance is unchanged: same target `accept-release-norms`, same 46 prerequisites, all components, whole-catalog refusal.
- New target `accept-release-norm-scope` (`accept-release-norms --scope=norm`): the full target's prerequisites minus the 28 component passes, the Puzzle engine and the graph bundle. The driver compiles the five components itself.
- Derivation: scope name -> route table of the browser suite (`📦️release-jobs/🔭️scope/🔣️.json` names only the table) -> one Play pane per route -> component closure from the Cargo sources (no descriptor needed). Result today: 15 routes, `norm`, `norm-energy`, `norm-eurocode`, `norm-eurocode-materials`, `norm-eurocode-structural`, **70 of 75** component descriptors unchecked.
- Gate inside the scope: a withheld descriptor of a scoped component fails; the published modules must be exactly the scoped components; generated catalog equals the render of the committed descriptors (stale ones excluded, not refused).
- The result says so: `SCOPED acceptance "norm", NOT a full release ... 70 component descriptors were not checked`, in English and German, at the start and at the end.

## Page publication with a limited scope (settled by reading)

- The pages are written to the same release cohort slot of the products cache, with a `scope` record (name, components, unchecked count) in `🔣️cohort.json`. It replaces whatever full cohort was there.
- Every reader refuses a scoped cohort unless it names that scope. So `verify`, `export` (CDN folder) and the standalone live route test refuse it. **A scoped acceptance cannot feed hosting.** Hosting a Norm-only site would need its own decision; it is not in the patch.
- The bundle is built by the acceptance itself with `SEMIO_TECH_PLAY_SCOPE` set to the 15 derived panes (engine set without Puzzle). The graph bundle cannot be used: it gets no scope and fails on a catalog without the other plugins.
- A release acceptance, full or scoped, now refuses an ambient `SEMIO_TECH_PLAY_SCOPE`.

## Found on the way

1. Already in HEAD: the acceptance promises to verify "exactly the cohort this build published", but the publication returns no digest and the reader takes none, so nothing is compared. The patch completes this (publication returns the digest of the cohort marker, the reader checks it).
2. `release-redescribe.ts` step 1 was wrong: `repo run ... describe` is refused (`Unexpected build argument before --`). The words go after `--` (read from the run parser, `🏃️run-many/🦀️.rs`; the corrected form was not run against the graph). For a named selection the script now skips the whole-catalog channel gate, which stays red while any other pair is stale.
3. The cached targets `bundle` and `test` read `SEMIO_TECH_PLAY_SCOPE` without listing it as an input, so different scopes shared a key. The patch adds `{env: SEMIO_TECH_PLAY_SCOPE}` to both. The other readers (serve and e2e targets) are not cached; `prepare-prototype` and `activate-prototype` do not read it.

## Tests

| Check | Result |
| --- | --- |
| Scope test (`🟦️.ts`): derivation cases, scoped cohort refused, scoped target, one Nx cache key per scope for `bundle` and `test` | 15 pass, patched copy |
| Key test against the unpatched `project.json` | both fail (1 key for 3 scopes), so it discriminates |
| Keys | from Nx 23.2.0's own native hasher on a one-task graph carrying the target's declared env inputs; no repository graph planning |
| Independent Python check of the corpus | agrees |
| Publication tests, live files, unpatched | 4 pass, 1 fail |
| Publication tests, patched files served over the live paths | 4 pass, 1 fail, same failure |
| Publication tests, patched, plus a complete plugin catalog in memory | **5 pass** |
| Release job graph model, unpatched and patched `project.json` | same result both times: `disagrees: font-assets cache; font-assets outputs` (already red in the live tree, not from this patch) |
| Transpile of the changed TypeScript | ok |
| Type check | **not done** (`tsc` ran out of its 900 MB heap) |
| Graph accepts the new target; scoped run end to end; app bundle with only five plugins | **not tested** (graph planning and a build) |

Why two publication tests had not loaded: my scratch copy held only the changed files, so their imports (`framework-os-dev/activation`, `🧩️runtime/📦️assets`) did not resolve. Run on the live paths they load. The remaining failure, "neutral browser production paths ...", is `Unknown runtime component cad`: the generated catalog holds no plugin because 75 descriptors are stale. It stays red after a scoped release too, because it asks for every pane.

## Units and build pause

TypeScript, JSON and Python under `🏢️semio-tech/🎡️play` only. No Rust unit, no Norm crate: **not group B**, no pause needed (a78 informed; not in `build-pause.ts`). `📋️project.json` changes, so apply between runs.

## Disk

Freed in this order (coordinator): `~/typecheck-a` (4.0 GiB) after a78's type check, `~/norm-frozen` (4.6 GiB) after the last Norm run, old scratch folders; `p-16c1dec9` stays. **Reckon with about 46 GiB** before the release build. Needed: 40 to 44 GiB with the floor at 22.8 GiB (both floor patches from the pause); with 46 the low point of the peak (17 to 21 GiB) is 25 to 29 GiB, 2 to 6 above the floor.

Order: pause (groups A and B, compact `.cache/b/d`, nothing may start meanwhile) -> Norm runs -> retire `p871e8`, `repo cache gc --idle`, remove `~/norm-frozen` -> read `df` -> apply this patch -> jobs one at a time -> re-describe the five (`release-redescribe.ts`) -> `accept-release-norm-scope`. No graph planning while Norm runs are going.

Below 40 GiB do not start; at 40 it fits only at the low end. When free space reaches the floor, new admissions are refused (what a running compile does then I have not read); finished units stay in the unit store.
