# CAD release readiness

The public site and the clean Pages checkout both serve release `9069a1f237f0` from origin HEAD `9e0b334c431fc1605f721b07a0c28ca1c8865ed3`. All 3,031 receipt-owned files in the local destination matched their digests. The next release is assembled and checked privately before the local Pages checkout can be written. [Pages promotion audit](cad-pages-current-promotion-audit.md)

## Product work and evidence

| Area | Verified behavior | Evidence |
| --- | --- | --- |
| Actions and keyboard | Tool actions live in the Actions pane, and command input remains available when the pane is folded. Chrome located 112 real Action rows. Trusted input started Line and Sphere and set exact values. | [Browser workflow qualification](cad-workflow-qualification-dec28.md) |
| Selection and camera | Trusted pick, hover and Escape work. Undo clears retired picks and redo restores the exact object. Camera remains stable across document changes and survives a reload with its configuration. | [Camera and scene updates](cad-camera-scene-updates-dec28.md) |
| Boundary representation | The native tree projects owned solids, shells, faces, loops, coedges, edges and vertices with stable occurrence IDs and viewport component sources. Neutral fixtures and an independent geometry oracle pass. The packed candidate must pass the native-tree browser gate. | [B-rep Artifact tree](cad-brep-artifact-tree.md) |
| Previews and interaction | Chrome exercised live Box height, preview cancellation, exact commit and persistence. The Boolean gate requires a visible refusal for one operand and six concave union seams for two valid inputs. The result outline cap now allocates segments across created objects. | [Boolean audit](cad-boolean-preview-hop-audit-dec28.md), [Preview allocation](cad-preview-segment-budget-dec28.md) |
| Four extensions | Native Shape, Energy and Structure use scoped measured geometry for their stats, and the Building STEP profile preserves imported identities and typologies. The published stage must prove descriptor auto-load, real executable artifacts and visible native inspector results. | [Data path](production/cad-aec-stat-data-path.md), [Building STEP](cad-building-step-profile-dec28.md), [Extension route](cad-extension-pages-route-dec28.md) |
| Files, durability and responsiveness | Browser save, offline edit, reload, native picker cancellation and interchange round trips were exercised on pinned diagnostic releases. One stress case retained all 1,660 object identities across reload. Touch pane toggles passed hit testing at 44 px. | [Workflow qualification](cad-workflow-qualification-dec28.md), [Touch targets](production/cad-mobile-pane-touch-targets.md) |
| Startup | A cold diagnostic fetched each declared Wasm part once; its warm reload fetched none. Chrome proved entry preloading, Pause and Resume against a deliberately stalled response. English and German unsupported-browser messages were exercised. | [Startup audit](production/cad-cold-start-audit-dec28.md), [Pause and preloading](production/cad-startup-pause-dec28.md) |

## Release gates still required

1. Obtain completed managed native WebAssembly builds for the CAD core and all four extensions. Each final file requires an exact owner and digest.
2. Materialize those five artifacts using the current platform producer, capture the catalogue from their descriptors and assemble the private packed Pages candidate.
3. Run the full browser qualification against the exact release and core SHA. It includes a truly empty new document, B-rep artifact traversal, Select All during window isolation, real extension descriptor auto-load, native Shape/Energy/Structure statistics and the Building STEP profile. Older guest checkpoints are diagnostic evidence.
4. Verify the packed distribution, dry-run installation against the currently deployed release, then place the exact qualified stage into the Pages checkout. The checkout owner commits and pushes.

[Managed build and worker evidence](cad-worker-reservation-dec28.md) · [Publisher audit and commands](cad-pages-current-promotion-audit.md)

The official Pages route now has a verified-preview receipt input and requires the four extension core assets. Extensions are packed for on-demand loading while their contribution descriptors remain available at startup. One combined site suite passed 66 tests and 543 assertions. Independent Chrome exercised pausing a split download after headers, resuming it, and requesting the optional program only when used. [Static-site suite](/Users/ueli/Documents/semio/.cache/f/runs/20261228T045122975Z-86165-37erus/output.log) · [Chrome on-demand witness](/Users/ueli/Documents/semio/.cache/f/runs/20261228T044207814Z-61380-nkxkrs/output.log)

A fresh read-only path scan reached 4,570 manifests across 152 owners with zero missing paths. Structure and Building continue to share compiler units. The locked CAD core remains queued, and the most recent signed fleet census did not have an eligible replacement worker. [Path closure](/Users/ueli/Documents/semio/.cache/f/runs/20261228T044649424Z-74527-l6z942/output.log) · [Native progress and worker evidence](cad-worker-reservation-dec28.md)


The pinned diagnostic guest forwards Boolean preview continuations. It rejects the exact overlapping STEP solids on confirmation and leaves them intact. OpenCASCADE independently produces the 15 m³ union and the complete seams. The current source publishes a settled refusal before confirmation and skips unrelated authored pane geometry when loading owned B-reps. The fresh browser gate checks the in-pane refusal, result outline, Escape, atomic confirm, undo and redo. [Boolean audit](cad-boolean-preview-hop-audit-dec28.md) · [Owned operand loading](cad-owned-operand-loading-dec28.md)

At 05:30 UTC Building and Structure logs each showed 84 distinct compiling crate names with shared unit custody. The core and Shape still awaited memory admission. Energy continued to wait for a compatible release lane or sufficient disk headroom. The latest candidate worker with a partial ready receipt, `g1-m03`, reported 4,988 MiB available and repeated frozen-Cargo exit 101, below the build's 5,500 MiB headroom requirement. The Pages checkout holds the existing verified release. [Energy lane audit](cad-energy-lane-dec28.md)

At 06:29 UTC the guarded native cache cleanup returned 12.8 GiB. Energy immediately allocated release lane `p84e27` and shifted from disk placement to memory admission. The exact core and all four extension Wasm outputs remain outstanding. [Disk recovery](/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/cad-disk-recovery-dec28.md)

At 07:21 UTC Building and Structure had logged 97 distinct compiling crate names and shared the record-model compiler unit. The core, Shape and Energy still waited for memory. All three authenticated fleet requests remained queued. The local volume still had about 30.4 GiB available after the earlier cleanup. [Capacity and build snapshot](/Users/ueli/Documents/semio/.cache/f/runs/20261228T072103046Z-63959-w67t0m/output.log)

### 07:38 UTC, December 28

The one-job, 1,152 MiB signed and locked CAD core request `20261228T065213674Z-85393-qx3jlz` was accepted by g1-m22. Worker-side checkout validation is pending. The requester reports an unknown watermark for every origin it printed, including `g1-m01 105:349787 > ?`, with repeated short waits. No compiler start or output receipt has been observed. The worker readiness query shows a fresh heartbeat, sealed serving and a saved frozen native preflight fault for the Cargo grant peaks module. An authenticated mesh read `20261228T073858038Z-10896-bgbn9y` independently confirms that the module and its declaring source are present on g1-m22 and byte-for-byte identical to the requester. The live job and local fallback are still under observation.

The same census confirmed 103 distinct Building crate starts and 100 Structure crate starts, with neither Wasm ready. All five local jobs and the other signed fleet requests were alive. Local disk remained healthy at 32,828,207,104 bytes free. The local memory sample had 5,312 MiB available and a managed headroom of −600 MiB after the floor and reservations.

### 08:00 UTC, December 28

The current workspace preflight resolved 394 initial Hub members, 4,570 reachable manifests and 152 workspace owners with zero missing paths (`20261228T080000161Z-70695-m90tww`). The managed `--locked` compiler result remains pending. Building logged 115 distinct crate starts. Structure remained active at 100 and reported a 666 MiB compiler grant increase waiting behind memory admission. Neither count is a completion percentage. g1-m22 continues the checkout watermark wait for the accepted core operation. [Handoff diagnosis](cad-core-fleet-handoff-dec28.md)

### 08:44 UTC, December 28

Building exited 101 in `20261228T031452050Z-79801-3fncg3` after 122 distinct crate starts. Its terminal Rust wrapper error came from the admission timeout for `semio-framework-deflate`, with no source diagnostic. Its separate final Cargo graph query detected lock drift. The offline resolver never obtained its 512 MiB grant. Read-only inspection identified the exact normal dependency edges that were missing.

The five Cargo locks were reconciled in `20261228T084319357Z-95854-zd2rg5` without changing package versions, sources or checksums. Hub and all four extensions gained the existing `semio-plugin-retained-command → semio-framework-io-base64` edge. Building gained `semio-s-artifact-cad-cad-mutations → semio-framework-artifact-reference`, which Hub already had. An independent SQLite/TOML check `20261228T084405077Z-98010-tfssfn` confirmed both edge rosters and all 700 Building package identities. Static manifest closure found zero missing paths for Building (998 manifests), Structure, Shape and Energy (987 each). The actual five locked compiler verdicts remain pending.

The stalled Structure attempt ended 130 after reaching 100 distinct crate starts and waiting over an hour for its next compiler grant. The repeat `20261228T084033727Z-88852-u6gnwi` keeps the shared compiler cache. Building retry `20261228T084328643Z-96192-lp19pi` is active. The original full core fleet request expired after 10,800 seconds with no worker. Older core, Energy and Shape requests held the superseded lock hashes and were stopped. Their new signed, locked queue runs are `20261228T084351499Z-97104-2i8mgz`, `20261228T084351499Z-97102-nkqo3q` and `20261228T084351499Z-97103-rjprou`. The real Pages checkout has received no release build. [Dependency audit](cad-extension-lock-drift-audit-dec28.md)

### 09:26 UTC, December 28

The live Retained Command lock edge was repaired in another 171 checked-in Cargo workspaces. Independent byte reversal verified that the patch inserted only the required edge and the CAD bridge's separate Artifact Reference edge. [Lock evidence](cad-extension-lock-drift-audit-dec28.md)

A carried-source fallback now has a tested source preflight and an immutable capture request queued under the local capacity gate. Its source-only inventory is about 1.88 GiB. A stale-source witness refused before transfer. The worker's accidental live-cut requirement on an independently verified carried build is fixed in source and passed nine worker tests plus seven SQLite-checked fixture cases. No fleet deployment or acceptance of that change has been observed. [Source capture](cad-carried-source-capture-audit-dec28.md) · [Worker admission](cad-carried-worker-admission-dec28.md)

All five current local jobs and three current fleet requests remain open. No current attempt has emitted a compiler start since the latest Building and Structure retries. A fleet status query locally refused a sealed partition group because of live `bun.lock` drift, while the managed capacity queries and previously admitted fleet requesters remain available. No current native Wasm, packed candidate browser verdict, or Pages promotion has been recorded.

### 10:37 UTC, December 28

The first post-repair fleet core and Shape requests ended with exit 2 after the fleet could not read the shared replica divergence report within 7.5 seconds and had no recent judgement. This was an infrastructure refusal with no worker compiler output. The core retry `20261228T103310691Z-31056-t6jdff` is active. The subsequent official status read returned scheduler data and showed several other readers still timing out. The existing Energy fleet request and all five local compiler requests remain active. Structure and Building use their corrected locks on retries. Shape retry `20261228T093652300Z-37657-hwvs2f` replaced the capacity-only wrapper that had a defunct zero-RSS child.

The carried-source capture is still behind a 512 MiB memory request, with no transfer or compiler output. The private source path preflight and stale-source refusal are recorded in [the carried-source audit](cad-carried-source-capture-audit-dec28.md). The real Pages checkout advertises `9069a1f237f0`. No new output receipt or exact production browser verdict exists.

### 11:07 UTC, December 28

The last signed Energy fleet request also failed while revalidating the shared divergence report. The later Core retry could not publish a coherent local sealed group and ended with exit 75 before submission. All five local Cargo requests and the carried-source capture remain live. None has a new compiler start. The last local sample had 482 MiB of managed headroom against the 512 MiB capture request. The source and cache volumes have enough disk headroom for the candidate inputs. [Fleet tail latency](cad-divergence-reader-tail-audit-dec28.md) · [Disk recovery](cad-disk-recovery-dec28.md)

Select All now applies the resolved window's isolation to the existing document selection rule. The new browser gate creates and picks a box through the physical pointer, isolates it with the keyboard, clears the pick and verifies that Select All returns only that box. Ending isolation must restore selection of every visible object through the same shortcut. The browser test and qualification registry pass syntax checks. The native test and full browser run still require a completed build. [Browser gate](production/cad-isolated-select-all-run.mjs) · [Native law and SQLite results](cad-registered-workflows-dec28.md)

### 11:12 UTC, December 28

The local Energy request admitted its first compiler after two 120-second grant-growth cancellations. Cargo then reported seven crate starts and requested additional memory for the derive-expansion unit. The local Core also reached its first Cargo crate after outer admission. Both wrappers remain live. A crate start is an admission milestone and does not attest compilation or artifact custody. The three other local Cargo requests and the carried-source capture are waiting. [Energy run](/Users/ueli/Documents/semio/.cache/f/runs/20261228T045914576Z-6715-7q1u3x/output.log) · [Core run](/Users/ueli/Documents/semio/.cache/f/runs/20261228T041838928Z-93061-j0bh2l/output.log)

The running Energy adapter inherited an automatically detected offload slot count. Its 572 MiB reservation covers the Cargo orchestrator and one wrapper. A local cache miss starts with the 1 MiB compiler floor and requests the rest through capacity admission. The audit reproduced both growth requests in SQLite and identified the supported local-only pricing switch for a future retry. The two already running compiler jobs keep their existing grants. [Compiler grant audit](cad-energy-grant-dec28.md)

The worker-status service is live and has its own supervisor and RSS budget. The capacity detail read around 11:21 UTC reported a nominal 1,024 MiB reservation but already decayed its charge to 346 MiB, of which 256 MiB was unrealized. Service admission and protection settings were left in place. [Capacity audit](cad-memory-admission-audit-dec28.md)

At 11:30 UTC the read-only graph-service status showed zero indexes, plans or in-flight requests. Its documented graceful stop, which would allow on-demand restart, instead queued a 2,048 MiB sealed-tool publication before reaching the service. I cancelled that owned request so it would not compete with the compilers. No service state changed. The fleet doctor hit the same prerequisite and was also cancelled after it queued. [Graceful-stop run](/Users/ueli/Documents/semio/.cache/f/runs/20261228T113030183Z-69944-6pl0p4/output.log)

### 11:52 UTC, December 28

The latest known compiler counts are still one Core and seven Energy Cargo starts. The other three local Cargo requests and the carried-source capture remain live. The fleet readiness read for g1-m22 returned a fresh heartbeat with previous implementation `8e2a1a7cc583`. Its current bundling failure reports a missing root for the Semio backend import. Direct g1-m03, g1-m06 and g1-m10 readiness queries also show earlier implementations serving. The g1-m12 readiness record is stale. The last local Pages check independently read release `9069a1f237f0` from both manifests.

An authenticated read found the backend file in the live g1-m22 tree, with a different digest from the local file. The failed immutable snapshot remains unverified. The read-only audit found no evidence that a worker restart or source sync would fix the failed promotion. [Worker promotion audit](cad-g1-m22-promotion-enoent-audit-dec28.md)

At 12:10 UTC Energy had progressed past the derive-expansion unit to its eighth Cargo crate and again requested compiler memory. The Core count stayed at one, and Building, Structure, Shape and the carried capture remained queued. The broad fleet status query still refused the incoherent sealed partition group. [Energy run](/Users/ueli/Documents/semio/.cache/f/runs/20261228T045914576Z-6715-7q1u3x/output.log)

The separate gRPC remote executor is reachable. The native project query could not establish a Bazel action for the five locked components because the local sealed graph partition is missing. The existing managed Cargo route already uses this executor at compiler-unit granularity. Current lane receipts show g1-server returned Energy's derive-expansion unit at 12:05:55 UTC and the Core proc-macro2 build script at 12:20:58 UTC to their original locked builds. The final components remain outstanding. [Remote execution audit](cad-remote-execution-alternate-dec28.md) · [Compiler-unit receipts](cad-reapi-offload-dec28.md)

The Core build-script cache entry is still physically present and matches the published compiler-unit key. The later memory wait came from the live script's separate metadata-only compiler probe. The nearby cache-miss message reports the original lookup, which was printed as the first action settled. It does not indicate eviction. The guarded builds remain live. [Compiler-unit timeline](cad-reapi-offload-dec28.md)

The capture directory still contains earlier Shape, Building and Energy diagnostics written at 04:13, 08:34 and 04:10 UTC respectively. All three explicitly say exit 101 and have a null artifact receipt. The current Core, Structure and carried-source capture files have yet to be written. These earlier captures provide no release artifacts.

At 13:07:57 UTC the remote executor returned Energy's value-derive unit from g1-server and the running Cargo parent published it to its original lane. Cargo reached its ninth crate, `serde_core`. Its build script spawns a process, so the unit offload policy keeps that unit local. The remote action journal records the result and placement decision. [Compiler-unit audit](cad-reapi-offload-dec28.md)

At 13:17:59 UTC Energy published the local `serde_core` build-script result and restored the cached library unit. It reached its tenth crate, `serde`. At 13:26 UTC the local tooling candidate was still blocked and the five native release receipts and carried-source capture were pending.

The next Energy batches passed `serde` and reached framework control and value dependencies. The 13:32 UTC observation counted 15 distinct crate starts. Core was still at one, and Building, Structure and Shape had yet to reach Cargo in their current retries. No component had a final artifact receipt.

The 13:45 UTC observation counted 24 distinct Energy crate starts. Core, Building, Structure, Shape and the carried-source capture remained live at their previous milestones. [Build observation](/Users/ueli/Documents/semio/.cache/f/runs/20261228T134113948Z-43040-48czzi/output.log)

The CAD Show All action can clear isolation in the active pane while its saved window config still holds the old mask. The browser release gate now restores a deliberately isolated document, applies Show All through the physical shortcut, verifies a new envelope for the same document and Shape window in IndexedDB, and reopens the document to check the visible objects. The gate passes Node syntax validation and awaits the final candidate. [Browser gate](production/cad-isolated-select-all-run.mjs)

Show All now declares its existing window-config write alongside the document mutation. The shell checks applied settlement and current document custody before considering the kept window pack. An unchanged envelope produces no shelf write. Twelve focused TypeScript tests passed, SQLite independently matched the neutral fixture, and the browser descriptor codec preserved both declared writes. The native regression and the exact browser qualification still await a fresh build. [Implementation and test evidence](cad-registered-workflows-dec28.md)

Isolate and Zoom to Selection now use the visible selection of the addressed pane in both its Actions catalogue and context menu. Delete and Cut still work on the shared document selection. SQLite matched five neutral cases, and all changed Rust source parsed. The browser gate now checks both disabled Building actions while a Shape-only selection remains active. Energy reached 32 crate starts by 14:18 UTC. All five release receipts were still pending. [Pane-action evidence](cad-registered-workflows-dec28.md) · [Browser gate](production/cad-isolated-select-all-run.mjs)

At 14:27 UTC the Core probe for `proc_macro_span.rs` was still running after 7,566 seconds with repeated 255 MiB growth waits. The original Core wrapper was interrupted after checking the completed compiler-unit cache receipt. The automatic local-pricing retry requested 9,011 MiB before Cargo, so it was cancelled before admission. Its diagnostic reports zero units, exit 130 and no artifact receipt. The replacement request encloses the same locked shared-store Cargo build in an explicit 1,152 MiB repository capacity grant. It will still request additional memory for larger units through the native governor. [Original Core run](/Users/ueli/Documents/semio/.cache/f/runs/20261228T041838928Z-93061-j0bh2l/output.log) · [Automatic local-pricing diagnostic](/Users/ueli/Documents/semio/.cache/f/runs/20261228T142758831Z-93182-ko9b0p/output.log) · [Replacement Core build](/Users/ueli/Documents/semio/.cache/f/runs/20261228T143007431Z-24543-rst6f1/output.log)

Energy reached 38 distinct crate starts by 14:30 UTC. Building, Structure, Shape and the carried-source capture remained live at their previous milestones. No final release receipt was available.

The replacement Core run is currently waiting for its separate 512 MiB input-fingerprint operation. Its control record retains the explicit 1,152 MiB Cargo booking for the next stage. The learned orchestration estimate is 1,650 MiB for this graph. The installed native path honors the explicit booking and keeps per-unit capacity growth active, so intake should check the broker's actual grant once Cargo starts. Energy reached 44 crate starts while those waits continued. [Live fingerprint observation](/Users/ueli/Documents/semio/.cache/f/runs/20261228T144101977Z-55708-57w7l9/output.log) · [Orchestration estimate](/Users/ueli/Documents/semio/.cache/f/runs/20261228T144139550Z-63162-xkubmp/output.log)

At 15:03 UTC the local tool publication was still blocked. g1-m22 had a fresh heartbeat and reported that it was no longer serving while a snapshot-module bundle failed. g1-m15 remained registered on a previous implementation, g1-m21 reported a launcher hold, and g1-m03 served a sealed implementation with its existing native preflight fault. The local Cargo and capture queues remained live.

### December 29

The resumed checks found the prior jobs abandoned or failed, and the Pages checkout still on `9069a1f237f0`. A new fleet Core build reached actual locked Cargo on g1-m07 and surfaced fresh Hub lock drift. A local Building retry is queued. [Resumption and run custody](cad-resumption-dec29.md)

