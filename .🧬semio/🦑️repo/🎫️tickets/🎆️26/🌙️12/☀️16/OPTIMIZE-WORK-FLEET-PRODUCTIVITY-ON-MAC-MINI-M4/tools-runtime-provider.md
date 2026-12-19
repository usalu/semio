# Tools Runtime Provider And Original Source Cut

## 1. `tools` on g1-m10, g1-m13, g1-m17: `@semio-tech/print` missing
- Evidence: the fault names the generation directory `j/07c216e0176dc54f1c7e` (scope `♻️mit-bestand`), not a manifest defect. The manifest, `bun.lock` and the print package are correct; on the dev machine that generation holds 308 member links including print (all 11 local generations hold a link for every member name).
- Evidence: the m13 `dependencies` stage exited 0 and only published `.` and `✏️s`; `♻️mit-bestand` was classified an existing generation and resumed from its receipt (`bindings.json`) without looking at the tree. The `tools` stage then walked it (159 edges) and found no link for print.
- Cause (code): a resumed generation was trusted by receipt alone, so a generation that never got a member's cross-tree workspace link was never re-produced, and re-running `dependencies` (the readiness loop heal) could not repair it. Cause on the machines (why the link is absent there) could not be observed from the replicated records; the stage tree on m13/m17/m10 is not readable from here.
- Fix: `javascriptDependencyMissingMemberProvidersV1` finds members without a usable (non-dangling) link; the producer now treats such a generation like a relocated one (discarded and produced again). The fault is now the declared bilingual refusal `bootstrap.declared-runtime-provider-missing` (still carries the product fault text and JSON, so `readyProviderFaultV1` matches EN and DE).

## 2. `workspace` on g1-m15: `Original source cut required`
- Producer: `requireHeldSourceCutV1` (compiler `🟦️.ts`), reached from `awaitCompilerProductLaneV1` called by `withRepositoryCargoArtifactPlanOnceV1` (`nx build:prototype` of `norm-din4108-rs`).
- Condition: the lane wait ran with `required=true` for every invocation-bound build, but a build of the live workspace itself (no snapshot, `source === root`) has no cut to hold; the wait is skipped when a compiler store is retained, so the fault depended on timing.
- Fix: `sourceCutRequiredV1(workspace, sourceRoot)`: a cut is required only for a managed snapshot beside the workspace; native-build passes `sourceRoot`. The refusal is now declared and bilingual (`compiler.original-source-cut-required`) and explains the cases.
