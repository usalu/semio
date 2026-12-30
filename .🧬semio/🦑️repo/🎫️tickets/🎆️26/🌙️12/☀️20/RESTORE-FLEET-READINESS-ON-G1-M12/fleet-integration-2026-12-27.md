# g1-m12 fleet integration

## Current state at 07:52 UTC

The installed daemon and shared store answer while live synchronization remains deliberately paused. The Git index, original rebaseline marker, published journal head and shared readiness record match their pinned bytes. g1-m12 is still parked and the readiness record is stale and unready. Hard disk pressure persists; the latest completed pass reclaimed only 143,360 bytes and is classified futile. The verified products image estimate is insufficient to lift it. Both owned Rust reservations were cancelled at the hard watermark. Proven scratch results and incoming peer custody evidence are retained. The source cut, exclusive old-writer drain, safe rebaseline completion and scheduler admission remain unresolved.

## Chronology

The fleet store and SSH mesh can reach g1-m12, but the worker's host observation and replica checkpoint were nearly five days old at the start of this investigation. The macOS replica LaunchAgent was running its shell wrapper. Its child repeatedly failed before opening the replica because the old launcher rejected the managed workspace generation path. The current managed launcher successfully verified the installed boot bundle. The existing worker-status job also exits repeatedly and calls a launcher-only binary.

The local Git index records thousands of staged and unstaged differences on the local WIP ref, which was eight commits behind its locally recorded upstream. The Git object database alone holds 16.91 GiB of packs. This is custody information for the local checkout. Fleet source replication uses the replica store and does not require aligning the worker's Git ref or index.

At 02:11 UTC, the mesh gate set the g1-m12 synchronization switch to deliberate off. A subsequent local read verified the stored switch. The pause protects both worker and peer changes while local preservation and service repair are in progress. Existing retained bytes and earlier recovery archives are preservation inputs.

The current native readiness reader panics on a missing embedded roster policy number. The previous installed generation can read readiness and confirmed the stale heartbeat, although its launcher fails the boot bundle workspace path check. The current generation can verify the boot bundle. The host volume had about 13.6 GiB free against the fleet's 24 GiB storage floor at 02:15 UTC.

The repo's macOS service template uses the installed signed Semio Fleet Host to start the replica. At first inspection the LaunchAgent started /bin/sh directly. The signed host was already present and launchd reported the local GUI domain available.

The applied service reload now launches the signed Semio Fleet Host. The local service definition, older rollback files and obsolete launcher receipt were copied byte-for-byte before the change. The repository's consent module invalidated the obsolete receipt after the signed host was active. The next boot launched the current `repo` and entered its bootstrap channel. The startup process opened a background storage collection because the host was below the 24 GiB storage target. That collection runs concurrently with the bootstrap channel.

Time Machine created a purgeable local snapshot at 02:20 UTC. By 02:23 UTC the native listing was empty, so this snapshot cannot be used as evidence of continued custody. A separate APFS clone retained the local Git index and all seven observed pack files, selected replica state and retained conflict bytes. The socket used by Git's filesystem monitor was recorded as an omitted runtime object. The full file-level clone and checksum verification are separate work.

The local changes are not in an in-progress Git merge, rebase or cherry-pick. The unpublished-edit ledger lists 103 entries for 65 paths, predominantly held back. The target-specific fleet doctor request stopped before dispatch because there was no live replica cut for g1-m12.

The worker-status LaunchAgent now runs the workspace-capable repo under the signed host. Its official installation flow passed a launchd life probe, retained the earlier installation as a rollback target, and returned a socket identity for g1-m12 with the menu-bar client running. A subsequent socket query timed out while the process remained launched. A sample placed the status process in a synchronous file open on its main thread. The successful startup does not establish sustained responsiveness.

Native replica startup remains stalled in the store's activity record creation. A process sample located the open call below `write_activity`. The client and signed host could stat the same small store file, but the reads timed out in both contexts. Fleet preflight also timed out in the store write and directory checks. The group server's cache health endpoint separately returned `keys-stale` with a timed-out key listing. These observations prevent establishing a fresh heartbeat or a safe baseline and do not establish that granting macOS permissions would fix the failure.

The regular mesh command itself reads the roster from the affected store before opening SSH. A read-only check reused the installed mesh identity, strict pinned peer keys and cached successful addresses, and sent supported read-only gate verbs. Both g1-server and g1-m01 returned fresh native daemon heartbeats. g1-m01 has the same NFS export mounted. Its live replica log records follow operations completing in up to 15 seconds and a separate fleet-identity store timeout. This establishes that peers are reachable and processing work, with store latency on at least one peer. The m12 native daemon remains blocked in its first store open. The local root-owned mount job checks whether a mount entry exists every 60 seconds and leaves an existing mount in place. Noninteractive sudo was unavailable. No unmount, peer restart or macOS security change was performed.

The local Git and selected replica-state protection was content-verified for all 626 regular files. It and the interrupted worktree captures were moved atomically to the local replica-recovery directory outside the checkout. The installed build-output collector had classified the first copies as removable logs. No build-output collection was requested.

The bounded visible-work capture recorded 14,933 Git-status entries and cloned 12,891 regular files outside the checkout. Full verification found 12,849 files still matched the captured bytes and metadata. The other 42 live paths had changed bytes and metadata since the initial capture. Both versions of those paths are retained. The separate capture of all 42 current variants matched their SHA-256 digests, with zero reported clone or race errors. This comparison does not establish who made the intervening edits. The bounded capture does not include ignored files.

At 02:45 UTC the live Git index still matched the verified custody copy byte-for-byte. A 45-second open probe on the mounted store continued to time out after a successful stat. The scheduled mount job remained loaded. A read-only authorization check for the specific unmount operation required an administrator password.

The source-first custody pass captured 664,302 regular-file entries in protected local storage. Its final scan recorded 274 exceptions and two declared exclusions, so the tool marked it incomplete. Every one of the 10,453 distinct visible regular-file paths was represented. Of those paths, 10,421 matched the earlier visible clone hash and 32 differed. The earlier capture contains 2,438 repeated paths where a staged deletion also appeared as an untracked file. Keep every observed version and the exception manifest. At 02:51 UTC a later bounded store-read attempt still timed out and the synchronization switch still reported deliberate off.

The exception review identified 16 extant regular files outside the repository cache and generated logs that needed a current-version supplement. All 16 were cloned and checksum-verified separately, while their earlier captured versions were retained. The supplement tool reused an older scope label in its receipt. Its selection input and manifest identify the source recheck exceptions it actually covers. See the [complete comparison](custody-visible-comparison.md) and [rejoin checks](rejoin-gates.md).

Preflight also found ten local private exclude rules for agent runtime state. Local Git confirms those rules are the only matches for the tested paths, so the rules are retained to avoid exposing private task and conversation state. Reconcile the ignore policy against a fresh fleet head before changing the local excludes. The preflight also flagged a Windows-reserved name in an older tracked ticket path that is currently absent from the filesystem. It separately warned on line endings and case-sensitive ignore differences. These paths were left in custody.
# 03:18–03:24 UTC fleet recovery checkpoint

- The existing NFS mount answered an actual read of the 93-byte store bootstrap event pin. No remount occurred. Administrator authorization still requires an interactive credential. One successful read establishes current access and leaves the earlier intermittent open stalls relevant.
- The supervisor acknowledged the existing `heal-g1-m03` adopt-store directive, sequence `1798339347`, and recorded its rebaseline marker. The first native process was sampled during a store seal open. Its successor, PID 8288, reached phase `run` and reported `ready` in local status, with a heartbeat under one second. Local health and cut records advanced.
- Fleet host status returned g1-m12 as `free` with a 10-second-old heartbeat and successful store, power and scheduler sources. The worker-status service and its client reported running under PIDs 11030 and 11053.
- A targeted fleet doctor, run `20261227T032344964Z-36578-ux4usw`, reached worker selection and exited 2 because g1-m12 was absent from the execution roster. The current native readiness commands also panicked during their policy observations. Host telemetry, scheduler registration and replica convergence are separate checks.
- Synchronization remains deliberately disabled. The verify request has yet to produce a fresh report. The live replica can transition out of the unsealed state when the store seal appears. The native join path can process queued reassertions before it recalculates receive-only mode. See [the command and engine audit](receive-only-research.md).
- The local WIP ref still points to `f7277870b18d964408cebef473913eea67e1f6ed`. The current tracked status contained 38 more unstaged entries than the earlier capture. Preserve evolving local bytes independently of Git and keep the existing custody sets.

## 03:26–03:28 UTC follow-up

- Fresh replica status confirmed `sync:false`, store reachability, 42,324 pending incoming events, and a waiting build-agent sidecar with `trust.verifiedMs:null`. The fresh `converged` timestamp is a maintenance result. The planner maps the paused fleet verdict to an empty plan, which can be reported as `converged` despite the outstanding queue. The targeted verify client was cancelled after several minutes without a new report. The request remained on disk at the last observation.
- The scheduler answered with 16 registered workers. g1-m12 was absent. The supported build-agent is owned by the replica supervisor. Its last log predates the recovered host heartbeat by several days. The agent can start local cache maintenance, and the audited readiness checks provide no explicit guarantee against stale-checkout operations while sync is paused. Manual enrollment and restart were held.
- The native converge duty cleared all ten active rules in `.git/info/exclude` while synchronization was paused. Its 541-byte preimage, SHA-256 `321dffcb77a68a6c079d35da12944866b895b4cc9fb3b1fae72fe9468c7eafeb`, was retained locally as `.cache/f/lost/1798341693225-info-exclude`. The retained file and the changed exclude have the same timestamp, 03:21:33.226 UTC. No Git command was used to make this change. Read-only Git status confirmed the same WIP ref and an index SHA-256 of `bd1c1e4b71f03b58054e7c0538032af1fb70784ec1e9fef273c0655a53edffcd`. The missing excludes are another release gate for protecting private artifacts.
- Of 42 paths in the [peer comparison](peer-42-comparison.md), g1-server returned bytes for 25 that differed from both preserved local captures. The remaining 17 could not be compared. These are server tree observations. The [additional custody receipt](live-download-claims-custody.md) covers a third local version of one verified divergent file.
- The scoped remote execution worker cache dry-run produced an empty removal plan. No cache removal was performed at this checkpoint.
- The archived replica cut was compared with the current cut by origin and byte offset. Fifteen peer cursors advanced. The g1-m12 cursor remained exactly at segment 110, byte 119298. The current cut also retains a substantial incoming queue. The cursor comparison establishes progress in reading peer history relative to the archived cut. It does not establish a fully applied checkout or prove absence of all outbound activity.
- A second custody copy of the archived exclude, independently rehashed, is in `~/.local/share/semio/replica-recovery/g1-m12-20261227-lost-delta-0328`. A path and metadata comparison of the current lost tree found this as the only new or changed regular file relative to the archived manifest. All ten rules applied to tool-owned workflow paths. None of their exact root paths existed during the later check. A broader scan was bounded, so the treatment of nested matches remains a publication gate.
- The publication-hold requirement is accepted as blocker `g1-m12-1324`. The loss of private excludes is accepted as `g1-m12-1328`. Keep the ticket open through safe catch-up, reconciliation and successful scheduler admission.
- Native startup refresh runs before the daemon evaluates sync state. The live cut reports the folded cursor map, which explains how it can move while sync is deliberately paused. The prior checkpoint may have been ahead of the archived cut. The comparison therefore cannot attribute all cursor changes to this boot. The later fleet view stayed fresh and marked g1-m12 busy with memory pressure, with no scheduler execution registration.
- Recovery work used the requested GPT-6.1 Terra High and Low subagents. The active main-chat model could not be switched from within this session.
- The [tracked delta audit](visible-tracked-delta.md) selected 42 regular tracked paths with metadata different from earlier selected custody records. Run `20261227T033153892Z-39780-qdvg35` cloned all 42 into `~/.local/share/semio/replica-recovery/g1-m12-20261227-tracked-delta`. It verified stable source metadata and matching source and clone SHA-256 for 5,113,557 bytes with zero capture errors. The pre-existing custody sets remain in place. These are same-volume copies.
- Blocker `g1-m12-1330` tracks the misleading convergence report while synchronization is off.

## Release checks

1. Demonstrate a durable receive-only mode on the current fleet implementation across every source journal append path. Keep it through process restart, rebaseline lift and journal queue recovery. Check ordinary publication, reassertions, stage-generated events and release processing with shared test fixtures.
2. Resolve how private tool state stays local under the actual scanner and Git configuration. Verify the archived variant and late local delta with byte receipts. Establish the folded fleet head for candidate conflicts, then layer only independently identified local edits on their current causal bases.
3. Verify that incoming journal and apply queues reach the current head, obtain a fresh shared-source verification and confirm the build-agent registers under g1-m12. Run the exact-target smoke from an eligible origin and retain the successful dispatch and execution receipts.

## 03:32–03:37 UTC continuation

- The local native process remained responsive. The fleet host heartbeat was four seconds old at the first check. The scheduler again listed 16 registered workers without g1-m12. A fresh health record still had `trust.verifiedMs:null`, `build-agent:waiting` and deliberate sync-off. A transient verifying sweep did not produce fresh trust or complete the earlier verify request.
- The [Git-base audit](peer-git-bases-2026-12-27.md) identified ten exact Git matches for independently verified peer bytes. This includes a single SHA-256 shared by the server observation, HEAD, index and tracking ref for `download-claims.ts`. Its latest local capture remains byte-identical to the live file during the bounded read. No candidate was written back.
- The g1-server worktree has different native daemon and publication-gate code from g1-m12. In the six inspected files, its newer persistent brake applies to mass deletions and its unsealed receive-only control still lifts automatically. This audit strengthens the case for an explicit source-publication hold. Its scope leaves other files and later fleet changes unverified.
- There is no independent local custody volume mounted. The only other mounted target under `/Volumes` was the shared fleet store. No private recovery data was sent there.

## 03:38–03:40 UTC continuation

- The advertised remote WIP ref was one commit beyond the local tracking ref. Hosted history confirmed nine consecutive single-parent links from local HEAD to the advertised ref. The local commit itself is in that chain. The current advertised tip also has the same `download-claims.ts` bytes as the peer sample and the local Git bases. Exact references and command receipts are in the [Git-base audit](peer-git-bases-2026-12-27.md). The live fleet journal and uncommitted variants still require reconciliation.
- The [detached adoption audit](detached-adoption-research.md) found no installed command that exports a fenced, complete, immutable peer state or joins without local state writes. Reading the snapshot and journal would still omit blob costs and require a verified head fence. Current host storage and available volumes do not support a full independent clone of the captured Git packs.
- [Publication hold acceptance cases](publication-hold-acceptance.md) specify tests for restart, concurrent activation, rebaseline lift, queued edits, and incompatible writers. The scratch seed/join runner passed its input and syntax check. Neither the 512 MB built-in replica self-check nor the 256 MB isolated join rehearsal obtained a managed reservation. Both waiters exited 130 before their tests started. No end-to-end pass was observed.
- Native process 8288 still answered local health with a sub-second heartbeat. A later aggregate status probe timed out, so local runtime health does not establish a stable mounted store or successful worker admission.

## 03:40–03:44 UTC continuation

- Fleet host telemetry was initially fresh while the scheduler was unreachable. Direct status subsequently identified a new scheduler instance started at 03:41:11 UTC. Its gRPC and cache endpoints answered and 13 workers had registered. g1-m12 was absent from that recovered roster.
- [The protected candidate delta](peer-git-bases-2026-12-27.md) was independently reconstructed in memory and hashed again after writing the private artifact. No patch was applied. This captures executable reconciliation input for one verified base and leaves every known local variant in custody.
- Blocker `g1-m12-1332` tracks the missing exact path query at a validated live-store cut. The current allowlisted mesh read can give a peer worktree hash. Native verify may write local daemon control and covers full-tree drift. Neither establishes the exact winner or its causal base for the requested path. Store synchronization remains deliberately paused.
- The [synthetic publication-hold contract](publication-hold-acceptance.md) now has a shared schema and five fixed cases. The Python and JavaScript checks returned identical results. When a peer changed a path before release, both models retained the pending local intent and emitted no source event. The JavaScript runner also rejected malformed inputs with Ajv. These checks cover model behavior. They do not prove a hold in either deployed engine. Runs `20261227T034426508Z-35771-wcg968` and `20261227T034426501Z-35772-17k6co`.

## 03:45–03:48 UTC local checkpoint evidence

- The [targeted checkpoint read](checkpoint-download-claims.md) validated the full native checkpoint digest and stable file identity at generation 8997. Its verified `files` row for `download-claims.ts` was the put from `1797767828468-000035-g1-m04`, with exactly the hash independently confirmed on g1-server and at the advertised Git tip. The target had no queued row in that checkpoint. The current WAL was empty and remained unchanged during the observation. It was not replayed.
- The result binds the protected candidate to a specific local persisted event as well as an exact Git and peer file base. The current mount may contain newer journal events or conflict decisions. The targeted result does not authorize applying or publishing the candidate.
- The managed extraction request timed out in queue and was cancelled before it started. A separate bounded local query then succeeded with the documented short-query mode, without opening a writable replica. Synthetic codec checks also passed independently. The final index read remained stable and matched the archived SHA-256, with sync still deliberately disabled.

## 03:49–03:57 UTC shared journal reconciliation

- The [42-path checkpoint audit](checkpoint-42.md) checked all requested paths and the persisted cursors under the validated generation 8997 digest. Its effective file or queued rows matched all 25 independently observed peer hashes. Some rows were queued and still differed from bytes on the live local filesystem. The language-neutral fixtures also passed against the repository's existing state oracle and Ajv.
- [Read-only store evidence](journal-tail-2026-12-27.md) tied `download-claims.ts` to an exact historical put, the complete 256-event marked set and the actual content-store blob. The published journal windows after the saved cursors contained 258 matching events on 22 of the 42 paths. Five heads advanced again during follow-up, and their incremental windows added nine put events. None of those windows contained a new exact path event for the sample. The observations need a stable, validated fold before they can guide safe release.
- The [production-facing regression inputs](publication-hold-acceptance.md) now cover the same desired invariant against both engine test paths. The TypeScript dry route accepted the input. Its local-only execution reached tool promotion, waited for a 2,048 MB reservation and was cancelled before any test ran. The native fragment remains uncompiled. There is no deployed hold and no red or green engine result.
- Local native process 8288 still answered with a sub-second beat. The scheduler reported 15 registered workers without g1-m12, and the host continued to report hard disk pressure. No sync change, production source write, remote operation, or staged landing was performed.

## 03:58–04:03 UTC release prerequisites

- The [new tracked custody set](tracked-follow-up-0400.md) covers 35 files whose metadata changed since selected earlier verified custody. Independent rereading verified all 35 clone hashes and 5,528,558 bytes. Existing variants remain in their previous protected locations.
- A new managed local-only engine request, `20261227T035920885Z-43385-8q5lop`, waited on its 768 MB reservation and was cancelled before admission. It never executed the test and never offloaded a peer action. The prior dry-routing result and the synthetic model remain the only test evidence for the hold design.
- The cache dashboard reported about 13.5 GB under the unit-cache holder. This is utilization evidence and does not identify what can be freed while preserving active leases. The self-targeted cache-class dry run `20261227T035956588Z-47985-rtozqr` reached the tool promotion gate, waited to grow to 2,048 MB, and exited 130 after cancellation. No request or collection result was observed. No broad cache cleanup was run.
- A separate local unreferenced-CAS dry run `20261227T040229061Z-67493-8m96u4` was cancelled after the capacity wait exceeded 120 seconds. It had not started the dry run and established no safe reclaim quantity.

## 04:04–04:08 UTC release guard audit

The [source and helper audit](release-guard-audit.md) identified two independent requirements for release. The hold must reach every source-publication entry point before store writes or consumption of pending intent. A later replay must also have a receiver-side causal guard against peer changes racing its append. In the actual pure helpers, a novel sibling put inside the 900-second grace period passes the inspected ring and stale-writer predicates, while the strict helper would refuse its stale base and retain the peer's head. The strict helper was not found on the inspected runtime call chains, including the g1-server native source. Accepted blocker `g1-m12-1334` tracks that release gap. Synchronization stayed paused.

The [fold-query and hold draft](fold-query-patch-input.md) separates three interfaces: local observation, durable operator hold and causal release. Independent reruns passed 13 synthetic query cases with Ajv validation and 15 synthetic hold cases. These are fixture results and leave real engine execution open. Runs `20261227T040841941Z-892-n8z72m` and `20261227T040841905Z-890-by5y7j`.

## 04:09–04:18 UTC hold patch candidates

- The [native draft](native-hold-draft.md) and [TypeScript draft](publication-hold-typescript-review.md) now contain apply-checkable changes to real publication entry points and use the same local publication-hold record. They are unapplied patch inputs. Both require a cross-process transition fence. The TypeScript candidate also parks rebaseline while held, so the existing regression requiring held rebaseline completion is still unsatisfied.
- The [launcher draft](hold-launcher-draft.md) adds a guard before daemon selection and every managed spawn. An active hold requires a matching native executable and proven hold capability before startup. It refuses to fall back to a script. Fourteen isolated selector cases passed, and the proposed launcher syntax checked.
- Run `20261227T041755975Z-48859-8swfb5` checked all three candidates together without applying them. Applicability is against the local observed source alone. A fresh peer baseline query timed out, so the latest trusted fleet revision was not certified for these patch inputs. No engine build or runtime hold test was completed.
- The installed launcher lacks the new capability proof, and its normal fallback can start a script. Existing writers, activation acknowledgement, the actual held compare phase and receiver-side causal release all still require verification. The scheduler again reported g1-m12 absent. Live synchronization and installed services were left in their existing state.

## 04:18–04:27 UTC durable activation and restart

- The [TypeScript v2 candidate](publication-hold-typescript-v2.md) separates the exact folded-manifest and applied-register comparison into a read-only phase and adds an engine-facing diagnostic regression. Its route and syntax checks passed. It still leaves full rebaseline completion while held unresolved, and the original completion regression remains in place.
- The [native fence kernel](native-fence-draft.md) retains a held latch when the request is removed or cleared. Managed compile attempts `20261227T042100404Z-69278-nfuqgq` and `20261227T042251347Z-82812-ii7g5t` each exited 130 in capacity admission before the compiler started.
- The [revised native and launcher bundle](native-hold-restart-draft.md) adds an actual Rust daemon restart regression and an exclusive durable file latch adapter. The launcher selector passed all 18 isolated cases, including removal and clearing of the request while the latch remains. A separate scratch probe verified exclusive file creation and syncing on this Mac. The five patch inputs passed a combined applicability check. The real engine still needs compilation, a complete drained activation, the held comparison and strict causal release.
- The scheduler remained reachable with 16 registered workers and no g1-m12 registration. The local process was live at the start of this continuation, and disk remained under the host hard floor. No draft was applied or installed.

## 04:27–04:36 UTC owner-turn integration

- The same replica daemon, PID 8288, remained alive while local health briefly reported the store unreachable. A bounded read of the mounted bootstrap record then returned its 93 bytes in 0.179 seconds, and a fresh health observation returned to `store:ok` with the build agent waiting and shared-source trust unverified. No remount or restart occurred.
- The [owner acknowledgement and drain checks](hold-owner-receipt.md) now link receipt verification to the request nonce, artifact, durable latch, verified process identity and drained writers. Sixteen schema-backed receipt cases passed. A separate local two-process test verified that removing a scratch lock did not make its live writer safe to acknowledge, and that a restarted cooperating writer respected the persisted latch after request removal.
- The [native owner-turn draft](native-owner-turn.md) now checks the durable latch in the daemon-controlled turn even when deliberate sync-off is set. The [TypeScript v3 draft](publication-hold-typescript-v3.md) also consults the durable latch independently of the request marker. Its extracted parser checks passed. Original held-rebaseline completion, old-writer drain, a transition fence across all writers and receiver-side causal release remain required.
- The current native owner-turn, native daemon regression, TypeScript v3 and launcher v3 candidates passed a combined read-only applicability check, run `20261227T043735084Z-96710-5nrhbg`. No candidate was built as an engine or applied. A read-only ref check still found the advertised WIP tip at `50d29c53c111ca25e3ad8cdd60aba3915e9b435d`.

## 04:34–04:41 UTC native latch verification

- Managed Rust compilation of the extracted fence kernel and file-storage adapter completed in run `20261227T043437569Z-42442-seqfch`. The resulting binary SHA-256 was `0a6785a5126293642f0ceb903df5d3a4308e368d0bd0b920a39ccfb21a6bb880`. All four standalone tests passed in run `20261227T043806311Z-7002-3dakk8`, covering exclusive create-only latch persistence, reopen, invalid storage and unheld behavior. This compiled the earlier file-storage draft. The later owner-turn module and daemon regressions require separate verification.
- The current native rebaseline path reads the marker before lifting it and continues to use its contents during path disposition. Moving the lift ahead of a held return would discard persisted evidence about pre-marker edits and joining paths. Native caught-up logic also skips absent or unreadable origin heads. Keep the local rebaseline marker in place while held and distinguish any observation of local queue and compare progress from verified release eligibility. Source inspection run `20261227T044114540Z-23658-508bpk`.
- The exact later [owner-turn kernel and file-storage adapter](native-owner-turn.md) also compiled under managed capacity and passed all four standalone tests. Runs `20261227T043847401Z-11252-lqv74j` and `20261227T044243587Z-30710-zim83s`. Full daemon behavior and crash/transition coverage remain unverified.

## 04:42–04:48 UTC peer baseline, capacity and custody

- Two authenticated peer reads agree on the bytes of all 13 existing files touched by the current hold bundle. Seven match this worker and six differ. The proposed new fence source is absent on both peers. Run `20261227T044331317Z-36721-wlcs8g` witnesses their observed bytes. It does not establish an atomic folded-journal view.
- An independent [exact-context check](hold-peer-context.py) reread all six differing files from g1-server and verified each transport result against the pinned peer digest. Twenty-five contexts matched exactly, and seven were absent. The native publish and daemon, TypeScript, and launcher changes require reconciliation before a peer-based candidate can be tested. The check retained digests and context dispositions and left source files in place. Runs `20261227T044504026Z-49000-6q6m6l` and `20261227T044652836Z-63669-f3gb3f`.
- The local CAS preview completed and accounted for 12,806 protected blobs totaling 19,034,764,471 bytes. It returned zero unreferenced candidates and zero reclaimable bytes. Run `20261227T044338350Z-37460-athw3o`. The installed argument handler rejected the documented worker-cache `--within` option in run `20261227T044606859Z-58180-7s3wk2`. A separate targeted status query reported the declared local remote-execution-worker directory absent. No cache was removed.
- A fresh [tracked custody capture](tracked-follow-up-0446.md) independently verified all 48 newly observed or changed files. The source index digest was still `bd1c1e4b71f03b58054e7c0538032af1fb70784ec1e9fef273c0655a53edffcd`. The same daemon reported the mount `ok`, shared-source trust unverified and deliberate sync-off. No live hold, source patch or replay was installed.

## 04:48–04:52 UTC peer reconciliation and tested admission primitives

- The [peer launcher patch](hold-launcher-peer.md) reconstructs cleanly against its pinned peer bytes. Its patched module passed syntax validation and all 18 isolated selector fixtures. Its capability proof, owner drain and installation are still open.
- The [native peer audit](native-hold-peer-reconciliation.md) found a sliced publish round whose remaining paths must survive a hold, plus a persisted burst record written before append. The [TypeScript peer audit](hold-peer-reconciliation.md) found that the open-set wrapper writes store state before invoking its append callback and may write even with zero events. These are additional peer changes that must survive reconciliation and be covered by the same admission boundary.
- The [process-lock fixture](owner-transition-fence.md) compiled under managed Rust. Separate Rust subprocesses agreed with the Python probe on one-inode exclusion and reproduced concurrent ownership after replacement of the lock object. Managing the stable object and preventing older, noncooperating writers from running remain open.
- The [causal rejoin candidate](causal-rejoin-review.md) passed 16 isolated policy cases and the existing helper and event-order tests. Ajv validated the same cases independently. The policy still lacks a verified global cut and durable receiver-side decision in the real execution path.
- Exact-target scheduler doctor refused g1-m12 before dispatch and returned 16 registered workers in run `20261227T045030916Z-23467-gak63b`. The current installed readiness diagnostic reproduced the known bounded roster observation panic. The subsequent complete cache status reported no retired area. No cache eviction, Git mutation or live rejoin ran.
- A separate helper-lifetime fixture showed that a helper crash can release the lock while a detached writer continues to write. Run `20261227T045314902Z-39008-qc4elr`. Local status also returned the same native daemon PID 8288, supervisor PID 7995 and fresh local heartbeat. The live scheduler and shared-source trust remain the deciding readiness checks.

## 04:53–05:00 UTC live isolation and inbound evidence

- At 04:54 the host reported 14,530,621,440 free bytes and a direct local check found 14,544,687,104. The hard floor is 14,495,514,624 bytes. The local daemon and mount remained live while its build agent still waited for shared-source trust. Exact-target doctor again failed before dispatch, run `20261227T045358507Z-42637-aftutv`.
- The [runtime isolation audit](runtime-receive-only-isolation.md) established that startup ignores activity-write errors, but an alternate store setting does not enforce read-only behavior. The native follow path can attempt reassertion before recomputing receive-only. The public scratch self-check does not accept a permission-guarded store.
- The configured hermetic executor responds and resolves from fleet facts. Plain `repo remote-execution workers` auto-detects and advertises checkout operations, and follows a different authentication and admission path from the managed build agent. A manually supplied recovery property is not sufficient to prevent its checkout-property refresh from advertising more. No supported safe standalone enrollment of this untrusted checkout was established. No manual registration was sent.
- The [peer cut audit](peer-inbound-cut.md) directly inspected the server attestation and snapshot directory. The attestation contains a live-path digest and a separate informational heads digest, with no bound snapshot checkpoint. A scoped historical snapshot scan can recover exact claimed operations for 42 paths and their cursor vector while leaving that authority gap open. The bounded reader validates the full snapshot envelope, hashes the stream and retains only selected rows.
- Managed source-snapshot capture and implementation promotions completed for the existing real-engine hold regression. The precise run `20261227T045455049Z-51150-igxg7n` fell back to the local runner after fleet placement timed out and is awaiting the local test reservation.

## 05:00–05:06 UTC historical cut and real engine tests

- The [historical snapshot receipt](peer-inbound-cut.md) now records a full-file hash and schema-validated scoped rows. Its cursor vector is incomparable with the saved m12 checkpoint, moving ahead for the server and falling behind for ten other origins. The exact candidate path agrees with its earlier historical put. This strengthens provenance for that historical claim and rules out the snapshot as a current rejoin baseline.
- The [managed red regression and exact v3 overlay](publication-hold-typescript-v3.md) now have engine results. The unpatched source wrote unexpectedly in both held scenarios. The scratch-only v3 overlay passed the latch and register-read tests, while the original rebaseline completion assertion remained red. The production tree and live source queue stayed outside the test store.
- Free space subsequently fell to 12,548,636,672 bytes, below the hard floor. The store answered and the managed build agent continued waiting on source trust in run `20261227T050152731Z-8340-nc71a6`. No stage was landed or installed.
- The strengthened v3 test verified no outbound journal delta during inbound progress before the original held rebaseline completion failure. Run `20261227T050651995Z-40831-5o6l7j`. A further [tracked file capture](tracked-follow-up-0506.md) independently verified ten changed files. At 05:06 the native daemon and index were unchanged and sync was deliberately off. The executor reported 16 workers without g1-m12 and a responding cache in run `20261227T050704324Z-42122-e77j24`. The redundant exact-target doctor was cancelled before dispatch after that scheduler observation.

## 05:08–05:23 UTC staged native build and inbound conflict egress

- The [native owner-turn draft](native-owner-turn.md) is in a private ignored test stage with verified checkout bases. Its managed root lock regeneration succeeded at the Cargo layer and exposed a stage-lock path bug, now `g1-m12-1336`. The exact regenerated dependency row is in the stage, and the isolated offline Cargo run proceeded to real compilation. The compiler runner automatically reclaimed 1.9 GiB of stale local compiler cache.
- The [snapshot tail diagnostic](snapshot-tail-coverage.md) established exact boundaries and a stable raw event window for 22 covered origins. Two additional empty or zero-cursor observations explain why the full-inventory diagnostic refused. Both peer copies of the candidate local-edit path match the snapshot and the verified historical source event, and there is no newer event for that path in the covered window. The paused worker’s published head was byte-for-byte unchanged across three checks; its canonical position remained segment 110, byte 119,298. Current peer-source release still needs an authoritative causal fence.
- The [held inbound preparation prototype](held-inbound-prepare.md) passed scratch comparison and cancellation tests with actual worktree enumeration and file hashing. Its preparation avoids the normal publish walk’s litter sweep. No rebaseline completion is inferred from this test.
- A real [conflict regression](hold-conflict-egress.test.ts) verified that the TypeScript v3 draft still exported a losing blob and conflict ledger during inbound materialisation. The v4 egress review patch defers those specific routes, preserves local custody, and passes both held and unheld controls. The original held completion check remains red.
- The [v4 conflict egress review](hold-v4-egress.md) records the real v3 failure and the v4 held, latch, unheld and register results. Scope is limited to the exercised entry points.
- The isolated native stage compiled and ran two exact tests. Deliberate sync-off with a durable latch passed. The aged held-rebaseline scenario reached its startup/inbound completion deadline. The tool-managed isolated directory was gone after exit, leaving the combined predicate unresolved; the next fixture now reports its components separately. The live daemon, local index, sync state and published head were rechecked in run `20261227T052523333Z-87023-qkg0fb`.
- The configured execution scheduler answered with 16 registered workers, excluding g1-m12, and a responding cache in run `20261227T052555225Z-91329-2ds72l`.
- The [native conflict follow-on](native-held-conflict-egress.md) identified two inbound and four publisher egress call sites. Its current test input stops the two covered inbound operations before conflict-store writes and retains the pending queue. This is safe deferral of those conflicts, and completing their inbound work still requires a durable local-custody handoff. The follow-on was not in the compiled n5 stage.
- A further [tracked file capture](tracked-follow-up-0530.md) independently verified all 33 recently changed paths. The current native and TypeScript results stay limited to test environments and the live replica remains paused.

## 05:31–05:38 UTC native diagnostics and checked peer draft

- The isolated native stage now logs three separate deadline facts: whether the peer published a head, whether the held daemon received its bytes and whether the rebaseline marker was cleared. The original completion and custody assertions remain. The diagnostic Cargo rerun is live in its admission queue, inner run `20261227T053331482Z-15145-7dp4ix`.
- The updated [TypeScript peer candidate](hold-v4-egress.md) was reconciled against the exact peer file digests and reconstructed and parsed independently. It preserves peer open-set bookkeeping and checks the hold before the wrapper’s additional store effects. This is a review patch only and leaves the full runtime and owner fence open.
- The [held inbound readiness draft](held-inbound-core.md) separates local compare state from authenticated cut and custody evidence, leaving the marker untouched while the proof is incomplete. Its patch passed applicability and the managed Rust verification is pending.
- The [displaced inode scratch test](retain-displaced-inode.py) exercised regular file replacement on this host. A writer using its previous open descriptor could still save to the retained inode. A concurrent recreation won over the create-only peer install. The test did not simulate a crash, prove directory durability or demonstrate platform parity. Run `20261227T053409272Z-16966-np7yfj`.
- Live status remained deliberately paused, the store answered and source trust stayed unverified. Run `20261227T053726688Z-27782-k30ddl` read the existing rebaseline marker digest, verified the draft latch is absent from the live worktree and measured 16,623,845,376 free bytes.

## 05:38–05:47 UTC scratch verification and custody boundary

- The installed, unmodified `repo replica self-check --boot-seconds 12` passed a scratch daemon boot and transfer with a sanitized fleet environment. It did not exercise the held daemon or register the live worker. Run `20261227T053859016Z-36744-ykdxbr`.
- Independent Python and Node/AJV encoding agreed on the [historical typed witness](typed-witness.md) and its fixture. It binds the 42 typed path rows, snapshot digest and cursors to SHA-256 `94e096b3c9224e0700e33d8ed5753b2fe32ee0d9f0ed5068cd71cd0f48e37e6d`. Historical run `20261227T053906753Z-37537-fv22xk`, fixture run `20261227T053928265Z-39096-y3pn03`. This is an informational commitment without proof that a receiver accepted the fold.
- The [n5 fixture audit](n5-fixture-readiness-audit.md) identified an asynchronous startup ambiguity. The peer write can precede observed daemon readiness, and a background daemon error can appear as a generic deadline. It found no missing store input. Inner run `20261227T053331482Z-15145-7dp4ix` still reports waiting for memory.
- A separate n6 stage derived from the exact n5 base added the [conflict sink guards](native-held-conflict-egress.md) and regular-file custody tests. Creation run `20261227T054142298Z-52415-xj4ezw`. The stage's input predates the draft's new platform guard and has not been changed during the Cargo run. Outer run `20261227T054220749Z-59049-f8ljw6` refreshed the isolated overlay and is waiting for a compiler lane on disk. No Rust test in n6 has run.
- The [native custody review](native-held-inbound-custody.md) found unpinned parent paths, incomplete receipt validation, an intent-only crash that stalls unrelated paths, ordinary rename races and a separate change-set entry point. The [parent-swap test](custody-parent-swap.py) confirmed that an absolute path can move a file from a replacement parent even after the final file had been checked. Descriptor-relative movement stayed in the original directory, and reopening the replacement symlink with no-follow failed. The descriptor also stayed usable after its directory was detached from the logical path, so completion needs a reachability check and scoped parking. Scratch run `20261227T054547486Z-93632-k1lwyk` passed on macOS. An existing build journal helper implements no-follow descriptor-relative Unix operations and has a Windows sibling. Its private directory policy and API require review before using the same operation boundary for replica custody.
- The live check observed daemon PID 8288, supervisor PID 7995, deliberate sync-off, store health and unverified source trust. The published position stayed at segment 110, byte 119,298, with the same head and Git index digests. The initially false marker comparison in run `20261227T054722332Z-9877-adue0v` was a one-character typo in the expected value. Reading the previous receipt and current marker confirmed exact equality in `20261227T054727863Z-11028-730gv6`. The live check saw 15,827,513,344 free bytes and 16 scheduler workers without g1-m12.

## 05:48 UTC held release models and change-set review

- The [held release model](held-release-model.md) passed 11 cases and 8 traces in independently written Python and Node/AJV checks. The model holds across crash without a validated receipt, independently advancing winners, stale epochs, missing own origin and inadequate follower acknowledgement. It tests decision behavior over abstract evidence. The real owner and accepted-state transaction still needs an implementation.
- The [native change-set audit](n6-set-gate-audit.md) confirms the set gate runs ahead of the n6 singleton custody check. A per-set park must retain all queued members without pretending the set applied. Other singleton paths can proceed, while parked sets can still delay rebaseline completion. An active commit requires owner synchronization to stop crossing the hold boundary.
- The Windows private-directory helper already walks and pins directory components and rejects reparse points. Its publication operation remains path-based and its directory sync returns success without a barrier. Its current behavior cannot establish equivalent crash durability for custody. The Unix counterpart’s descriptor-relative operation is useful evidence for a boundary shared at the interface, and both platform-specific implementations would require direct race and crash tests.

## 05:49–05:53 UTC current fleet observations and custody

- A targeted scheduler doctor stopped before dispatch. It listed 16 registered workers, omitting g1-m12. Run `20261227T054943725Z-34563-28ktc4`.
- The fleet host reader now returns a fresh g1-m12 host record, age 24 seconds, state `free`, and `execution:null`. Store, power and scheduler sources answered. The host telemetry record and execution registration are separate. The mesh gate also answered with the same live replica PID 8288, `sync-paused`, and deliberate sync-off. It reported 15,576,887,296 free bytes against the fleet's 25,769,803,776 byte readiness floor. Its storage collector had no eligible cleanup after 84 passes. Mesh run `20261227T055213755Z-59496-dg7117`.
- The installed `why-not-ready` command still panics on the roster observation deadline. The live checkout has a reader that requires this field and its paired policy provides 15,000 ms. g1-server and g1-m01 returned an identical older reader and policy that neither requires nor provides it. This proves an observable source split and a failing installed reader, without identifying the exact policy embedded in its binary. Probe `20261227T055312360Z-70114-tpcko7`. The current snapshot is serving while a managed tooling freshness process is in flight. No additional promotion or daemon restart was requested.
- The [tracked follow-up](tracked-follow-up-0550.md) independently verified all 30 additional paths, totaling 724,696 bytes, in same-volume APFS custody.
- The [native set gate patch](native-set-hold.md) passed an exact old-base applicability check, run `20261227T055046920Z-44997-1sxzrj`. It parks a set before horizon, conflict and commit and repeats the check before staging. The stage inputs and live checkout were not changed. Activation still needs coordination across in-flight set commits and rebaseline needs an explicit parked-set policy.

- The [anchored custody boundary audit](native-custody-anchors.md) identified an existing cross-platform workspace interface for directory identity and create-only retained moves. Its current Windows sync behavior does not establish replica custody durability, and integration must retain the actual displaced inode if the original parent loses reachability.
- This ticket’s generated files account for approximately 107 MB of allocated blocks across 257 regular files. Clearing them would not meet the observed fleet storage deficit and would remove pending stage material. The managed runs remained waiting at 05:55 UTC, with n5 and the standalone Rust check waiting for memory and n6 waiting for a compiler lane on disk.

## 05:57–06:05 UTC installed policy diagnosis and positive scratch check

- The [installed readiness policy audit](installed-readiness-policy-audit.md) confirms the actual binary contains an older roster policy without the required deadline and three worker-read policy objects that lack `originMilliseconds`. Both values exist in the current checkout. The previous binary still reads the records and observed a 22-second heartbeat alongside a readiness record about five days old. Its reported historical stage failure is not live evidence of current setup.
- A [candidate preflight](fleet-cli-policy-preflight.py) passed six real binary-buffer fixture checks with independent Python and Node/AJV decisions. It rejected both the active native binary and the newest promoted Darwin arm64 artifact. The latest published Darwin arm64 record is withdrawn. This prevents using an older release as an apparent fix for the policy mismatch.
- The [standalone native readiness classifier](held-inbound-core.md) compiled after capacity became available and passed its Rust test. It checks that removing any of its 11 prerequisites prevents an inspected result. This proof applies only to the standalone classifier. Managed compile `20261227T053714853Z-26884-j95z6g`, test `20261227T060046358Z-45066-9n2l8g`.
- The n6 overlay obtained a disk lane and now waits for memory in inner run `20261227T055950882Z-75164-x1holi`. The n5 inner diagnostic `20261227T053331482Z-15145-7dp4ix` also remains live and waiting. The previously observed 2,560 MB grant belonged to another ticket’s scheduled build and was left under its owner’s control.
- The [anchored binary singleton draft](native-singleton-absent.md) found two existing workspace publication APIs that can replace a just-created target and instead prepared a no-replace design using the underlying workspace primitive. The scratch macOS oracle passed absent creation, concurrent creation and parent replacement. The Rust draft is uncompiled and requires a verified accepted event, owner fence and proof of no pending local deletion before it may be wired into the live follow path.

## 06:09–06:11 UTC native daemon and custody tests

The native n5 diagnostic compiled and failed only the combined completion predicate in managed inner run `20261227T053331482Z-15145-7dp4ix`. Its deadline reported peer head published and peer content received, with rebaseline marker still present. The retained scratch verified matching peer bytes, the original private local bytes, an empty held origin journal, and a durable held fence. The peer head contained one event at segment 0, byte 217. The held origin’s saved cursor for that peer matched byte 217. Its local compare record claimed completion with zero compared rows, and its convergence record already said `converged` while the marker persisted. Follow-up observations `20261227T060940789Z-79937-jme67n` and `20261227T060957910Z-81078-pbxma4`. No second boot ran in this test.

The n5 publisher returns immediately under the publication fence before either rebaseline lift route. The follow route does local comparison and inbound application while preserving the original marker. This explains how the held worktree can receive a file without completing the rebaseline. The compare record, convergence label and applied cursor do not alone prove a complete accepted cut or authorize lifting the owner fence. The required end-to-end completion test stays red.

Four n6 native Rust tests passed in inner run `20261227T055950882Z-75164-x1holi`. The real code preserved old-descriptor writes and the verified snapshot, left a concurrently recreated target untouched, restored an interrupted displaced inode only into absence, and refused to restore over peer content when the install receipt was missing. These are isolated custody tests for the pinned earlier n6 implementation. They are not an end-to-end or cross-platform custody approval.

Independent custody classifiers passed 17 expected outcomes and four malformed inputs in Python and Node/AJV. The versioned receipt schema also passed its valid chain and five invalid shape or binding cases. Runs `20261227T060835588Z-76120-wsoycm`, `20261227T060835585Z-76119-j3bpfa`, and `20261227T060835581Z-76121-7zk9jm`. These synthetic tests do not bind real filesystem observations or prove the recovery writer’s durable behavior.

After n5 became terminal, added a separate positive daemon test using the same actual runtime and source-journal checks. The new case requires peer receiving before and after restart, original private bytes, durable sticky fence and unchanged rebaseline marker. The original test still requires marker clearance. The initial fixture base check rejected a mistyped expected SHA. The stage copy, n6 copy and compiled overlay agreed on the true pre-edit input SHA `b357d5e46751e8cb0002732f87d506a059ce514640009f0e6d85d886dc424ed9`. The separate test was staged in `20261227T061124478Z-86642-uagk6r`, with fixture SHA `2912376a75cc718d7dbf157a3411080b747b2ed001a1b5abc1b78559d3fa6b4d`. The managed test started under outer run `20261227T061134880Z-87188-aohld9`. No live checkout file received the patch.

The separate held-restart test finished its overlay refresh and is waiting for compiler memory in inner run `20261227T061301836Z-93227-473nec`. Cargo’s managed storage policy reclaimed 794.4 MiB from 327 stale compiler-unit hashes in inactive lanes during admission. No local source was removed by the stage or the collector. The [tracked follow-up](tracked-follow-up-0612.md) added independently verified custody for 41 recently changed paths.

## 06:14–06:24 UTC held-edit custody and authority trace

- The [held-edit custody audit](held-edit-custody-0624.md) independently verified 62 newly recovered exact variants, for 89 of 91 distinct path/content pairs in the previously recorded local ledger. Two historical hashes remain unverified after checking protected archives, conflict bytes, loose shared blobs, exact document prefixes, local Git objects and retained native artifacts. Current live files stayed untouched.
- The [cut witness audit](n5-cut-witness-audit.md) identified no scoped production emitter binding an accepted cut to the local owner generation and complete follower acknowledgement. It read the retained n5 fixture and confirmed its `converged` record came after both hold request and durable latch, before any marker clearance. Current Rust and TypeScript convergence can label an empty or unrecognized remedy plan as converged. The state needs an explicit evidenced held or incomplete outcome.
- The [native attended-state draft](attended-state-n6.md) passed exact-base patch applicability and eight synthetic receipt schema cases. It prepares a reader and an intent-bound durable write shape without granting release authority. It is not compiled or staged, and still needs an authenticated verifier and anchored, crash-safe receipt storage.
- The restart regression remains live and waiting on the same managed handle. The current daemon is still PID 8288 and answered with a fresh heartbeat. Current host storage is below the fleet floor, and the cache ledger did not identify enough project-managed reclaimable bytes to reach the floor.

## Git index change and held restart at 06:27 UTC

The live Git index SHA-256 changed from the earlier observed `bd1c1e4b71f03b58054e7c0538032af1fb70784ec1e9fef273c0655a53edffcd` to `aa9de89d3e20e0ff6d26f8d3ce409a1af7476c5bfe2a76ab35922b6818a09851`. The current index had no active index lock at observation and was cloned and rehashed with HEAD into `~/.local/share/semio/replica-recovery/g1-m12-20261227-git-index-0625`. The earlier preserved index, captured before the later digest observation, has SHA-256 `50ad15152a05773a0ea9e2b7c71a8ba1141b0c5af6ede79e6b0f54e7db6549de`. The reported staged-content comparison uses these two protected endpoint copies rather than assuming bytes are available for the intervening digest. Runs `20261227T062540284Z-96336-g7y834` and `20261227T062608244Z-2365-ef8kds`.

The [index verifier](verify-git-index-custody.py) checked both version-two index checksums and compared all 382,934 staged entries. Each path, stage, mode and object ID matched. The assume-valid flags and tree extension matched, one file-stat record differed, and untracked-cache and fsmonitor extensions differed. Git independently returned identical staged rows for the 65 unpublished-ledger paths. Synthetic verifier case `20261227T062720834Z-14158-8dhq6a`, raw-index scan `20261227T062726659Z-15382-ud42rj`, independent Git query `20261227T062739988Z-18926-ab8jwn`. No Git mutation or index restore was requested or performed. The live synchronization switch, source-trust state, published head and existing rebaseline marker still matched the prior verified values.

The separate native n5 restart scenario passed in managed run `20261227T061301836Z-93227-473nec`. It ran two isolated daemon boots with a sticky publication latch. The held receiver received peer files before and after restart, kept its private file and original rebaseline marker, and produced no source journal output. The original completion scenario stays red. This is validated scratch restart behavior with the marker retained, not an accepted cut, completed rebaseline or live rejoin.

The 06:28 UTC follow-up reconfirmed the local WIP ref, unchanged HEAD `f7277870b18d964408cebef473913eea67e1f6ed`, unchanged tracking ref, and an exact match to the newly preserved Git index. Live sync remained deliberately off and source trust unverified. Run `20261227T062830122Z-34442-qvlb0w`. The configured scheduler answered and still listed 16 registered workers without g1-m12, run `20261227T062836431Z-36585-6pu5tz`.

## 06:29–06:42 UTC actual readiness records and peer source preparation

- Direct mounted-store reads observed `retired:false`, a fresh sidecar record with `gate.parked:true`, `build-agent:waiting` without a PID, and the attestation’s `publishGround:unsealed`. The current shared readiness record still names the previous installed generation and has `ready:false`, `state:waiting`, a stale dependencies stage and a recorded native-stage refusal. Independent [AJV validation](fleet-readiness-record.cjs) accepted its exact bytes against the current Status schema and measured age 430,750 seconds. Runs `20261227T063348880Z-39430-whkawk`, `20261227T063407176Z-44482-oh4u0k`, and `20261227T063432236Z-49213-g5rymk`. The [admission audit](fleet-admission-audit.md) separates resource and placement gates from fresh host telemetry.
- The [peer native reconciliation](native-hold-peer-reconciliation.md) now includes two exact-source candidates with strict reconstruction receipts. The historical publisher patch preserves held round ownership and pending paths. The historical daemon patch preserves peer scheduling and prevents fresh outbound or execution work being admitted through the held turn. The source cut and prior-owner fencing requirements remain. Syntax validation is queued under managed run `20261227T064036103Z-18581-k1j7e5`.
- The test-only [attended-state module](attended-state-n6.md) was placed in the already verified n5 stage without the runtime inspection hook. Staging run `20261227T063043443Z-77066-2mfroz`. The native filesystem restart, create-only and truncation test has reached a compiler lane and is waiting for memory in inner run `20261227T063723371Z-81762-wbzpo0`. It must not be used as evidence of accepted authority.
- Scoped peer reads for the two historical custody gaps returned no verified bytes. The current CLI calls timed out and the retained native reader returned no validated gate response. A follow-up through the typed repo mesh tool was cancelled after remaining unresponsive. Those outcomes leave the peer copies unknown. The local verified archive remains at 89 of 91 recorded variants.

## 06:45 UTC private workflow verification

The [private workflow scope scan](private-workflow-scope.py) verified the ten archived Git ignore rules and checked 188,283 physical checkout directories, excluding repository Git metadata and replica cache. It found no currently matching private paths and reported no traversal errors. In a separate Git read-only query, none of 30 synthetic root and nested paths were ignored under the current configuration. All 30 were ignored when the same command used the verified rule archive as a temporary per-invocation excludes file. Runs `20261227T064504019Z-66079-xjxdhu` and `20261227T064537450Z-70574-dm8d1g`. The current checkout otherwise retains an unchanged one-line local excludes file. No Git configuration was changed. The historical clearing behavior still needs to preserve private rules before publication can safely resume, including when private workflow state appears later.

Live recheck `20261227T064518085Z-68555-4scj36` matched all three pinned digests and observed the store answering, source trust unverified, persistent deliberate sync-off, and 16,420,319,232 free bytes. The two compiler checks stayed live in the recorded run handles.

## 06:49 UTC completed native and TypeScript checks

- The actual Rust crate test `attended::tests::restart_and_truncated_record_fail_closed` passed against the test-only n5 stage in managed Cargo run `20261227T063723371Z-81762-wbzpo0`. It covered restart, create-only storage and rejection of a truncated receipt in its scratch filesystem. The crate compiled 70 additional tests without running them in this command. No receipt inspection hook or release authority was installed.
- Rust nightly parsed the exact reconstructed historical publisher and daemon candidates in managed run `20261227T064036103Z-18581-k1j7e5`. Parsed candidate SHA-256 values were `837922e6d8b57f27ff04fedcb2dc64c9beacc6ca42072d533092c6216d730e4b` and `22a609626c99bac6a04e90fda74f8cc20044532d1fcdefef501e5fa415ff4ce3`. This was a crate-root syntax check. The current accepted peer base, linking and runtime behavior of this pair remain unverified.
- The [wired convergence candidate](converge-observation.md) passed 11 AJV decision-model cases and exact applicability. The [isolated Bun engine probe](run-converge-wired-probe.py) then ran `createConvergeV1` from patch SHA-256 `666d88e229823e896abe8cf11cfd2db8f23f64a1927f741c56d2a71e7f40165d` with scratch ports. A held observation stayed held even when given a port that authorized clearing. Fresh discrepancies stayed waiting both when authority denied clearing and when the authority port threw. All three kept the requested remedy visible and unhealed, recorded no false convergence and made zero clear calls. Clean complete observations still converged. Run `20261227T064947907Z-93047-chp78q`. This covers the TypeScript engine; the Rust convergence changes and production callers still need execution verification.
- Release still requires a positively authenticated accepted source cut, an exclusive native writer handoff, current readiness and verification of the preserved custody gaps. Live synchronization, Git state and the shared journal were left in place.

## 06:52–06:54 UTC incremental custody and Rust convergence stage

The [latest tracked-file archive](tracked-follow-up-0652.md) preserves 33 current versions over 846,548 bytes with separate SHA-256 verification. The exact live Git index, rebaseline marker and published local head still match their pinned digests. Source trust remains unverified, live sync remains deliberately off, and measured free capacity is 15,876,972,544 bytes, below the fleet readiness floor. Live check `20261227T065401795Z-11518-qh6dxv`.

The first isolated convergence crate run was cancelled before compiling because its stage carried the earlier daemon draft's modified Cargo.lock. The corrected [stage driver](stage-converge-rust-test.py) reconstructs the exact reviewed Rust crate core, schema, tests and fixture while inheriting the existing workspace lock. Stage preparation `20261227T065431062Z-14523-yvdj5s`; managed Cargo test run `20261227T065431165Z-14504-f9xgbk` is waiting for capacity. The daemon caller and live fleet are outside this run's scope.

The scheduler again listed 16 registered workers with g1-m12 absent. The directly read shared readiness record matched its previous bytes, remained false, and was 431,980 seconds old. It still validates against the current Status schema. Runs `20261227T065501693Z-18047-59gwas` and `20261227T065501693Z-18046-ztl3jt`.

## 06:55–07:01 UTC current inbound debt and writer handoff

The [current peer debt report](live-peer-debt-0701.md) observed 11 behind peer positions, ten equal positions and one missing peer head. Independently verified raw records show 98 peer puts on 13 held paths. Two exact-base fixture changes pass schema validation together and fail when mixed across versions. Their journal records lack a change-set binding, so a safe rejoin cannot infer an atomic update from the two separate raw records. The shared gate remains parked and unsealed.

The [native owner-drain audit](legacy-owner-drain.md) pinned the actual lock, reader, process-identity and daemon sources. A bounded scratch run showed that the compiled native lock can coexist with a noncooperative writer that still writes. Kernel process birth and boot data were usable for the owned test process, and unproven observations kept the probe fail-closed. No supported production writer drain or launch exclusion has been proved.

The [fresh reclaim audit](fresh-reclaim-audit.md) bounded initial compiler and stale-ticket cleanup categories at zero eligible items. The full preview was cancelled while waiting on memory and did not verify overall reclaimable capacity. The isolated Rust convergence test `20261227T065431165Z-14504-f9xgbk` was still live and waiting on promotion memory at the latest poll. No live repair, source publication, Git mutation or cache deletion was performed.

## 07:02–07:08 UTC set custody failure and batch gate

A [native change-set audit](set-crash-custody-audit.md) identified blocker `g1-m12-1337` and reproduced its operating-system failure in scratch. After exchanging a target and the staged file, a failed move to undo can leave the prior local file under a staged name that cleanup deletes. The exact Rust filesystem extraction is queued for memory. Strict inspection found no pending set commits or residual entries in the current local set custody directory, with independent verification of the 8,108 ledger rows.

The [pair batch diagnostic](peer-pair-batch.md) verified both local preimages and denied a live proposal because the peer events are not bound to a common accepted cut. The real publisher planner grouped the pair in one quiet window and omitted marks across separate windows. That explains a gap in the available raw records without proving the old writer's actual timing or conferring approval. The pair remained untouched.

A fresh scheduler query still returned 16 registered workers with g1-m12 absent. Disk free space measured 14,801,752,064 bytes, still below the readiness floor. The current Git index, rebaseline marker and published head matched their pinned digests. The exact shared readiness record remained false and validated against its current schema. Runs `20261227T070844689Z-34127-9ed6mz` and `20261227T070844688Z-34126-yvxfuw`. Both isolated compiler handles are waiting for managed memory.

## 07:09–07:14 UTC preservation draft and fresh custody

The [native custody draft](set-custody-native-review.md) passed exact-base applicability and its independent macOS filesystem oracle preserved all expected bytes across three stage, undo and late-target collisions. It does not yet have a Rust compile result or integrated recovery. The [TypeScript runtime regression](set-custody-ts-fault.md) executed the current commit function and reproduced two additional stale-stage and undo collisions. The [adjacent artifact audit](adjacent-set-artifacts-audit.md) observed no matching stage artifact in 163,110 scanned physical checkout directories within its scope.

The [new tracked file archive](tracked-follow-up-0714.md) independently verified all five changed files over 4,032,823 bytes. The current native catalog still had the previously withdrawn newest Darwin entry and the previously validated-but-incompatible promoted binary. No replacement was installed. Native catalog read `20261227T071355015Z-76373-bv3pmt`. The two existing isolated Rust compiler reservations remained active.

At 07:15 UTC the live store gate remained parked and the source remained unverified. The Git index, existing rebaseline marker and published head again matched their exact pinned digests. The five new archive versions supplied no match for either outstanding historical custody digest. Run `20261227T071536101Z-90096-7uofct`.

The managed disk governor reported hard pressure with 14,496,292,864 bytes free, run `20261227T071546536Z-91641-e0a1qb`. I cancelled both task-owned isolated compiler reservations before they could add build outputs. The convergence crate attempt `20261227T065431165Z-14504-f9xgbk` reached the Cargo capacity queue and exited 130. The baseline change-set fault compile `20261227T070513886Z-5809-tsp5tc` remained in command capacity admission and exited 130. Neither compiled a test, and no other work was interrupted. The exact stages and test inputs are retained.

The [TypeScript exact-base custody candidate](set-custody-ts-candidate.md) passed Bun scratch checks for occupied staging and undo paths, a late target and repeat-attempt refusal in `20261227T071539763Z-90442-icqtel`. It only reserves and stages; actual install, durable recovery and owner fencing are still required. The native draft has separate macOS filesystem evidence and no compiled result. Neither draft is live.

At 07:16 the build-agent sidecar still waited without a PID. The only other writable mounted filesystem observed under `/Volumes` was the shared fleet store. No independent local volume for test or build placement was discovered. Runs `20261227T071621689Z-96525-sbu1zd` and `20261227T071640450Z-98834-3m5vgu`. The fleet store was not used for scratch.

## 07:17–07:25 UTC verified collector limits and archived source search

The [hard-pressure report](hard-pressure-reclaim-0725.md) found two current terminal automatic passes that reclaimed zero bytes. The local read-only repository-partitions preview estimated 760,197,120 bytes in one rebuildable products image. The repository watermark calculation proves that even taking the full estimate would leave the host in hard pressure because of hysteresis. No cache image was removed.

The advertised remote WIP tip, local Git index, rebaseline marker, published journal head and shared readiness record all matched their pinned evidence. Live sync remained deliberately off. A bounded archive search verified eight historical Git objects for the two outstanding custody paths; no exact SHA-256 matched either recorded version. No source was fetched into the Git object store or installed into the working tree. Runs `20261227T071736898Z-7270-4ef4ht`, `20261227T071736898Z-7271-uskcwm` and `20261227T071937238Z-24674-at2dhh`.

## 07:26–07:34 UTC remote placement and protocol roster correction

The scheduler had 16 registered macOS arm64 workers. Fourteen advertised recovery serving, of which twelve were idle, and two had no serving property. g1-m12 was absent. The [exact-stage route audit](exact-stage-remote-route.md) found no worker advertising the qualified retained-Rust contract and no accepted immutable held slot for the prepared stages. The [recovery admission audit](recovery-only-registration-audit.md) distinguishes tools and doctor placement from source fencing and explains why a directly registered worker is not an authorized isolated recovery route. No peer compute job, source upload or worker registration was started. Scheduler observation `20261227T072737175Z-90161-bdq7r8`.

The [protocol roster audit](protocol-retirement-audit.md) reproduced blocker `g1-m12-1338` against the real lifted retirement record. A TypeScript draft passed eight Bun and independent AJV checks and exact-base applicability. It classifies the lifted record consistently with its Boolean and retains conservative behavior for missing or invalid roster observations. This is a staged candidate with no effect on operational park, publication hold or scheduler registration.

The fresh warden pass completed with zero bytes reclaimed and hard pressure, with 14,063,665,152 bytes free at observation and 104 futile passes. The live sync switch remained off and the published journal head retained its exact pinned digest. Run `20261227T073409616Z-42627-vehht0`.

At 07:36 the revised TypeScript roster candidate kept fresh parked readers in compatibility negotiation, following the native evidence that a park marker is not a universal fence. All four repository protocol tests passed in reconstructed scratch, and the revised TypeScript and native review patches each passed a read-only applicability check. Native compilation remains pending on a host with suitable capacity. The live state and published head were left unchanged.

## 07:37–07:42 UTC shared park boundary and current preservation

The [shared park audit](park-switch-audit.md) confirmed blocker `g1-m12-1339`. A malformed or inaccessible shared marker can be treated as absence by the TypeScript switch, and the native loop does not consult the shared marker on the inspected entry points. The exact TypeScript review draft passed eight Bun/Python filesystem cases and all three existing park command tests in reconstructed scratch. The native design covers the pre-open, active, retired and restart paths and passed a ten-case decision model; it remains an unwired observation design. Neither draft is a verified writer fence or running on g1-m12.

The [tracked-file follow-up](tracked-follow-up-0741.md) preserves four additional current versions over 4,052,799 bytes, independently rehashed. The current Git index, rebaseline marker, published head and readiness record still match their pinned digests. Source trust remains unverified and the deliberate local sync pause is still set. The latest host sample showed 13,252,218,880 bytes free under hard pressure and a completed automatic pass that reclaimed 2,211,840 bytes. Runs `20261227T074127803Z-8599-99jt3y` and `20261227T074204290Z-14631-r5edux`.

The next automatic pass finished with 143,360 bytes reclaimed, restoring no usable readiness margin. The governor recorded its 106th futile pass and 13,223,514,112 bytes free under hard pressure. Run `20261227T074242560Z-21736-qqxviu`.

## 07:43–07:50 UTC cross-runtime writer lifetime

The [physical owner audit](physical-owner-fence-audit.md) identified the repository's existing in-process TypeScript kernel-lock backend and verified two-way contention with the pinned Rust test executable. The lifetime draft retained the lock through real completion after close and kept a detected inode substitution invalid for the current epoch, even after the original inode was restored. The live daemon PID, process birth and boot values were independently matched. Its kernel-reported fleet-entry executable path still held the known native bundle. There is still no production writer-generation receipt or proof all older writer routes have drained.

Live synchronization remains off, the build-agent waits without a PID, and the index, rebaseline marker, published head and readiness digests still match the pinned values. The native warden remained at hard pressure with 13,068,288,000 bytes free and zero additional bytes reclaimed in its latest completed pass. Run `20261227T074813691Z-87667-029bgd`. The scratch tests did not alter either worker's source.

## 07:43–07:52 UTC cross-runtime writer lifetime

The [physical owner audit](physical-owner-fence-audit.md) identified the repository's existing in-process TypeScript kernel-lock backend and verified two-way contention with the pinned Rust test executable. The lifetime draft retained the lock through real completion after close and kept a detected inode substitution invalid for the current epoch, even after the original inode was restored. A combined scratch park and drain trial confirmed that the contender entered only after the previously admitted asynchronous write completed. The live daemon PID, process birth and boot values were independently matched. Its kernel-reported fleet-entry executable path still held the known native bundle. There is still no production writer-generation receipt or proof all older writer routes have drained.

Live synchronization remains off, the build-agent waits without a PID, and the index, rebaseline marker, published head and readiness digests still match the pinned values. The native warden remained at hard pressure with 12,936,220,672 bytes free and zero additional bytes reclaimed in its latest completed pass. Runs `20261227T074813691Z-87667-029bgd` and `20261227T075149253Z-26892-h2h8sh`. The scratch tests did not alter either worker's source.

## 07:53–07:59 UTC journal extent preservation

The [closed journal extent audit](journal-closed-tail.md) reproduced the production TypeScript journal discarding 113 unclassified bytes beyond its head and recorded fleet blocker `g1-m12-1342`. A recovery-only scratch patch passed all seven Bun cases with the repository physical lock backend, including byte-for-byte preservation of the segment and head on rejection. The native audit identified the store mutation entry points outside its journal append API. The patch remains isolated and fleet publication stays paused.

The [08:01 index custody check](index-custody-0801.md) preserved both raw index versions after observing a digest change. Git parsed 382,934 identical staged entries across the two copies. A direct shared-store read reconfirmed the pinned g1-m12 head.

## 08:02–08:06 UTC staged object verification

The [staged object custody report](staged-object-custody-0806.md) accounts for 6,573 staged differences from local HEAD. All 4,108 distinct staged blobs were independently recovered and rehashed from the preserved Git object archive, without reading blob bytes from the live object database in that check. The fresh local and scheduler observations still show deliberate sync pause, unverified shared source and no g1-m12 scheduler registration. The peer observation did not establish an authenticated cut.

## 08:07–08:09 UTC peer overlap and bounded prefix verification

The [staged and peer journal comparison](staged-peer-overlap-0809.md) independently verified 3,558 raw peer puts touching 403 staged paths. These include peer content distinct from the actual archived staged bytes on 393 paths and peer puts on ten staged deletions. Replaying a staged tree would act on paths with verified peer activity. A third raw index version was preserved and still has the same 382,934 staged entries. The [isolated prefix verifier](cut-prefix-review.md) passed 12 cases and has no live integration or authority to accept a cut.

## 08:10–08:15 UTC build-agent admission boundary

The [build-agent admission audit](build-agent-hold-0815.md) reproduced why a cold build-agent stays waiting while synchronization is deliberately disabled. It also showed the stock supervisor adopting an existing exact-process worker and renewing its lease while held. Blocker `g1-m12-1343` records the remaining live task-admission check required before transferring an existing worker. The live build-agent still waits without a PID. Source verification, the native candidate and host capacity remain separate gates.

## 08:18–08:21 UTC current-file custody refresh

The [tracked follow-up](tracked-follow-up-0818.md) preserved eight current tracked-file versions. The [untracked follow-up](untracked-follow-up-0821.md) preserved another 870 Git-visible files and independently verified all archive and current source digests. Source trust and the live publication hold still prevent rejoin.

The [bounded storage audit](reclaim-bounded-review.md) did not establish a safe reclaim scope large enough to leave hard pressure. Its ordinary MCP cache-status query unexpectedly promoted a local sealed implementation snapshot and stored 4,993 file contents. Blocker `g1-m12-1345` records this side effect. No collector was invoked by that query, and no custody or cache content was deleted during the audit.

## 08:25–08:30 UTC active native selection check

The [current native eligibility audit](native-selection-0830.md) invoked the real bounded read-only selector against current records and the exact installed identity. The selector preserves the locally newer executable, while fresh byte preflights reject both it and the sole promoted candidate. Named peers report the same source generation as that promoted payload. This leaves no qualified replacement among the observed records. The native self-check hook and the currently visible crate dependency boundary were mapped for the candidate repair.

The [stored-only cache-status candidate](stored-cache-candidate.md) also passed the real trampoline in isolated cold and warm fixture workspaces. Cold status refused without bootstrapping. Warm status used the stored source after a live fixture edit, with no promotion or refresh. The candidate remains ticket-local.

## 08:33–08:38 UTC native gate evidence

The [native gate audit](native-gate-evidence-0838.md) reproduced false green qualification when staging byte-identical input and opened blocker `g1-m12-1346`. A ticket-local JavaScript repair now requires explicit readiness-policy evidence. Ten real scratch cases and the independent SQLite model passed. Both the JavaScript and initial native reader-owner patches passed read-only applicability checks. The new native binary is unbuilt and the repair is undeployed.

## 08:39–08:43 UTC combined native qualification

The [combined qualification candidate](native-qualification-combined-0843.md) reconciles the native and JavaScript consumer checks and the producer evidence in one exact-base patch. Eleven wire cases passed through the JavaScript runner with an independent schema check. Local Rust admission still refused to run even the queued capability query, which was cancelled, and the fleet advertises no qualified exact Rust runner. The live worker remains held and the current source cut remains unverified.

## 08:44–08:50 UTC recovery checkpoint authentication

The [authenticated checkpoint verifier](recovery-checkpoint-verifier-0850.md) passed signed scratch receipts, concurrent replay rejection, and nine exact snapshot-byte cases using the repository identity implementation. The actual live registry verified g1-m09 and g1-server against matching existing public pins. No authorized current fleet-wide checkpoint or positive empty-head evidence for g1-m09 has been issued, so the protocol remains isolated and synchronization stays paused.

## 08:59 UTC — Signed checkpoint and cut verification

The integrated scratch verifier passed with 23 synthetic origins and rejected a missing explicit-empty origin and changes to signed head or terminal segment bytes. Live sync remained deliberately paused, the local index and published head digests matched, and the scheduler did not list g1-m12. [Verification, limits, and live readings](recovery-cut-evidence-0859.md).

## 09:02 UTC — Checked native build overlay

The [native qualification overlay](native-overlay-0902.md) materializes all 11 reviewed files under the ticket’s ignored output directory. Their live preimages and actual differences were checked independently. The new ARM64 inventory showed no replacement and managed headroom remained too low for the known Rust admission. The worker remains paused.

## 09:11 UTC — Live sizing and journal companion evidence

The [bounded catch-up sizing audit](recovery-window-sizing-0911.md) measured the physical span in 37 files. Whole retention across the same lagging origins exceeds the proposed verifier byte budget. Ten observed filesystem companions are refused by the strict recovery verifier and handled inconsistently by current journal readers. Blocker `g1-m12-1347` was recorded. The [producer audit](native-producer-route-0907.md) identified the group server release path and the still unresolved pre-promotion canary. Live synchronization remains paused.

## 09:20 UTC — Canonical journal reader repair and refreshed Git custody

The [reader repair verification](journal-segment-readers-0920.md) reproduced the companion-file stall, passed the targeted regression and 42 existing tests in scratch, and verified the format of all ten previously observed companion digests. The changed raw Git index was preserved. Both independent comparisons returned 382,934 identical staged entries and isolated the difference to the filesystem-monitor extension. The published head still matches and sync stays paused.

## 09:26 UTC — Signed journal companion evidence

The [signed companion check](checkpoint-signed-companions-0926.md) connected the filesystem companion inventory to the recovery signature and verified a 23-origin, ten-companion scratch cut. Independent checks and the bounded live publication refresh passed. No qualified replacement or source cut was established for g1-m12, and live sync remains paused.

## 09:33 UTC — Signed catch-up proof and local checkpoint custody

The [catch-up and custody report](checkpoint-catchup-and-base-0933.md) records end-to-end checks for the earlier journal window and the protected exact local checkpoint and WAL. The archive independently reopens with the same 23 observed local cursor positions and all 42,324 queued rows retained. The live replica stays paused and the authoritative fleet cut remains pending.

## 09:44 UTC — Held queue census and private Git custody

The [queue and custody report](held-queue-custody-0944.md) accounts for all 42,324 preserved rows. It identifies 905 content or operation conflicts with the staged index, verifies the exact local-origin private ref values and their immediate Git objects, and records the recovery isolation dependency as blocker `g1-m12-1349`. The live replica stays paused.

## 09:50 UTC — Working variants and historical queued content

The [overlap custody report](held-queue-working-custody-0947.md) verifies private copies of 904 working files. The working state differed from both staged and queued at 873 paths, including two absent observations. All 900 distinct historical queued put payloads across the overlaps were also verified on the mounted store. No live apply or source verification occurred and g1-m12 remains paused.

## 09:59 UTC — Conflict ledger and later raw event observations

The [conflict ledger audit](held-overlap-conflict-ledger-0959.md) compares all 906 preserved overlaps with the digest-pinned historical snapshot. A separate bounded journal read found later raw content differing from the held queue on 330 paths. All rows remain deferred pending an authoritative cut, and live sync stays deliberately paused.

## 10:07 UTC — Held receive admission

The [receive admission report](held-receive-admission-1007.md) records exact snapshot row checks against a signed scratch cut, the pinned 906-path conflict inventory and a staging-only admission gate. The live index, recovery marker and published head matched their preserved hashes. Sync stays paused and g1-m12 is still absent from the scheduler.

## 10:19 UTC — Held blob census and deletion custody

The [complete blob census](held-blob-presence-1019.md) located all 40,397 held put payload names at their recorded lengths. The [framework deletion audit](held-framework-delete-custody-1018.md) preserved 92 working files and expanded the hold inventory from 906 to 1,021 paths. The verified native stage, authoritative cut, and safe enrollment remain outstanding.

## 10:29 UTC — Held integrity and native alternatives

The [content verification report](held-blob-integrity-1029.md) records 6,981 matching queued payload digests across more than 3.17 GB, resumable receipt groups and fresh Git evidence. The four known native artifacts failed the embedded policy checks. A separate deletion audit added 309 locally archived working files. Content scans continue, and live rejoin remains open.

At 10:32 UTC the payload scan had verified 13,120 digests across more than 3.26 GB and remained active. The signed scratch-cut checks passed the [expanded 1,375-path exclusion inventory](held-combined-exclusions.md).

## 10:38 UTC — Current working variants affected by held puts

The [working delta audit](held-queue-working-delta-1038.md) found 1,170 more queued puts that touch Git-visible working changes. They extend the signed scratch-tested exclusion inventory to 2,545 paths. Local native overlay preimages still match the 11 pinned inputs.

## 10:42 UTC — Current boundary for every held queue row

The [boundary census](held-current-boundary-census-1042.md) accounts for all 42,324 rows. It identifies 13,663 deferred or excluded rows and 28,661 awaiting an authoritative cut and preimages. It also records 1,047 newly preserved current working files and the signed scratch checks for exact journal-event evidence.

## 10:50 UTC — Complete held queue content audit

The [completed content audit](held-blob-integrity-complete-1050.md) verified all 40,397 mounted-store payloads against the held checkpoint inventory, totaling 3,404,569,398 bytes. The exact receipt is in private custody and independently reconciled. The current scheduler still excludes g1-m12, and authorized cut and native readiness remain unresolved.

## 10:58 UTC — Peer evidence for protected put working variants

The [additional put evidence audit](held-new-put-peer-evidence-1058.md) reconciled the held register, queue, working custody, historical snapshot and later raw observations for 1,047 paths. It verified all 495 peer-observed payloads outside the held queue receipt. The scratch issuer round trip now works with explicit context, but no authoritative live cut, native qualification or safe enrollment was observed.

## 11:04 UTC — Active control plane and native admission boundary

The [live control-plane check](held-live-control-plane-1104.md) verified the local status socket, current identity and observable host presence. Execution remains absent from the scheduler. The native stage lacks a safe funded overlay route, and the open ticket footprint cannot address the disk threshold gap.

## 11:11 UTC — Installed and promoted policy field mismatch

The [field-level audit](native-policy-field-gap-1111.md) found the same omitted roster and worker-read fields in the exact installed and promoted binaries. The evidence explains the roster panic and identifies which actual reader documents require digest-bound qualification.

## 11:15 UTC — Private issuer request and exact policy model

The [live evidence handoff](held-live-issuer-handoff-1115.md) records the unsigned, private request bound to the held checkpoint and current local state. The native attestation model now covers four actual policy reader owners. Neither a live cut nor a qualified native stage was established, and the worker remains outside the scheduler.

## 11:27 UTC — Native owner evidence and trusted expectation

The [attestation integration candidate](native-attestation-integration-1127.md) composes the owner producer and supervisor evidence layers against 16 exact live preimages. The signed scratch expectation, wire schema and negative cases passed. The Rust execution and promotion call sites still require an authenticated production provider.

## 11:37 UTC — Native fault isolation and server cursor comparison

The [native attestation integration candidate](native-attestation-integration-1127.md) records the applicability check, the post-replacement rollback fault, and the verified local ARM64 compiler version. The [server cursor comparison](server-cursor-telemetry-1137.md) found an additional unsigned `w1` observation and the existing zero-position g1-m09 observation. The protected Git refs and marker digests still match, sync stays held, and the remote execution endpoint still has no g1-m12 registration.

## 11:42 UTC — Revised rollback and peer-preserving rehearsal

The [superseding native candidate](native-attestation-integration-1127.md) passed local applicability, signed scratch policy checks and injected rollback tests. The [peer preimage report](native-composite-peer-preimages-1142.md) verifies four observed payloads and an in-memory reconciliation that preserves unrelated peer content. The [server telemetry comparison](server-cursor-telemetry-1137.md) still leaves authoritative origin disposition pending. Native Rust deployment and safe execution enrollment remain outstanding.

At 11:43 UTC the remote execution endpoint was reachable with 14 registered workers, zero g1-m12 registrations and zero advertisements for the exact retained Rust lane. The local sample still showed deliberate sync-off, no source verification timestamp and an unchanged index digest. The disk governor remained hard with 11,406,983,168 bytes free. The local integrity sample is run `20261227T114320623Z-46235-etdn8a`.

## 11:52 UTC — Group-server source verification and updater completion

The [group-server source and artifact audit](server-native-policy-cut-1152.md) verified the additional binary and ruled it out against both observed policy sources. The group server's worker timeout and roster schema currently differ from this checkout. The [updater completion candidate](native-updater-completion-1148.md) covers a stale asynchronous pass observed on identical local and server source, and the [custody audit](native-stage-custody-audit.md) exercises the broader install boundary. New blocker `g1-m12-1355` is attached to this ticket. The [exact build ingress audit](native-exact-ingress-recheck-1144.md) found no admissible retained cut or overlay. The execution endpoint reported 14 workers, none under g1-m12 or advertising the exact retained Rust lane. Disk remained hard at 11,549,892,608 bytes free.

## 12:03 UTC — Public identity, peer binary and object custody

The [admission and custody report](admission-and-private-custody-1203.md) verifies the four matching public role keys, rules out the newly sampled m16 bootstrap artifact, and documents a fresh repair dry run with no eligible repairs. It records 60 additional private Git objects copied into a descriptor-verified custody directory. The worker remains outside scheduler execution and sync stays deliberately held. The authenticated cut, physical fence and qualified native deployment remain open.

## 12:14 UTC — Differential private checkpoint pack custody

The [checkpoint pack custody report](private-checkpoint-packs-1214.md) records 17 compared private trees and two copy-on-write Git packs covering the 96,262 differential objects beyond earlier copies. An isolated Git read verified a sample. Whole-file verification was submitted through the capacity governor. The [restart boundary audit](native-restart-authority-boundary-1208.md) identifies a stale result that loses authority across the daemon channel. The [bootstrap publication audit](bootstrap-publication-custody.md) exercises no-replace and payload isolation against injected faults in scratch. The worker's production cut, execution and live writer gates remain unverified.

## 12:27 UTC — Committed tail and complete packed inventory custody

The [local Git custody report](local-commit-tail-and-pack-custody-1227.md) records the verified local commit tail, private copies of all seven observed canonical pack pairs, and recovery of the exact interrupted-object bytes. Git reopened the committed range using only the recovery packs. The original large-pack readback remains queued on memory. The [typed restart candidate](native-restart-typed-channel-1222.md) passed applicability checking, and the [exclusive install port](bootstrap-exclusive-install-review.md) records the remaining production boundaries. g1-m12 remains outside execution with synchronization deliberately held.

## 12:33 UTC — Refreshed protection for current working bytes

The [working receipt refresh](held-working-variant-custody-1233.md) matched the current Git-visible queue overlaps against the protected-path inventory and archived 72 additional working variants. Independent readback verified all 72 files. The worker remains outside execution, source trust remains unverified, and the prior large-pack verifier remains in the host capacity queue.

## 12:40 UTC — Git-visible working custody and descriptor handoff

The [working directory custody report](visible-working-custody-1240.md) records 896 current files with independently verified bytes and the latest capacity sample. The [descriptor handoff regression](descriptor-handoff-review.md) passed five scratch cases and records the requirements for executable launch. Qualified native deployment and authenticated source acceptance remain outstanding.

## 12:44 UTC — Absent path staged-object readback

The [staged object readback](visible-absent-custody-1244.md) verified all 2,042 staged blobs for currently absent working paths using only the recovery packs. The [roster diagnostic retest](roster-panic-recheck-1242.md) traces the installed panic to a missing roster object before scheduler observation. Native qualification remains pending. The governed large-pack verification is still queued.

## 12:52 UTC — All local Git pack pairs verified and native overlay refreshed

The [pack readback and native review](pack-readback-and-native-1252.md) completes full byte verification of the seven observed canonical pack pairs and records a refreshed scratch overlay applicable over the current roster-reader preimage. The [checkpoint-to-native bridge](accepted-checkpoint-native-bridge.md) passed signed scratch cases. Production cut acceptance and governed native execution remain outstanding. The scheduler sample contained no g1-m12 registration.

## 13:07 UTC — Archived branch overlap and native syntax validation

The [archived branch comparison](archived-branch-stage-comparison-1303.md) verified 5,583 of 6,573 staged paths against the exact advertised Git tree. All 635 held-queue paths touched by the 661 observed archived conflicts were already excluded. The [syntax check](native-review-rust-syntax-1302.md) passed for all ten Rust files in the recovery candidate. The current native build, authenticated live source cut and writer fence remain open. No scheduler registration for g1-m12 was observed.

## 13:14 UTC — Complete archived projection and native conflict verification

The [archived branch and overlay report](archived-native-admission-1314.md) completes the 6,573-path comparison, independently confirms the 872 existing exclusions and locates the one semantic overlap in a scratch review of the native candidate. The [accepted checkpoint bootstrap seam](accepted-bootstrap-seam.md) passed five synthetic integration cases. Production cut acceptance, fenced restart and governed native execution remain outstanding. The latest scheduler inventory still excludes g1-m12.

## 13:22 UTC — Peer roster contract and durable acceptance reference

The [authenticated peer and hold report](authenticated-roster-and-overlay-hold-1320.md) verifies that the peer's three relevant roster files match the archived version and resolves its actual 5,000 ms Store gate budget against the local 15,000 ms per-roster policy. It records the candidate-only queue exclusion and current unchanged live hold. The [durable acceptance reference](accepted-reference-store.md) passed signed scratch replay, restart and concurrent advancement tests. Production issuer, fencing and native deployment remain open.

The [actual process-death scratch cases](accepted-reference-crash.md) additionally verified SQLite recovery and replay behavior immediately before and after acceptance COMMIT. No live trust or deployability is inferred.

## 13:40 UTC — Peer qualification wire, witnessed proof and set-custody probe

The [qualification and rejoin report](peer-qualification-and-rejoin-1340.md) records the Store-owner export, the independently tested signed five-owner wire and physical-cut witness bridge, and the composed archived lockfile. Current owner identity and the closed set ledger were revalidated. The managed Rust custody probe remains live in the capacity queue. Production issuer, writer drain, and scheduler admission remain outstanding.

## 13:53 UTC — Peer-pinned native envelope and held untracked custody

The [native and custody report](native-producer-envelope-and-custody-1353.md) records the exact peer producer preimages, the compiled-schema model for the native response, and the five-owner scratch staging and selection checks. The nontracked held queue audit verified that 648 ignored files match their queued bytes and all 204 different nonignored variants remain protected in private custody. The Rust probe remains in the memory queue. Production issuer, native deployment and scheduler admission remain outstanding.

## 14:01 UTC — Held snapshot, exact consumer preimages and retry cache

The [bootstrap and handoff report](peer-bootstrap-and-handoff-1401.md) records full rehashes of the held checkpoint and index, the two distinct peer consumer preimages, the Rust reader draft, the independent descriptor handoff, and a reproduced and corrected stale failure-cache case in a five-owner scratch bootstrap. m12 remains absent from the scheduler, and the managed Rust custody probe remains queued.
