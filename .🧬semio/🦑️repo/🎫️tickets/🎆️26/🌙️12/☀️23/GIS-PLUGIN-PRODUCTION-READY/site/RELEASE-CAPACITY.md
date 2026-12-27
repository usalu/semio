# GIS release capacity observations

- A read-only `repo capacity status` sample on 2026-12-26 reported 16,384 MB total memory and 5,301 MB available, with pressure normal. This is a point-in-time measurement, not a guarantee of future admission.
- The broker subsequently queued a 1,024 MB inspection request. One evaluation reported 3,496 MB available, less 1,228 MB charged for compressed and swapped memory, a 2,457 MB floor, 2,831 MB reserved but not yet resident, and a 1,560 MB managed-budget adjustment. A concurrent MCP staging build was observed holding 6,283 MB. Single-job compilation does not alone guarantee linker admission; allow reservations and other work to complete naturally.
- Disk was independently at hard pressure: 12,250,947,584 bytes free against the hard threshold of 14,495,514,624 bytes. Eight automatic GC passes were stuck/futile at the sample. Ensure sufficient disk capacity before release and publication, without removing active work or artifacts.
- The enforcing warden's recent history included cancellation at compressed-memory danger and separate 4,096 MB script-cap cancellations. Avoid circumventing capacity enforcement or relying on stale artifacts. No successful current-source release or linker capacity measurement is established by these observations.
- Further source-level inspection was blocked while the broker waited for host recovery; no recommendation to alter native growth or admission settings is supported by this audit.


## Fleet admission while capacity is constrained

The local replica reports its daemon ready and the tree converged. The cut used for fleet build admission is a separate record. On the second g1-m03 attempt, the worker still had about 7.7 GiB of reported free memory, but the operation stopped before dispatch. The native cut reader returned an incomplete result for the live checkout. The record carried origin g1-m07 and 24 valid cursor rows, but its `wallMs` stamp was about 139 seconds old when inspected. The configured freshness limit is 30 seconds. Local progress remains the verified fallback while that record is stale.


A local leaked-process dry run received no answer while the worker was under memory pressure. Process inspection identified active compiler, graph, replica and MCP work. No live processes were stopped. Later free disk space approached the hard floor again. Verified the Cargo marker and absence of open files or command references for the old private `~/.g/native-target` cache, then removed that cache. Available disk space rose from 15.44 GiB to 19.14 GiB. Memory admission remains separate from disk headroom.


A fresh-cut helper observed ordinary replica publication and submitted the request within one second. This crossed the previous replica-cut gate. The fleet scheduler had no registration for g1-m03. Automatic selection reported zero eligible memory for its two registered candidates, and g1-m21 reported an invalid native fleet observation. The explicit g1-m16 retry and both local build paths remain in progress. The local graph reservation is backed by an actively computing child and is held by independent work.


The first g1-m16 remote run reached locally admitted Cargo metadata, then stopped at the missing Stdio documents manifest. After the manifest was restored, the worker lost its Cargo readiness because its dependencies image requires 27,890 MiB and its filesystem reported 19,040 MiB available. The managed dry-run collector found only 8.93 MiB of removable diagnostics and confirmed 7.38 GiB of Rust cache is held open by an active process. No remote data was removed. Local lease diagnostics separately repaired two stale registry rows. [Documents owner recovery](DOCUMENT-OWNER-RECOVERY.md).

The g1-m21 Cargo attempt timed out after 3,180 seconds, while its local pin and lock preparation still waited for a managed Cargo query. The fleet client cancelled the request and released local claims. The independent graph offload also found no compatible worker. Local Canvas graph planning sealed successfully and native descriptor compilation advanced on the current snapshot.

## Graph cache headroom investigation

The managed Canvas log reports 259,084,288 bytes free against the 1,073,741,824-byte requirement; its selected, closure and optional group retirement freed 1,478,656 bytes in 167 files before reporting no eligible remainder. The subsequent log resumed graph slice activity, but that does not prove a new publication has succeeded.

`repo cache gc --dry-run --area=<declared-area> --reclaim=1GiB --language=en` is the documented bounded planning interface; remove `--dry-run` only when maintenance is authorized. It takes nonblocking exclusive area leases and protects leased, recent, and pressure-pinned entries; the reclaim amount is a target, not a guarantee. A retry of the same graph headroom admission already attempted custody-checked graph selected/closure/optional retirement, so another pass need not produce the missing 814,657,536 bytes. `repo cache clear` and `repo reset` are not targeted graph growth operations.

The graph wrapper source catches the headroom refusal and calls the internal `resetInactiveRepositoryCacheNamespaceV1(..., "graph")`. This is a whole recomputable partition retirement with actual exclusive maintenance custody and an active-user check; it is not an in-place online resize and may wait or decline while live users hold it. No public repo graph-image resize verb was established. The elastic headroom planner can calculate growth if host space and the image maximum allow, but its existence alone does not establish that this graph refusal reaches that planner.

`repo cache status --budget=<size> --language=en` can inspect a proposed machine-wide budget; the option overrides `SEMIO_CACHE_BUDGET_BYTES`, which overrides the machine file and default. The CLI documentation states existing images adopt the planned size when recreated, not while live. Changing the budget alone therefore does not expand the active graph filesystem. Any reset/recreation or mount action was outside this investigation and was not performed.

## Graph-independent browser asset owner

`SEMIO_BUILD_MODE=release SEMIO_LANGUAGE=en repo ./📜️script.ts dev browser-assets release` runs under a real root Original and rejects a mismatched profile. It publishes the deterministic asset catalog before calling the shared Canvas staging provider, which uses the admitted product-artifact writer. The existing Canvas target calls that same provider. The new route contract fixture is schema validated with Ajv and checked against SQLite; its two tests pass, as does the existing Canvas staging tree test. The root coordinator is responsible for exercising the managed command and verifying its artifacts.

## Canonical browser distribution entry

The canonical OS distribution `BuildScript` is now exported from `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📜️script.ts` so the root dev command can invoke it with its genuine Original. It validates variant, React renderer, profile, and matching Original workspace and build mode before loading the supplied catalog. The existing linkage, engine inputs, Vite custody, locked preferences and cancellation paths are unchanged. The selection fixture test passed with SQLite as an independent oracle. The coordinator owns root routing and the managed build; neither was started here.

The root integration is `SEMIO_BUILD_MODE=release SEMIO_LANGUAGE=en SEMIO_PLUGIN_CATALOG=<generated-catalog-root> repo ./📜️script.ts dev browser-build gis2d release` (or `gis3d`). It uses the actual generated catalog and admitted existing component, engine and runtime asset inputs; the catalog and session must already be generated and current. This route does not create missing prerequisites. The early Original guard duplicates the Vite artifact owner's existing intent validation: the resolved workspace must be the issued repository root or original checkout, and the mode must match. This covers the supported frozen checkout identity, though no end-to-end frozen repo-run regression was executed.

The root browser asset, browser tool and browser distribution routes import the same canonical owners as the ordinary build targets. Their focused checks and the existing playground tooling suite passed together with 10 tests and 83 assertions. The first combined run exposed a playground test harness that still mocked the obsolete publication predicate. It now supplies the real renderer selection helper and a fixture-backed missing-publication predicate. The standard owner still passes through the exact Original and resource control.

The managed graph-image headroom fault is tracked as `g1-m07-844`. The current release descriptor lane had begun compiling 239 distinct package versions at 22:08 UTC, with no error line in its retained Cargo log. The graph-independent asset and tool runs are still awaiting capacity.

The first managed graph-independent asset run was admitted at 22:23 UTC and stopped before modifying anything because the generic root dev dispatcher had issued no native build authority. The root dispatcher now selects the exact browser asset, browser tool and browser build routes and uses the canonical native Original factory with their actual argv and build profile. A lightweight check exercised the real root factory for release assets, GIS release distribution, explicit engines, a numeric-first prototype variant and a conflicting profile. All checks passed. The managed asset retry and the browser tool run are queued.


### Browser producer Original issuance

The root command birth dispatcher recognizes exact `dev browser-assets <prototype|release>`, `dev browser-build <variant> <prototype|release>`, and schema-valid `dev browser-tools <engine>...` requests and issues the sanctioned native caller Original with the original argument and launch arrays. Explicit profiles must match any authored build mode. Browser tools uses the authored environment mode, defaulting to prototype as the native factory does. The build variant follows the canonical distribution identity expression. Authored capabilities are checked by the existing authoring reader.

A lightweight independent Node assert fixture verifies actual issuance through Bun: `repo tools exec --light bun -- '<ticket>/site/tests/browser-issuance.ts'` passed. Vitest cannot load the captured inventory blob module, so it is not the runner for this integration check.


### Paint source mount snapshot drift

The canonical `readRustSourceClosureV1` resolves the current live paint model's `../✍️gesture/📌️held-previews/🦀️.rs` mount and its nested patch successfully with a direct filesystem reader. The failed immutable `dc51712c2ee1` source snapshot retained the prior relative mount under `🧬️model`, which does not contain the target; the corrected live source is newer. No parser change is warranted. A fresh source snapshot is required for the release retry.


### Component source admission before the descriptor emitter

`ComponentsScript.run` invokes `describeComponentsV1`, which prepares selected owners and enters `runRepositoryComponentDriverV1`. That function captures or holds the exact checkout snapshot and proves its digest before calling `runRepositoryComponentDriverRootedV1`. The rooted driver currently ensures the fresh descriptor emitter and browser transpiler before it enters the component Cargo driver. The component Cargo unit graph and `admitCargoSourceBoundariesV1` are reached later within `withCargoArtifactPlanV1`, so a malformed held source can be discovered only after the emitter build.

There is no registered standalone command for the same selected snapshot and compiler cfg admission. `repo limits <path>` can detect missing path mounts in selected live files but does not establish the held snapshot's exact component Cargo unit closure.

The existing `inspectHeldRepositoryCargoReleaseV1` provides the constituent admission-only operation: within a frozen release source lane and compiler store product it uses `withCargoArtifactPlanV1` with `purpose: authored-inspect`, offline bounded dependencies and the actual source boundary, then rechecks the plan without calling its compiler-producing method. A pre-emitter integration can hold the snapshot digest with `withFrozenReleaseSourceLaneV1`, acquire the normal pass registry input custody before compiler writer custody, and inspect each source-mapped planned pass using `nativeBuildPassArgsV1` without its first four elements (the inspection API supplies the build command, lock flag and manifest itself). It must keep the original snapshot, control and dependency custody, preserve the normal later admission and compiler provenance, and handle generated inputs as deferred compiler-owned facts. This is a new orchestration stage, not a pure reordering of the existing emitter call; the inspection writes normal managed planning/ledger state even though it runs no compilation.


The held inspector currently has no production caller. Its frozen snapshot lease, registry reader, compiler store product lane and issued descendant control must all be exercised together to prove the new order. The existing retained exact-Cargo law path demonstrates registry-before-lane ordering, but it does not call the held inspector and uses a different source authority. In particular, a nested registry reader requires the same storage reservation and Cargo home, exact declared manifest/cwd and descendant control. A unit test of a mocked stage order would not establish that the real snapshot and nested leases are safe. No integration was added until a true-root, malformed-snapshot test can run against these actual authorities without competing with the active release.

At 23:31 UTC, live fleet status reported four hosts with free resources, including this machine. The more relevant worker readiness checks showed g1-m08 at the first preparation stage and g1-m14 blocked compiling `semio-framework-repo-cache-custody`. g1-m06 reported only 12 GB free disk and an unsealed publishing basis. Local native compilation continued. The launcher also printed an inbox notice whose suggested `repo fleet agents inbox` command the active dispatcher rejects as unknown. The top-level `repo agents` command only lists declaration write and check. Native agent coordination remains available.


### Fleet g1-m21 funded retirement refusal

Read-only `repo fleet why-not-ready g1-m21` reports its nx repository partition owner failed earlier with `Exact funded retirement evidence required`; workspace staging is retried in the background and cargo/run are withheld. The refusal preserves the first error; it does not identify which funded receipt or identity failed.

The evidence checks are owned by `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🪦️funded-retirement/📓️intent/🟦️.ts` (closed intent, committed allocation and exact request/digest) and `…/🎛️command/🟦️.ts` (continuation requires original directory and mount roster, stage receipt consistency and creator identity). The same error text occurs at multiple checks, so the remote message alone cannot prove which mismatch occurred or that it is a code bug. `resumePersistentNativeFundedChildV1` is the owned recovery path and requires original funded intent, storage cleanup and accepted writer custody; it does not authorize deleting or forging evidence.

The failed partition refuses further operations until its owner is closed and opened again, but no non-destructive registered remote remedy was established from this message; reopening without investigating the retained evidence could reproduce the failure. Escalate blocker g1-m07-863 to the active fleet/storage owners for bounded examination of the first failure and original intent/roster under their custody. No remote partition or live work was modified.

At 01:10 UTC the local GIS and Stdio compiler held its live Cargo custody and compiler CPU leases. A lease-only doctor repair found no stale leases to clear. The managed compiler was waiting for a wider memory grant for the plugin actor input wire unit after finishing the previous large unit. The two renderer packages and Infinite fonts had already published. g1-m08 still refused work while its replica catches up, and g1-m21's later promotion attempt timed out again.


## Frozen component retry recovery

The `wZp6Qf9` report identifies admission tempfail for `semio_plugin_actor_input_wire` and `semio_s_artifact_stdio_pdf_model_graphics`, after waiting for parent memory; it is not a Rust compile error. The report says finished units are kept. Unit reuse remains conditional on matching compiler, inputs and cache identity; the same source does not guarantee a cache hit. The failed run did not reach final provenance recheck.

If the active automatic retries exhaust, the documented machine capacity gate can queue a real larger parent reservation and pass it to the nested owned command:

```sh
SEMIO_BUILD_MODE=release SEMIO_LANGUAGE=en repo capacity run --memory=6144 --cpu=1 -- repo ./📜️script.ts components describe gis stdio --profile release --facet browser --snapshot-root /Users/ueli/.l/3f08/c/f369ffcdebdd
```

6144 MB is a requested reservation providing headroom over the observed 2445 MB unit requirement, not proof it will be granted or suffice. Host admission, competing grants, measured capacity and inherited allowance still apply. Wait for the active run to settle before any recovery attempt. `--snapshot-root` replaces, and cannot be combined with, `--snapshot-sources`. The managed snapshot currently exists with digest `f369ffcdebddcbe31b4b6e4586e4e20e451d8290f8cbfd21fb026d3ccab5454c`; the driver validates and holds it, and will refuse if it has been retired or fails verification. Using this older cut intentionally excludes subsequent edits. Preserve the same machine state and toolchain to retain eligibility for existing cache entries. No command was launched by this investigation.

### Smaller parent reservation and verification

Given the observed host pressure, the 6144 MiB example above can remain queued indefinitely. A 3072 MiB reservation is a reasonable trial, not a guarantee: relative to the reported 2445 MiB unit prediction it leaves 627 MiB for observed non-rustc overhead and concurrent charges. A 2500 MiB request leaves only 55 MiB and is much less likely to fit. Actual required memory and available capacity change; the gate must make the admission decision.

The authored `script` capacity kind is 768 MiB (`🏗️build/🔣️policy.json`, lines 345–347): this is its default estimate, not a separate fixed 768 MiB deduction from an explicit reservation. `parentCompilerMemoryAllowanceBytesV1` (`🏗️native-build/🎟️admission/🟦️.ts:88`) requires the carried plan and grant IDs to match and reads a live authenticated reservation; its allowance is the reservation in MiB converted to bytes, and an invalid claimed grant yields zero. The broker subtracts sampled non-rustc RSS and running unit charges from that allowance. The host floor has already been applied by the gate; it is not deducted from the parent grant again.

During an actual attempt, use `repo capacity status --json` to identify the live parent grant, its reserved amount, owner and descendant process tree, and correlate the compiler child with the carried grant and plan. A variable existing in the environment alone is not proof: the compiler requires the live matching reservation. Observe the actual allowance and unit-wait diagnostics before concluding that a request fits. The investigation did not launch a recovery attempt.

At 02:18 UTC `repo fleet why-not-ready g1-m21` returned success. Started `fleet-cut-build.py` against the registered worker, but it exited before dispatch because it found no replica cut within its seven-second selection window. The producer took 6.8 seconds to publish a recent cut. The retry accepts a cut up to nineteen seconds old, within the fleet's thirty-second limit, and still leaves time for signed input admission. The exact frozen local component run remains pending.


### Fleet carried source and cache identity

The registered generic operation is `repo fleet run --on g1-m21 cargo carried --source=<snapshot-folder-or-sent-manifest> --action=build --configuration=release --target=wasm32-wasip2 --packages=<exact-gis,stdio-package-names> --lib <Hub-workspace-path>`. Its source identifier is a separately constructed full SHA-256 carried manifest, not the checkout snapshot's abbreviated `f369ffcdebdd`. The requester must select the actual verified snapshot folder; the carried source sender hashes its entries and the worker verifies them before running `repo cargo --store=shared --configuration=release -- build --locked ...` on its lane. The route has no argument for a component profile/producer, a named checkout snapshot digest, or skipping Cargo ingress preparation. Thus this is a source-transfer candidate, not established proof of the exact signed frozen component pass or avoidance of worker preparation.

Fleet unit identity is owned by `…/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/🪪️identity/🟦️.ts` and `…/🔏️key/🟦️.ts`. Matching source bytes alone does not prove a reusable unit key: source roots are normalized, but actual compiler/toolchain, target, flags, dependency identity, platform/linker where applicable, and effective Cargo profile matter. Cross-host neutralization is limited to eligible non-linking cross-target library units without native CPU flags. The relevant evidence is a real managed unit-cache key/receipt or a verified cache hit for the same selected units under the same compiler policy and source inputs; this route's submitted arguments alone do not prove that result. No build was submitted for this investigation.

At 02:22 UTC the retry found a 6.56-second replica cut, selected g1-m21 and opened content preparation. The Cargo fleet client then appended `Cargo.toml` to the supplied manifest operand, because it expects a workspace directory. This caused an invalid `🌎️hub/Cargo.toml/Cargo.toml` before dispatch. The helper now passes `🌎️hub` and is retrying. The 02:22 host sample showed g1-m21 with 4.4 GiB available and no scheduler headroom at the time of the sample.


### Release compiler memory options

Both `wZp6Qf9` and `wjFkc3Z` reports show the same `release-00-lean` pass stopping at admission timeout before executing `semio_plugin_actor_input_wire` and `semio_s_artifact_stdio_pdf_model_graphics`; these are not observed compiler OOMs. The repository's component release policy already selects lean by default: size optimization, 16 codegen units, nonincremental, LTO off. Its host-native 8-CGU package overrides are not Wasm component overrides. Browser Canvas has a lean selection for its registered manifests but is a different target and producer and is not an alternate component release.

The scheduler uses measured per-key or comparable sibling history with headroom, otherwise a source-size cold estimate. A lower parallelism or larger legitimate capacity grant changes contention/admission, not that per-unit forecast or compiled work; profile changes change unit identity and are not an established supported alternate release. Retry with actual available funded capacity or an eligible compatible worker remains the supported path.

Actor input wire groups separately named empty/wake/page polling, ordinary open and lifecycle acknowledgment modules, sharing poll wire helpers and types; a careful crate separation is structurally plausible but requires API, dependency and lock coordination. PDF graphics groups content operators, colour/graphics state and XObjects, all with many generated derives and cross-references; colour and XObjects both refer to `PdfOp`, while operators refer to both, so a clean split must first resolve the type cycle. Source segregation may reduce a compilation unit but cannot establish lower actual peak without measurement and changes source/cache identity.

The corrected 02:24 submission found a 5.27-second replica cut, but g1-m21 had withdrawn service while promoting the new implementation. The retry now waits for current readiness and a valid cut before submitting. Readiness checks separately show g1-m08 catching up on replica, g1-m15 withholding Cargo after workspace planning timed out, and g1-m16 withholding service during promotion. g1-m01 has an operator-disabled readiness role and was left in that state.


### g1-m14 readiness observation

A read-only `repo fleet why-not-ready m14` reports the worker working in dependencies stage 3/7 with `error: could not compile semio-framework-repo-cache-custody (lib)`. Fleet status reported a recent heartbeat, 160 attempts, 7043 MiB available and no swap, but its worker section was explicitly incomplete because a reader timed out. The readiness summary contains no compiler diagnostic or source digest, and other fleet reads intermittently returned `store-unavailable`; therefore the underlying cause and whether live source has repaired it cannot be verified from these observations. Memory and disk availability do not establish readiness.

No safe targeted repair is established without the actual dependency compiler diagnostic and source identity. The non-destructive next check is to let the existing readiness process continue, then query `repo fleet why-not-ready m14` and its current status again; only use the worker once its owned readiness reports ready. No worker action or build was launched.

At 02:35 UTC g1-m21 reported a fresh implementation-promotion deadline failure. A readiness-aware retry is still waiting for its recovery. The fallback helper is also watching g1-m08, whose launcher currently reports replica catch-up. The local funded request retained its place and source while unrelated jobs ahead changed; no observed running local process was a memory-holding zombie eligible for termination.

The readiness watches for g1-m21 and g1-m08 completed without a ready worker overlapping a fresh replica cut. At 02:52 UTC the automatic signed route found a 6.95-second cut and reached scheduler selection. It refused the 2,048 MiB action because its two eligible candidates had only 970 MiB (g1-m16) and zero (g1-m15) headroom. There was no remote dispatch. The local ledger still has its 3,072 MiB component request, exact source and completed unit cache.

The m16 disk-capacity investigation at 02:56 UTC completed both signed, non-mutating cleanup previews. The ordinary cache, ticket, overlay, image and process classes found no recoverable bytes. The explicit rebuildable partition, cache and build-output preview returned 9,363,456 bytes in total, far below the approximately 8.6 GiB required by the worker's dependency image. Its mesh census listed no orphaned or zombie processes. No remote deletion or termination was performed.
