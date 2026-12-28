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

The local signed cleanup preview `a24307072a30` timed out at the request stage and still had no worker answer at 03:37 UTC. A new g1-m08 watch after its readiness report changed to setup stage 0/7 also ended without a setup-ready worker coinciding with a fresh source cut. The funded local process and the two browser checks remain queued. No live process or protected cache was terminated or removed.

The first funded attempt exited 2 before starting the component driver. Admission found that the best possible capacity remained at 2,489 MiB above its floor for the final three-minute observation. It preserved the exact snapshot and compiler units. At 03:47 UTC the capacity watcher observed two consecutive samples with the 3,072 MiB reachable budget and handed the same request back to managed admission. The idle g1-m14 replica had an expired readiness record and no registered remote execution. Requested a supported readiness-role restart so it can recover without restarting the replica daemon.

The supported g1-m14 recovery replaced the expired build sidecar. The replica's running process was preserved. The fresh readiness attempt reached dependency stage 3/7 and reproduced the `semio-framework-repo-cache-custody` compiler failure. The closed mesh log query produced no Rust diagnostic for that crate. The worker remains unavailable for the GIS build.

The 03:57 UTC automatic fleet request asked for the actual 3,072 MiB component allowance. It passed the replica-cut check but the eligible workers reported 1,032 MiB (g1-m21), 736 MiB (g1-m18), 409 MiB (g1-m15) and zero (g1-m11). No remote compiler was dispatched. The g1-m21 leaked-process preview found zero eligible bytes. The local retry cleared its launcher grant around 03:58 UTC and is now waiting for the 3,072 MiB operation grant.

Restored the live repository tool's three missing source inputs using exact bytes that matched on five reachable replicas. Added the absent test fixture helper and ran both packed-storage suites successfully. The running GIS request retains its frozen source. [Repository tool recovery](REPO-LIVE-RESTORATION.md).

The 04:20 UTC full local grant passed admission. The driver stopped before Cargo because the live TypeScript import closure was incomplete. Its exit 75 supplied queue timestamp `1798343281288`. The transitive imports were restored, checked at runtime and scanned for further missing relative inputs. The same 3,072 MiB command was resubmitted at 04:25 UTC with that timestamp.


### Component lane reuse after recovery

The previous `wZp6Qf9` and `wjFkc3Z` pass reports name lane `p7da019`; that lane no longer exists. The active `wP243yl` uses `p332986`, with the same two GIS/Stdio packages and snapshot-root receipt `f369ffcdebdd`. The old first run recorded 577 observed units; the second recorded zero compiler units in the same lane. The active Cargo log reported 95 artifacts with `fresh:false` at inspection; that flag alone cannot distinguish actual compilation from a wrapper cache restore.

The old lane index has 879 unique unit keys; the active index had 116, of which 31 exactly matched prior keys, so a wholesale key/profile change is not supported. In the local unit entry store, 839 of the old keys had no entry and the remaining 40 had only records created after the active lane started. None of the 879 had a surviving pre-start local entry at inspection. This accounts for a cold local lane and local cache; it does not establish why entries were removed, rule out remote cache, or prove whether any individual new output was restored. No changes were made to the running build.

The 3,072 MiB grant let the formerly refused `semio_plugin_actor_input_wire` unit compile on the exact frozen source. At 05:14 UTC Cargo recorded its Wasm-target `.rlib` and `.rmeta` in the active release lane. The Stdio PDF graphics unit and the two final components remained in progress.

At 05:21 UTC on December 27 the admitted Cargo run for snapshot `f369ffcdebdd` had processed 792 units. Its current Cargo output includes freshly compiled Wasm target libraries for both crates that previously timed out before execution, `semio_plugin_actor_input_wire` and `semio_s_artifact_stdio_pdf_model_graphics`. The process was still compiling with two component publications pending.


### Host headroom read-only audit

During active `wP243yl`, the only component compiler lane under the live compiler store was `p332986`. Its mounted compiler backing image had 10,605,436,928 allocated bytes (stat blocks), and the mounted products image had 2,071,752,704; both contain active work and neither is a safe retirement candidate. Deleting files inside an image does not by itself establish host physical block recovery.

Old source snapshots `2ba553c08ff7` and `dc51712c2ee1` each list about 1.98 GB of logical source bytes and their holder directories were empty when read; active `f369ffcdebdd` had holder entries. The old snapshots' logical sizes do not prove physical blocks freed after retirement because cloned/shared extents and repository retention/lease custody were not established. They are not certified reclaimable candidates. No clearly idle, owner-verified candidate with over 1 GiB of physical host recovery was established through these light reads. No storage, source, product or worker was modified.

At 05:43 UTC three superseded site candidates under ticket-local generated output were confirmed unused and removed. Observed host free space increased from 16,541.4 MiB to 16,873.7 MiB. The latest verified candidate `p-lang`, the local Pages checkout, the frozen source, and the active compiler and product lanes were preserved.

At 05:49 UTC host free space dropped to about 12.95 GiB while the active compiler continued to make progress. Two superseded raw Vite bundles were confirmed unused and removed from the ticket, raising observed free space by 164.8 MiB. At 05:51 UTC two private Cargo targets under `~/.g` (`target-job` and `target-ui`) had valid Cargo cache markers, zero observed open paths or invocations, and no files newer than 14:14 UTC on December 26. Removing those targets raised observed host free space from 12,877.4 MiB to 13,985.8 MiB. The latest candidate, active managed Cargo lane, frozen input and existing Pages checkout remain intact.


### Native fallback cache candidate

`~/.cache/semio/native-fallback/<12-character-source-digest>` is the MCP client's Darwin native release fallback store, defined in `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release/🛟️native-fallback/🟦️.ts` and its schema. The owner selects `b` as Cargo build directory and `t` as Cargo target directory for an exact snapshot digest; each populated child contains `CACHEDIR.TAG` and `release` under both. The separate optional shared `u` unit-cache root was absent at inspection.

A no-follow descendant stat walk returned: `32814146a79c` 608,018,432 allocated bytes, latest 2026-12-17 19:21:27 UTC; `3dc3f1d11fdf` 608,026,624, 19:00:41; `5bb27736a7c0` 406,675,456, 16:13:06; `b20fda72c959` 608,026,624, 19:08:40; `d1d63ece2714` 641,064,960, 17:14:08; `d23eaf2ceab3` 641,056,768, 16:39:48. `acb77ea0d15a` was empty. These are sums of file stat blocks, not proof of unique APFS physical extents or of future reclaim. No symlinks were encountered.

The repository disk-watermark owner (`…/🏗️build/🌡️host-capacity/🧹️disk-watermark/🔌️real/🟦️.ts`, `createUnmanagedDirectoryCensusV1`) expressly reports these unmanaged directories but never collects them because it cannot know whether a build still uses them. No open-file inspection or exclusive custody evidence was available through this read-only inspection; old modification times alone do not prove that they are unheld. No deletion was performed.


A subsequent bounded registered-Python audit returned zero matching fallback paths in `lsof -nP -a -u <user> -Fn` and zero matching process command/environment rows in `ps -Aeww -o command` (both exited 0; only counts were emitted). Each populated target has an empty Cargo `t/release/.cargo-lock`; its presence does not establish a held lock. The fallback owner uses issued operation control but does not define a separate per-directory custody marker. These observations are point-in-time, not an exclusive retirement grant. At that audit, host available filesystem space was 13,425,340,416 bytes. A subsequent `repo capacity status --json --summary` reported 4,119 MB available of 16,384 MB, headroom -1,379 MB, 11 grants, 5 waiting, warden calm.

At 05:55 UTC the host fell to 12,079.8 MiB free. The local native MCP fallback cache owner documents its six populated December 17 directories as regenerable Cargo build and target storage. Repeated open-file and process inspection showed zero references. Both Cargo cache markers per directory were checked and all six target locks were acquired nonblocking before retirement. Free space rose to 15,446.0 MiB, an observed gain of 3,366.1 MiB. No active managed compiler data or repository sources were changed. The separately requested managed collector waited for an increased memory reservation for several minutes and was cancelled before collection.


### Exact checkout snapshot retirement

The canonical exact-ID API is `retireCheckoutSnapshotV1({workspace:'/Users/ueli/Documents/semio',id:'2ba553c08ff7'})`, likewise for `dc51712c2ee1`, exported by `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts`. It validates the ID, tries an exclusive per-generation lease with zero wait, checks holder process identity, renames the selected snapshot to a temporary retirement name under the lease, and removes that tree; a live holder or lease timeout returns false. It does not target `f369ffcdebdd`. No registered exact-ID CLI ingress was found. The separate `pruneCheckoutSnapshotsV1` is policy-driven and can select other old generations or abandoned stages, so it is not a scoped substitute.

Both old receipts record about 1.98 GB logical bytes; snapshot creation requests `COPYFILE_FICLONE` and therefore may share copy-on-write blocks. Neither stat-style logical bytes nor empty holder directories establish physical space recovery. At least 2 GiB reclaim is not verified; actual free-space difference would need measurement after an authorized retirement. This audit invoked neither retirement nor pruning.

At 06:06 UTC the checkout snapshot owner retired exactly `2ba553c08ff7` and `dc51712c2ee1` through `retireCheckoutSnapshotV1`. Both calls acquired generation custody and returned true. Observed host free space across both calls rose from 15,297.1 MiB to 19,808.9 MiB. The controller still held `f369ffcdebdd`.

At 06:30 UTC Cargo emitted the protocol 27 `semio_hub_stdio_component.wasm` (115.99 MiB) and had staged one of the two raw components. GIS was in its final component build. The independent browser module receipts were still pending. The protocol 28 request remained in the capacity queue.

At 06:32 UTC native Cargo completed both raw protocol 27 components with zero failed units. Linked GIS and Stdio are 210,183,715 and 121,623,268 bytes. Browser materialization then exited 1 when the real Stdio component ran descriptor preparation and rejected `s.stdio.md has unresolved dependency s.stdio.txt`. The abort closed GIS descriptor/transpile admission. No browser receipts or Pages changes resulted. The queued protocol 28 snapshot was cancelled before admission to capture the Stdio dependency repair when ready.


### g1-m21 promotion observation

Read-only `repo fleet why-not-ready g1-m21` subsequently reported setup ready and registered. `repo fleet mesh call g1-m21 log` showed worker registration at 06:49:52 UTC and an actual worker task start/exit 0 at 06:51:48–06:51:51. Nearby logs show a graph-cache no-answer, fleet identity store timeout and repeated event-loop stalls; those observations do not establish the earlier silent promotion failure's cause. A host sample showed m21 free, 5,320 MB available, normal pressure, headroom true and about 115 GB free disk. This makes it a plausible worker, not proof it will admit a 3,072 MiB request after floors, reservations and current queue. The scheduler section filtered by origin appeared to expose the local coordinator's grants, so it was not treated as remote admission evidence. No worker was restarted or changed.

At 06:55 UTC the patched protocol 28 capacity request exited before source capture. The governor measured a stable reachable memory ceiling of 1,955 MiB above the host reserve for 180 seconds, below its requested 3,072 MiB. A serial retry requesting 1,920 MiB entered the supported admission flow. This is a lower starting reservation, and later compiler or packaging growth remains subject to the same governor. The earlier Wasm cache lane still exists and the host had about 27.9 GiB free. A parallel signed fleet attempt reached fresh-cut and worker selection for g1-m21 and was still preparing its source pins and lock locally.

The g1-m21 fleet build reached worker selection with a fresh source cut. It exited before dispatch during requester-side offline Hub Cargo metadata (status 101). The fleet summary preserved only the final three lines and therefore omitted the primary Cargo error. No remote compile or cache claim resulted.


### Fleet Cargo lock diagnostic

The m21 submission failed in requester-side offline Hub lock verification, before dispatch. The original fleet log had only the final three stderr lines because `remoteLockEnsureWithV1` discarded the first actionable Cargo error. A subsequent managed requester metadata invocation identified the missing package as `axum`; the plain fallback Cargo home is used on this machine. The lock owner now includes the first bounded Cargo error and bounded tail in its refusal without changing lock or network policy. A language-neutral diagnostic fixture with Ajv validation and an independent SQLite assertion passes along with all 15 lock tests.

The selected-manifest hydration ingress is `CARGO_NET_OFFLINE=false repo cargo --store=shared --configuration=prototype -- fetch --locked --manifest-path '🌎️hub/Cargo.toml'`; its initial Original must carry the online grant. It fetches the locked workspace resolution without compiling or intentionally changing registry versions. Confirm the same offline metadata check after successful hydration before retrying fleet. Neither fetch nor fleet retry was run by this investigation.


### Hub lock drift before registry hydration

The managed online `fetch --locked` refused because the live Hub lock lagged current workspace path manifests. `repo limits '🌎️hub/Cargo.toml'` identified six path-only findings: three obsolete edges (process3d-io to semio-base and semio-brep, gltf-model-snapshot to gltf-draco), a new `semio-s-artifact-stdio-gltf-mutations-mut-any-11` package and its two incoming edges from gltf-mutations and gltf-mutations-mutations. The new row lists the current material-rename manifest's production and dev dependency union. Those exact rows were reconciled in `🌎️hub/Cargo.lock` atomically after checking for concurrent changes. All 772 registry/git package blocks remained byte-identical. The same `repo limits '🌎️hub/Cargo.toml'` then reported no findings. No broad lockfile generation or Cargo build was run.

Explicit `generate-lockfile` is a full lock operation and can re-resolve registry packages; the guarded path-only ensure logic instead restores and refuses if new registry/git versions or checksums would be introduced.

At 07:18 UTC the local serial protocol 28 retry acquired its full 1,920 MiB reservation and began capturing a new source generation. The fallback Hub Cargo store learned the `axum` index entry through the first network-allowed locked fetch. Locked offline metadata and the subsequent network-allowed locked fetch still asked to change the Hub lock after the six verified internal path corrections. A copy of the exact lock was placed under ticket generated and an isolated Cargo metadata resolution was queued to obtain the remaining delta without writing the live lock.

At 07:22 UTC the managed command sealed generation `30ad2dd2dc0a`. Its App Channel constant is 28. The root Stdio plugin, its Cargo manifest and the Stdio contribution registry are byte-identical to the live repaired files. The generated snapshot lock intentionally omits unselected Forms and glTF Draco packages and strips dev-only dependencies from the new glTF mutation package. Native descriptor-emitter compilation is running.

Protocol 28 generation `30ad2dd2dc0a` stopped at the native emitter with Rust E0592 in `semio-framework-replication-codec`. Two constants named `MAXIMUM_FIELDS` had landed together. The redundant declaration was removed after checking the authored schema and existing neutral history boundary fixture. The 128 record-field limit and the separately owned 100,000-item list policy remain. A new serial release request was submitted at 07:27 UTC to capture the corrected source.

For the fleet-side Hub lock, the installed Cargo 1.99 nightly rejected the historical CLI lockfile-path option. Cargo’s supported resolver configuration accepted an isolated lock seed under ticket generated. A managed offline workspace resolution locked zero new external packages, dropped 23 unreachable path packages and removed the nonselected mutation crate’s dev-only edges. Its output exactly matched the owner-generated lock in `30ad2dd2dc0a`. External package rows and checksums were independently compared before the lock was atomically applied to the live Hub. A narrow network-allowed locked fetch was queued next. [Cargo workspace update](https://doc.rust-lang.org/cargo/commands/cargo-update.html#update-options) and [resolver lockfile configuration](https://doc.rust-lang.org/cargo/reference/unstable.html#lockfile-path).

At 07:49 UTC the corrected protocol 28 command exited before capture after the capacity governor measured a stable reachable ceiling of 1,317 MiB for 180 seconds. A new serial request starts at 1,280 MiB and retains enforced growth admission. The requester’s network-allowed locked Hub fetch had already passed after lock reconciliation. The follow-up offline check and renewed fleet attempt remained queued. The latest simple HTTP Pages check independently passed three routes, 19 assets and the previously deployed GIS protocol 27 at 07:44 UTC.


### Hub lock after the delayed metadata check

The successful locked Hub fetch ended at 07:28 UTC. The subsequent metadata command was a separate `repo tools exec … cargo -- metadata --offline … --locked`, started at 07:29:20 but waited and exited roughly 24 minutes later. A current `repo limits '🌎️hub/Cargo.toml'` found two missing dependencies in the live `semio-s-artifact-process-process3d-io` lock row: `semio-s-artifact-stdio-semio-base` and `semio-s-artifact-stdio-semio-brep`, both explicitly declared by its live manifest. The prior check had reported these edges obsolete; the manifest's reported mtime predates that check, so the exact timing or cause of the changed observation is not proven. The discrepancy means the delayed metadata result cannot be assumed to describe the earlier successful fetch's exact inputs. The tools-exec metadata route also does not by itself prove it used the same managed Cargo home as `repo cargo`.

Both presently declared path edges were added atomically to the current Hub lock after checking for concurrent changes; every external registry/git block remained byte-identical. The focused limits check then returned no findings. A component release uses held-source lock settlement and Cargo `--locked`; stale workspace lock inputs can therefore affect its snapshot preparation or Cargo pass too, though an existing held snapshot is independent of later live edits. No Cargo build was run by this investigation.

At 08:05 UTC the smaller local dynamic reservation admitted and captured `819616d6487f`. It includes byte-identical copies of the live replication limits fix and Stdio plugin assembly. The release is building its native descriptor emitter. A separate managed Hub locked, offline Cargo metadata run completed successfully after the two current process3d edges were reconciled.

The replacement protocol 28 descriptor emitter completed compilation and authenticated publication at 08:45 UTC. Cargo emitted 620 artifact records with no errors, including the corrected replication codec. The held source is `819616d6487f`, and the sealed Hub lock matches the reconciled live lock. The component pipeline has advanced to the joint Wasm pass.

At 08:47 UTC the protocol 28 Wasm source gate reached the store engine and rejected 266,061 source bytes against the fixed 262,144-byte boundary across 12 files. The read of `close-host-drop-and-pair-merge/🦀️.rs` observed 13,420 bytes with 9,503 remaining. No Wasm compiler process started under run `w1k9TOQ`. The freshly produced native descriptor emitter is retained under its managed receipt. The storage owner is being split at an existing runtime ownership boundary.

The store owner refactor reached 256,151 bytes under the same 262,144-byte boundary, and focused store engine, close and bundle checks passed. The Drop assertion and ordered retirement calls were preserved. The next local release request was submitted with a 1,280 MiB starting reservation at 08:52 UTC. A parallel advisory read found two separate glTF module mounts to repair while admission waits.


### Restored glTF package lock entries

After the glTF source restoration, the focused Hub limits check identified two missing editor dependency edges and two missing path package rows for `semio-s-artifact-stdio-gltf-examples` and `semio-s-artifact-stdio-gltf-viewer`. The Hub lock was reconciled with production and dev dependency unions from their current manifests; external registry/git rows remained byte-identical. `repo limits '🌎️hub/Cargo.toml'` subsequently returned no findings. The packages' own glTF workspace lock already contains those two rows and edges. Its limits check separately reported a stale snapshot-to-draco edge and a missing store-engine-bundle-to-framework-pack edge; those unrelated rows were not changed. No Cargo build ran.


The two subsequently identified glTF workspace lock drifts were also reconciled: removed the stale snapshot-to-draco edge and added the declared store-engine-bundle-to-framework-pack edge. Registry/git blocks remained byte-identical; the focused glTF workspace limits check then returned no findings.

## December 28 resumed runs

The current Stdio-only managed build is 20261228T034225825Z-66735-5do9jh. It admitted a held locked-source snapshot, refreshed the held Hub lock and found the existing descriptor emitter stale on 136 inputs, starting a legitimate rebuild. The browser acceptance against the Pages checkout has been queued since 03:44 UTC. The six-package locked Wasm check for the GIS source splits queued at 03:53 UTC under run 20261228T035354977Z-28572-bhcct3, after the Hub graph limit check cleared. The current native run uses one compilation job.

The controlled fleet preference remains active. A read-only scheduler probe found four nominally free worker samples. Setup readiness was unavailable or degraded on all four and an additional worker withheld Cargo due to a sealed host implementation mismatch. A repo fleet graph probe waited three minutes for a fresh requester replica cut and expired before dispatch. Local admitted resources remained in use.

The first selected-package compile request was cancelled before it took its outer grant while a potential editor package split was being scoped. It was submitted again with the original admission timestamp when the existing production closure was confirmed unchanged. The new run is 20261228T035748776Z-45228-4zamqn. The second fleet graph probe also expired before dispatch. The managed retired-cache collection plan found zero eligible entries, so no cache inputs were removed.

The Stdio run completed the 620 Cargo artifact records for the native descriptor emitter, retained and rechecked its provenance, admitted the held source graph, and began guest compilation. The released tool ledger also exposed a native validator bug that rejected valid memory tree scope proofs. That source fix has an independent Ajv fixture pass and awaits the native including-crate test and ordinary tooling publication. The existing loaded workers and the active capacity governor were left running. [Memory accounting audit](CAPACITY-OWNERSHIP-AUDIT.md).

The selected-package comparison stopped before compilation. Its inner admission recorded a maximum of 662 MB above the 3,276 MB reserve for 180 seconds, below its 1,280 MB compiler request. This is a capacity refusal and no conclusion about Rust type checking follows. The admitted Stdio run is still compiling. Its actual closure admitted all 735 units, and its guest build crossed 125 processed units at four minutes. The native descriptor emitter was published at 04:11 UTC.

Stdio completed 791 compiled unit records and linked a 122,067,580-byte principal core. The held release entered browser transpilation and optimization. The optimizer reported a 4,494 MB estimate and is awaiting an admissible host sample. The joint live GIS and Stdio components command was queued under session 90616 while the Stdio artifact stages run.

The Stdio optimizer completed and the normal browser product published at 05:13 UTC. The joint GIS and Stdio request `20261228T045552814Z-37957-ghjl4b` received its first 512 MB preflight grant but remained at its 1,280 MB compiler admission. It was cancelled before source capture or compilation. The standalone Stdio receipt is already available, so the subsequent request builds GIS alone, uses a 768 MB initial reservation and keeps the original queue timestamp. Per-unit growth stays under the normal compiler governor. The two-plugin release still requires both managed browser receipts and both site builds.

The GIS-only retry is `20261228T052220556Z-31466-zla1d6` (session 51793). It queues the canonical native path with a 768 MB initial reservation. Renderer and asset inputs passed the owner reader for both variants once Stdio published; the active bottlenecks are still admission for fresh GIS and Chromium.

The GIS-only run `20261228T052220556Z-31466-zla1d6` passed initial preflight and exited 2 before compiler admission. The governor measured a maximum 701 MB above its host reserve for 184 seconds, below the 768 MB request. The replacement uses a 640 MB initial reservation and keeps the original queue time. The fleet scheduler still holds the separate GIS Cargo request after its worker-side lock protocol and action upload.

## Native admission after the graph phase

Around 07:10 UTC the earlier graph and Trinity process trees released much of their resident memory. The managed GIS run `20261228T063647753Z-23942-3ahaj3` cleared 512 MB preflight after 2,011 seconds, read its initial 256 inputs, and cleared its 640 MB reservation after a further 120 seconds. It entered the workspace component command and selected compiler lane `qf25f20`. The lane held 2.0 GiB of growth capacity on the managed image, with 9.9 GiB free when reserved. At 07:17 the exact-source native `semio-plugin-describe` prerequisite had produced 32 Cargo artifacts. The governor admitted legitimate per-unit growth to 1,316 MB. No Wasip2 artifact had yet been observed in this run.

The full browser regression admitted during the same headroom interval and reported 32 passing checks and two Viewer failures. The narrow Viewer focus probe remains separately queued. As of 07:17 the independent fleet Cargo action had waited about 48 minutes for a compatible worker and had produced no compilation output. A current local source-closure check of the peer-reported Cargo grant failure passed; the exact peer cut or runtime causing that readiness refusal remains unverified. [Cargo grant source audit](FLEET-CARGO-GRANT-PEAKS.md).

## Published descriptor tool and fresh GIS capture

The loaded native command captured 203,896 files in `/Users/ueli/.l/3f08/c/7e7621d872d1`. That capture pinned the pre-repair terrain editor manifest, which omitted both command edges. Both live editor edges and the artifact workspace lock were repaired and independently verified. The native descriptor tool belongs to the top-level workspace and its source closure is separate from the edited terrain package. The prior tool index and receipt contained no terrain editor paths. [Terrain wiring repair](GIS-TERRAIN-LIVE-WIRING.md) and [closure audit](GIS-CURRENT-CLOSURE-AUDIT.md).

The old command built 620 emitter Cargo artifacts and published the current release tool record at 08:30:17 UTC. The [tool receipt](/Users/ueli/Documents/semio/.cache/b/p/m/browser/release/tools/descriptor-emitter/darwin/compilation/receipt.json) reported status 0, no cancellation, and the expected source capture. Its indexed receipt SHA-256 is `79b4610c764ebd85c96983d8d5f8a7f29bf342315d47ce20f76da45a96ffedf9`; the 5,159,824-byte binary SHA-256 is `05396d510b7b232c1b13139b4f358207516ac8cc1f37e6179305bc96739b2116`. Run `20261228T083051501Z-46646-al8kiq` independently read the three published identities and verified the expected owner inventory. The old command was then interrupted to discard the stale GIS capture. It exited 130 and released its leases after the tool publication succeeded.

The live terrain command edge check passed again at 08:25 UTC. The fresh GIS-only command `20261228T083104322Z-48831-fe5rzm` (session 94666) retains the original queue time and begins with the standard 512 MB preflight and 640 MB initial reservation. It will obtain a new managed capture. The owner checks the published emitter’s freshness as part of the ordinary release route.

The fresh run cleared preflight and its 640 MB reservation around 08:36 UTC. After one retry for a concurrent `bun.lock` update, it captured `cce1eeeecc8c3d3614e26bcd9719863e3f31a9b12de76a328484910e8bccbb6d` with 204,011 files. Run `20261228T084201398Z-96306-hqamro` checked both terrain commands against the actual held directory and passed. The ordinary freshness check found nine changed emitter inputs in this newer capture, beginning with the framework value-control contract. It correctly started a release emitter refresh within the same repaired capture. Source admission for the emitter completed 548 configuration units. The authenticated release compiler lane `q212632` reserved 2.0 GiB of growth with 8.3 GiB free when selected. The Wasip2 component has yet to reach compilation in this run.

The emitter refreshed successfully from the verified `cce1eeeecc8c` capture and the managed publication marker updated at 09:30:38 UTC. Run `20261228T093144252Z-62402-t4w38a` confirmed exit status 0 and verified the indexed receipt digest and 620 artifact records. The native binary digest stayed identical across the two successful emitter publications.

At 09:35 UTC the held command passed all 1,180 source-admission configuration units, covering 9,771 files, then started the locked `semio-hub-gis-component` Cargo build for `wasm32-wasip2` release in compiler lane `p02827e`. Run `20261228T093513345Z-84302-otnkzv` independently passed both terrain edge and lock checks in Cargo’s actual prepared workspace `/Users/ueli/.l/3f08/c/cce1eeeecc8c/.cache/w/87f3a6db18`. GIS component and browser artifact publication remain pending.

At 11:42 UTC the current signed scheduler reader validated a live fleet response while the installed older census had rejected a refusal enum. The response briefly listed four idle workers, then only `g1-server` as idle. The enrollment query reported that this origin is not known to the fleet store. No compatible enrolled release worker was established, so the existing local retry remained queued. Runs `20261228T114231304Z-17592-e72htt` and `20261228T114253644Z-18583-b1j0l7` recorded the bounded observations.

At 11:51 UTC the repo's real leaked-process dry run examined 12 process trees. It marked one capacity-stranded process, about 165 MiB, from a separate Trinity release command. That process remains associated with a different development task. No process was stopped. The latest GIS release retry and Viewer diagnostic are both still in the local memory queue.
