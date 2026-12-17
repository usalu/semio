# Acceptance preflight: refuse the impossible before the long build

## Why
Four of six failures (missing fonts artifact, ELANEGROWTH twice, host-capacity refusal) were predictable in under a minute and surfaced after 2-7 h (`progress-and-speed-2026-12-15.md`, "Clean Long-Term Speed Solutions" item 1; `lane-growth-eviction.md`; `hub-cad-fonts.md`).

## Design (schema-first)
Module `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛫️plan-preflight/` (called P below).
- `P/🧬️schema/🔣️.json`: the authored contract. `Resources` (optional `resources` key of a project.json target: `lanes` [workspace, crates, purpose], `requires` [paths], `produces` [paths], `hostMegabytes`), `Input`, `Verdict`, `Case`, `ClosureCase` and the bilingual texts (lane, artifact, host, summary, refused).
- `P/🟦️.ts` (pure core): `planPlanPreflightV1(input, {reclaim?, signal?})`. Per distinct lane (image + affinity) it reuses `planLaneGrowthV1` (the growth admission's own rule: learned settled/peak, margin, floor, peer reservations, dropped incremental state). A short lane fits when `shortfall <= derivedBytes + idleBytes`, else it is refused. Artifacts: refused when `present` is false and no task other than itself that runs earlier (its `dependsOn` closure; any other plan task when the closure is unresolved) produces the path. Host: refused when a task's `hostMegabytes` exceeds the machine budget. Verdict lists refusals in task order (host, artifact, lane). `describePreflightV1` renders en/de; `PlanPreflightRefusedV1` (`EPREFLIGHT`) carries the verdict.
- `P/🟦️closure.ts`: resolves the `dependsOn` closure (`^t`, `p:t`, `t`, object entries with `target`/`projects`/`dependencies`) over the graph edges, no file system; a pattern marks the closure unknown (never an empty one).
- `P/🟦️gather.ts`: `gatherPreflightInputV1` reads only ledgers and one `statfs`: the forecast ledger (`readForecastV1`, learned settled/peak per lane affinity), recorded lane size files, the host reservation ledger, `existsSync` of required artifacts, the host-capacity policy's holdable memory. `runPlanPreflightV1` prints one summary line (silent when the plan declares nothing) or throws the bilingual refusal. An image that cannot be measured is left out and never refused.
- Derived-area reclaim as dry-run: `derivedReclaimPortV1(root,{dryRun:true})` runs `repo cache gc --area=<evict areas> --reclaim=<shortfall> --json --dry-run` (the same planner as the real admission, `planCachePressureV1`), asked once per image with the largest shortfall and only when a lane is short. Idle lanes count as an upper bound (all recorded lane sizes not of a planned affinity), so the preflight only refuses what no reclaim could ever fix ("structural impossibility").
- Cheap: no tree walk in the normal path; cancellable (`signal` is the run's phase signal, checked between steps and passed to the dry-run child).

## Hook
`🏗️build/🔧️tools/🧶️nx/🔌️backend/🟦️.ts` `execute`: right after `selectBuildTasksV1` produced `request.tasks` (and `ensureBuildScopesV1`), inside profile phase `plan.preflight`, before `withStoreReceiptsV1`/nx starts any task.

## Declaring needs
A target opts in with `"resources"` in project.json, e.g. the Hub CAD acceptance:
`"resources":{"requires":[".cache/b/p/m/infinite/release/fonts/.semio-artifact.json"],"lanes":[{"workspace":"...","crates":[...]}],"hostMegabytes":N}` and the producer `semio-os-infinite:fonts` `"resources":{"produces":[<same path>]}`.
Not yet written into any project.json: a project.json edit invalidates the sealed selection/graph of the live build, and I did not verify that the nx inference passes an unknown target key through (`neutralBuildTargetV1` keeps unknown keys; nx itself is untested here). Follow-up: add the declarations after the live build, then run one `repo run` to confirm the key reaches `graph.projects[*].targets[*].resources`.

## Tests (bun, JSON corpus, independent Python oracle)
`P/🧪️tests/🔣️.json` (19 verdict cases, 4 closure cases), `P/🧪️tests/🐍️.py`, `P/🧪️tests/🟦️.test.ts`: 8 pass. Required cases covered: fits; lane short but derived reclaim covers it (also derived + idle); lane short beyond reclaim -> refusal with numbers; artifact missing and not produced -> refusal; artifact produced by earlier task -> ok (plus producer not earlier, unresolved closure, self-production, host refusal, shared lane, unmeasured image, multi-refusal order). Also: lazy dry-run (once per image, largest shortfall, never when fitting), cancellation, bilingual texts, gather end-to-end with real forecast ledger and fake ports, `--dry-run` argument of the derived port, source-order law of the hook.
Regression: `unit-cache/🧪️tests/📈️lane-growth/🟦️.ts` 16 pass.

## Changed files
- new: `P/🧬️schema/🔣️.json`, `P/🟦️.ts`, `P/🟦️closure.ts`, `P/🟦️gather.ts`, `P/🧪️tests/{🔣️.json,🐍️.py,🟦️.test.ts}`
- edited: `🏗️build/🔧️tools/🧶️nx/🔌️backend/🟦️.ts` (hook), `⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🔮️growth/♻️derived/🟦️.ts` (`dryRun` option)

## Not done
No repo command, no promotion, no real `repo run` (host saturated); the hook and the real `repo cache gc --dry-run --json` plan shape are verified by source reading and a stubbed run only. The hook module is part of a captured command kernel; a promotion is needed before `repo run` uses it.
