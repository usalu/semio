# Component emitter reuse audit

The established fresh sealed invocation is `repo --tool=semio run workspace:components --exclude-dependencies --output=stream -- describe procedural --profile prototype --snapshot-sources`. Component arguments also allow `--published-emitter <binary:receipt:index>` for a validated prototype pin, but constructing an unverified pin is not a substitute for the ordinary freshness and custody path. `ensureFreshPinnedDescriptorEmitterV1` checks retained source and Cargo freshness against the selected source root, verifies binary, receipt and index, then retains the pin. A source change in the emitter closure can require rebuilding even if a recent prior build completed.

Emitter prerequisite attempts emit JSON with kind `descriptor-emitter-prerequisite`, and `stage: complete` only after successful ensure. Compiler work is intentionally outside the emitter singleton; final publication is serialized and re-inspects freshness under that lock. Concurrent requests can therefore perform source capture and independent compile work, but may duplicate compiles and remain subject to normal capacity and storage. No guarantee that the earlier pinned cut emitter matches a newer cut.

The repo run owned task is cancellable, but this audit found no atomic stop-after-emitter option. Wait for successful prerequisite completion and publication before stopping an obsolete owned task; do not assume partially staged or in-progress output is reusable. Shared compiler artifacts are managed independently, not deleted by the normal act of choosing another source cut; exact cancellation cleanup of the active run was not established here. Evidence runs `20261220T151526210Z-98826-31wfu3` and `20261220T151548830Z-99238-yznacs`. No build or cancellation was performed.

## Current graph policy and retry

`extractGraphPolicyV1` accepts `--graph-policy=current` before the command delimiter or `SEMIO_BUILD_GRAPH_POLICY=current` (flag wins), and the task planner passes it to selected graph generation (`20261220T160948044Z-75381-xqpuyd`, `20261220T160859863Z-74222-ki3sbc`). The lightweight `graph-current` command kernel applies only to graph/show queries, not `run`; `run` still performs task selection, issued graph pinning and Rust graph preparation. Current means existing sealed generation without fresh discovery, so cannot prove recent manifest/project topology changes are represented. Component `--snapshot-sources` separately captures source, and emitter and Cargo custody checks remain in their normal path; no claim that current policy avoids planning or produces a current graph is warranted. Earlier host evidence showed missing rust graph custody, so availability must be checked.

Outer run `20261220T153009945Z-23033-1hi3um` is recorded cancelled, exit 130 and signal 2, after first E0433 (`20261220T160956877Z-75591-7hf6v8`); the previously retained cut cannot acquire later edits. No active automatic retry or completed new emitter publication was proved by this read.

## Graph implementation authority churn

Run `20261220T163006339Z-4549-qja0b9` reported graph slice exit 75 for a changed closure-content existence observation and retried. `🏗️build/👁️observation/🟨️.mjs:537–545` explicitly classifies a contradiction with module-load authority as not repairable by re-inference in the same process; a new worker capturing stable inputs may clear it, but a memoized owner count is not proof. Only a successful owned plan establishes settlement.

The official `repo components describe` entrypoint is not graph-free: its native release command constructs and executes `repo run workspace:components` (`🎛️commands/🚀️release/🦀️.rs`). The direct release script uses `receiveScriptProcessInvocation`, which requires the original parent envelope and refuses absent it (`🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts:380–390`); no supported graph-free issuer was established. No build or forged invocation was attempted. Evidence `20261220T163828728Z-13875-fkt4e7`, `20261220T163903186Z-14414-a1kttq`.

## Post-emission verification preflight

Normal components describe defaults to model facet and describeMode write; it describes the selected linked Procedural component from the accepted source root and stages a model receipt after Cargo provenance. Its fresh pinned native emitter is separately checked against that selected source root. The actual component scope is the selected Cargo component, its transitive Rust/Cargo inputs and descriptor emitter; this inspection found no independent firmware build or firmware freshness proof. Snapshot targeting can select the held source root, so do not assume checked-in live descriptor changed until the owner reports publication and its selected source/cut is reconciled with the live tree.

The observed old source pair is 🌎️hub/🧩️compositions/🌀️procedural/🧩️component/{🔣️.json,🛂️.descriptor.semio}. Existing targeted gate is:

    repo tools exec --light bun -- test ./🌎️hub/🧩️compositions/🌀️procedural/🧪️tests/🔬️viewer-descriptor/🟦️.ts

It uses Ajv and the independent registry semantic pair decoder and checks the 2D viewer routes and preview tool/mode. On the old source it passed pair equivalence but failed the expected missing 2D viewer routes (20261220T171522081Z-81242-qqu0ic), so do not regard that pair as fresh.

A further read-only ticket gate checks all four app roles, 2D preview binding, required 2D/3D routes, strict semantic pairs, the canonical prototype model head and receipt binding to actual Wasm/descriptor bytes:

    repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/descriptor-verify.ts

It currently fails early on the stale viewer command (20261220T171617197Z-82918-fhetxa); the model head at .cache/b/p/m/browser/prototype/component-models/237f425bf9a15f70edc9e1ea/head.json is absent (20261220T171509439Z-80899-stasdh). After successful owner publication, the script reports receipt sourceTreeDigest and provenanceSha256; compare these with the owner run cut and source evidence. This direct observational read is not a leased component-model reader and does not itself establish full provenance freshness or protect against concurrent head replacement. No descriptor, catalog, or native build was changed or launched.

## Lease-order failure retry

Run `20261220T233331438Z-30470-m66kgb` refused after holding compiler CPU while waiting for exclusive `.cache/b/o` image held by parent PID 7274. The normal supported component retry remains `repo --tool=semio run workspace:components --exclude-dependencies --output=stream -- describe procedural --profile prototype --snapshot-sources`; normal compiler reuse is possible, but no guarantee of exact old cut, avoiding the same contention, or local-only placement was established. Snapshot-sources captures an owned source snapshot; it does not select `4c771a7e88cc` by digest. For the ordinary live Original route the selected snapshot supplies compilation sources while the original checkout is the descriptor destination.

The prototype emitter published from `4c771a7e88cc` had binary SHA-256 `3dd583ac9c54395b36f88f8e296a83bd8a3888fffdc92db237cd663ba46bb0ff` and normal successful publication evidence `20261220T220520452Z-86078-qq5x0w`; the accepted artifact pin was recorded `20261220T220747074Z-94000-xaqdus`. A binary hash is not freshness or pin authority: the existing `--published-emitter <binary:receipt:index>` route validates all three and the selected source closure, and must be allowed to refuse a stale pin. Source `component-pass/🟦️.ts:620–625` shows `SEMIO_OFFLOAD=finals` suppresses fleet job slots but does not establish that all final unit offloads are disabled; no unsupported local-only assertion is made. No retry, job or mutation was performed.


## Post-link continuation contingency

The actual component run keeps its lane for the entire driver, not just Cargo: driver-stages/🟦️.ts:308 encloses runNativeBuildDriverV1 and all stages in withRepositoryComponentLaneV1. The native driver acquires build leases at component-pass/🟦️.ts:610 and releases them only in its outer finally at :1654. A Cargo exit 0 does not settle that scope. Its own lane remains claimed while post-link stages wait and is not an idle lane the collector may retire.

A linked component is staged when Cargo produces it; describe/transpile may begin before pass completion. Model publication waits the authenticated per-pass provenance and browser publication uses the live stage work, selected source and model receipt. No public owner command was found that accepts an arbitrary already-linked Wasm plus saved provenance as a new independent model/browser publication. Retained claims are live Original-bound capabilities and do not establish that an external receipt can be reconstructed after the process ends. A direct artifact copy or fabricated claim is not valid.

The supported retry is the ordinary components owner, which can accept --snapshot-root <absolute managed checkout path>, holds and validates that source receipt and may reuse warmed units and content-keyed stage cache under normal checks. It reruns the driver and does not guarantee replaying this in-flight staged artifact without compilation or publication. No job or mutation was performed.
