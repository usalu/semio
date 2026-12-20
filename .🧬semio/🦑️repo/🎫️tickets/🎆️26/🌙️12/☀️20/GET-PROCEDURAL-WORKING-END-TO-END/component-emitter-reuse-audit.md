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
