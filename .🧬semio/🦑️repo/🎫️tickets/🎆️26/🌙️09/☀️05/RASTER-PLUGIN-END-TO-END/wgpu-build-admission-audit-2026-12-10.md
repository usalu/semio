# WGPU Build Admission Audit

The held playground route supports `SEMIO_LANGUAGE=en repo ./📜️script.ts dev playground raster wgpu prototype --source-cut=<full-retained-digest>`. It reopens the existing exact checkout snapshot and validates required inputs, locks and observations before building; it can avoid creating a new snapshot when a matching retained cut actually exists. It still performs preparation and no lower memory bound is established. Earlier held 4f61 was missing; no matching corrected current cut was demonstrated in this audit. This is an alternative to fresh capture, not proof of available execution.

`repo capacity run --memory=3072 -- repo ./📜️script.ts dev playground raster wgpu prototype --source-cut` is the documented dedicated admission interface. The suggested 3072 MiB is an inference above the observed 2354 MB actual preparation, not a measured peak or assurance of admission. It may queue; nested grants remain governed. The current lease snapshot showed −2054 MB headroom, with graph-plan reserved 5443 MB and reporting progress 621/634, root MCP stage 1733 MB, and maintenance 1486 MB. None of that establishes a stale hold. No processes, scripts, or builds were changed in this audit.

## Bun And Capture-Only Follow-up

The managed `repo tools exec bun -- --help` requested 2048 MB and queued; this audit cancelled its own help request after 10 seconds, exit 130. No help text was obtained. Read-only inspection of the pinned Bun binary found `--smol` in its option table, but did not establish its exact description or effect on the playground peak. The root script executes root capacity, fresh capability issuance and received-cut handling from its main branch; invoking it through `repo tools exec bun -- --smol` has not been verified to preserve native repo parent authority or avoid nested reservations. It is not established as equivalent to `repo ./📜️script.ts`. Existing per-owner GC settings are not proof of a safe playground override.

The public playground request parser exposes source-cut and digest options but no capture-only switch. The supported owned cut path couples capture to held preparation. No standalone capture-only owner command was found. No heavy run or configuration change was made.

## Lane Image Refusal

`ensureLaneImageV1` explicitly keeps a lane in its home image after shard refusal/error and tries eligible idle-shard reclaim before returning host-free refusal. The pool logs the refusal and continues to free-space checks and lane entry. This makes refusal itself nonfatal; later unit progress is needed to show the run is healthy. Current status reported Rust image 11.42 GB free and level ok, host 11.43 GB free and level hard, and last automatic Rust compaction freed zero.

If a later actual disk failure occurs, inspect lease-protected candidates first via `repo cache gc --area=unit-cache --dry-run`; collector eligibility and actual host-block return must be measured, since deleting entries within a mounted image need not free host blocks. Cache-image collection owns host-block recovery, but image retirement affects shared stores and may be deferred while held. Do not remove a live lane, image, held source cut, or another owner’s grant. No cleanup was run for this audit.

## Guest Unit-Graph Follow-up

`captureCargoCompilationPlanV1` publishes `cargo:unit-graph` after Cargo metadata and unit-graph capture. It then parses units, observes compiler cfg and inventories foreign crate source inputs before compiler admission; no Cargo child at an instant is consistent with in-process inventory and does not prove a stall. A later lease snapshot reported owned PID 71080, parent 13480, progressing at `cargo:planning-capture` with four seconds silence and shared Cargo registry/configuration leases. The 3072 MB outer grant remained active. Host free was 9.32 GB under hard disk pressure with automatic collection active; Rust image reported 9.32 GB free. No restart, build or collection was launched in this audit.

## Host Pressure Follow-up

At the read-only sample host free was 6.57 GB, hard pressure. An automatic `repo cache gc --reclaim=31372606464` already held the exclusive collector instance and progressed through tool verification; the last Rust compaction freed zero. Candidate PID 71080 held q7134ea and its target along with the Rust image, registry, and compiler leases, and reported resource-directory admission progressing. A census of regular files directly under the ticket generated directory found none over 100 MiB; it was not recursive. No independently verified 2–3 GB safe host-reclaimable artifact was identified. Image-internal reclaimable estimates do not establish blocks recoverable on the host while the shared image is mounted. No cleanup was run by this audit.

## Renderer-Only Current-Workspace Target

`SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=prototype SEMIO_OFFLOAD=never CARGO_INCREMENTAL=0 repo run @semio-tech/framework-renderer-wgpu:wasm:prototype --exclude-dependencies` is the authored renderer-only target. Its project definition routes to `repo ../../🏗️compiler/🌐️wasm/📜️script.ts build` from the renderer TypeScript package, and the existing store receipt names `.cache/b/p/m/renderer/513017abe154c7333be5/prototype/wasm`. Its compiler owner uses issued invocation/control, managed product and compiler stores, Cargo provenance and captured observation with publication and rechecks. With no source cut the source root is the workspace and the publication is not cut-specific; combining it with a separately built guest yields mixed evidence, not a held-launch receipt. The current sealed graph query refused because no serving sealed generation was available. No build was started.

## Graph-Free Renderer Route Follow-up

No verified graph-free renderer-only Original route was found. The root WGPU playground path prepares catalog, generated inputs and browser support, then renderer and guest; it is a full launcher. Its non-source-cut `ensureWgpuRenderer` currently passes an empty plugin selection and its downstream `ensureRunSourceWgpuRendererV1` imports `withHeldRunSourceCutV1`, absent from the current cut owner. Prior review observed the empty-pass refusal. The explicit `--fresh-lane` requests a fresh host component and forbids source-cut; release likewise does not establish a working renderer-only shortcut. `--published-emitter` is constrained to React prototype, and `--serve-existing` is React/native rather than a WGPU compiler route. Explicit WGPU source-cut retains the coupled prepared guest batch. The project target remains the supported independent renderer publication. No build was started by this audit.

## Retired Product Census

Seven additional Raster prototype instance directories under `.cache/b/p/m/browser/prototype/instances` (`1980f9ba3bcb4be2`, `45b63b21f6194a4d`, `487ea90ac97a2d17`, `4cb1d653194ff2e3`, `7826d099598b76de`, `bb8afa8c0a6d36b7`, `c01a0dc2cbea8b26`) total 2,419,338,736 logical bytes. Their Raster activation receipts date December 4–9 and the sampled repo lease inventory showed no matching instance holder. This is a candidate census, not proof of safe retirement or physical host-byte recovery; source-cut linkage and non-repo consumers were not established.

Renderer artifact manifests name `wgpu-renderer:prototype`, a shared renderer owner, rather than Raster. Several digests are documented in historical Raster runs, but that provenance and a sampled absence of renderer leases cannot prove future or external consumers absent. Current 60f5 and recent 26dc remain excluded. No deletions were performed.

## Renderer Process Envelope Recheck

No additional supported graph-free renderer-only CLI was found. The compiler script entry receives an Original `ScriptInvocation`; its held-cut API also requires issued owned cut control. These are internal authority boundaries rather than a standalone operator command. The first-party held caller remains playground preparation, which continues into guest preparation. The renderer project target is independently published but graph-backed. No builds or authority fabrication were attempted.

## Active 60f Capacity Follow-up

The active 60f held run has a published renderer. Its guest `prototype-00-lean` reported source admission 1020/1020 and, at 16.1 minutes, 672 compiled units, 2507 reuse events, one running, and zero of one components staged. Counts do not disclose the remaining graph or predict completion. The previous eight minutes progressed from 633 to 672 compiled. The outer 3072 MB grant remains retained for the command lifetime; graph-plan held 5828 MB and the next 3072 MB request was short 2922 MB. No operator-level demotion for that active outer reservation was identified; internal graph-plan shrink is a separate owner API. Continuing the already-progressing run avoids starting over, but completion time is unknown. Host disk remained hard pressure. No processes were signalled.

## Overlay Custody Audit

The four short-root overlay snapshot receipts identify aef025→48872790e9f5, a1ab3→b1a04b32f8f8, 65a8→b82d38591ddf and e763→d136ad899310. The `.exit` file is a source selection member, not proof of overlay process completion. The b82d cut is associated with the mixed server and must be protected. At 15:45 UTC the 65a8 root was younger than the fleet overlay collector’s six-hour threshold; the other three exceeded it.

The documented `repo fleet collect <worker> --what=overlays --dry-run` targets a named worker and evaluates root age and checkout/store protection. Source inspection did not establish that it checks live overlay consumers or leases, and the sampled repo lease list alone cannot rule out other consumers. No supported strictly targeted local safe cleanup was established, and no files or processes were changed.

## Rust Volume Targeted Reclaim

The managed in-volume route is `SEMIO_LANGUAGE=en repo cache gc --area=unit-cache --reclaim=3GiB --dry-run`, followed only if its eligible candidates are appropriate by the same command without `--dry-run`. Source orders native stale units/temporaries, unlocked incremental sessions and idle lanes, with active/restart-held/unresolved custody protections and claim/recheck before actual lane removal. Three GiB is a requested demand, not a guarantee, and removing idle cached units incurs future rebuild cost. The current mounted Rust image status estimated 5.33 GB reclaimable, not necessarily eligible; a prior scoped attempt freed zero due to held lanes. No collector or resize was run in this audit.

## Shared Graph Planner Ownership

The observed graph-plan reservation belonged to persistent `repo service host run` PID 1663. Its current child PID 46236 held graph shard 20 and scope 1178 and reported inference 633/634, progressing. The current reservation was younger than the long-lived service; no request identity linked it to a cancelled task, and no safe job-specific withdrawal was established. No signal or grant change was made.
