# Worker adoption, round 4 (snapshot 2026-12-18 20:35 to 21:30 CET)

Sources: `repo fleet mesh probe|call <origin> status|log|listing`, `repo fleet why-not-ready`, `v1/origins/<origin>/{ready,attest,activity,green-heal,newer-code,sidecars}.json`, `v1/fleet/green/darwin-arm64/*.json`, `.cache/f/held-stale.jsonl` of the coordinator, `path-history.py` (every put or delete of one path across all origins), `contract-versions.py` (versions of the five green contract files). Newest receipt: `001797621658912-115bab109025580c` (published 20:21 by g1-m14, repo generation `26f51fc7`, contract set `abe34088`).

## Findings in one paragraph

Fresh code was not adopted for four independent reasons, none of them "the worker never re-reads the green store":

1. **Diverged replica trees (the big one).** Workers whose publisher is old (or on probation or retired) re-published stale content as `reassert` puts or `probation` / `publish-held` puts. The coordinator holds or refuses them (`held-stale.jsonl`), keeps its correct file and therefore never publishes anything for the path. Peers that admitted the put hold the stale content for ever, because an unchanged coordinator file produces no event (a put equal to the register head is dropped by the sender) and the held-release healer answers `restored` ("coordinator already has `newer`") and does nothing. 2953 paths had a held put as newest event and a different coordinator file; a further 2692 had a stale reassert as newest event (g1-m16 2448, g1-m11 121, g1-m01 39 ...).
2. **Contract set drift.** `tools/🔣️.json` (a green contract file) was `95dc4216` on g1-m16, g1-m18 and g1-m21 (g1-m16's reassert of 18:47 on 12-17 over the head `cab9d4d6`). Proven with `contract-versions.py`: only this combination reproduces their heal set `d42a0ecb`. So no receipt was compatible for them, the native stage fell back to compiling a tree that cannot be built, and the failing install never reached the green store.
3. **Two bugs in the newest replica code (`ad399a08`, inside the green repo binary).** Attestation refused: `$.driftAudit.finishedMs: expected integer` (null while the first drift cycle runs; g1-m03, m07, m10, m11, m14, m15, m20, m21) and `LimitExceeded(65536)` for a deep backlog (g1-m21, m06: 4096 unique blob hashes cost n squared / 2 validator nodes). A worker without a valid attestation has publish level 0, and every peer holds its events (health finding "events of g1-m07 are held ... level 0 below the floor 3"). Workers that adopted the newest generation therefore became invisible.
4. **Stale sealed snapshot behind an unpromotable tree** (g1-m17, g1-m08): the sealed door still runs the capture that recorded `typescript@absent`; the live tree cannot be promoted because the tree holds g1-m17's own stale `📸️cut/🔗️dependencies/🟦️.ts` (imports `landWorkspaceDependencyOffsetV1`, which exists nowhere), so the retry after pin never gets a fresh capture.

## Per worker

Replica code = `attest.code` (the native replica is the repo binary, so it is also the repo generation of the green receipt it came from): `73527fd9` = 12-17 19:40 seal, `161896f8` = 16:09 receipt (`89f45bf6`), `ad399a08` = 20:21 receipt (`26f51fc7`).

| Worker | Repo generation (ready.json) | Replica code / boot | Tree caught up | Why the newest receipt / code is not adopted |
|---|---|---|---|---|
| m01 | none, record 40 h old | 73527fd9, boot 54 | no, 80 incoming, lag 8.6 s | no `ready` role in its sidecar list: the readiness supervisor is not running, so nothing reads the green store (newer-code exhausted at `apply`). Needs launcher restart; no mesh verb starts it. |
| m02 | none | 73527fd9 | n/a | mesh exit 255, silent 17 h (machine down, operator). |
| m03 | 26f51fc7 (newest) | ad399a08 | yes | adopted; stage worker-status ("new service did not answer"); attest refused by the null `finishedMs`. |
| m04 (linux) | none | 7376784f, boot 54, source store | no (rebaseline failures 365, disk-unfit) | not a fresh-code problem: disk and partition capacity. |
| m05 (windows) | none | 68a4e39d, boot 53, snapshot | no, 379 incoming | on probation, boot faults; boot 53 is older than the fleet's 54. |
| m06 | 80cb0e85 | 73527fd9 | no, cold join (100299 incoming, 866k files, snapshot-copy) | native stage `Original underlying placeholder directory required`; tree not folded yet. |
| m07 | 26f51fc7 | ad399a08 | yes | adopted; worker-status stage; attest refused. |
| m08 | 9b591e1e | 73527fd9 | yes | held by the memory guard; its sealed snapshot raises the same `@semio-tech/process@absent -> installed` drift as m17 (family g1-m17-1, 4 distinct packages). |
| m10 | 26f51fc7 | ad399a08 | yes | adopted; repo-mcp rerun fails `Exact dedicated funded compiler geometry required`; attest refused. |
| m11 | 26f51fc7 | ad399a08 | yes | adopted; stage workspace 6/6; attest refused. |
| m12 | 9b591e1e | 73527fd9 | yes (124 incoming) | refused by launcher check (disk-collecting); contract set matches, adopts after the collection. |
| m13 | b552b79e | 73527fd9 | no: refold 445078/445184, 404 incoming | runs the old copy of `host/commitment/🟦️.ts` (stack lines 93/99 vs 77/100 of the current file), so it still raises `Fresh host commitment target required`. Self-heals when the fold ends. |
| m14 | 26f51fc7 (built it) | ad399a08 | yes | adopted; attest refused. |
| m15 | 89f45bf6 | 161896f8 | yes | compile fallback hit `ArchiveRuntime` E0063 of 19:55 (source in flux, `cargo check -p semio-framework-repo-cli` passes now). |
| m16 | 96c2b1eb | 73527fd9 | yes now (was 203 incoming) | contract set `d42a0ecb` (stale tools.json, finding 2) plus Cargo.toml of `read/authoring` from g1-m08's held burst (finding 1) naming the deleted crate `semio-os-flow-host-authoring-plans`. After the repair its set is `abe34088` and its stage moved from native to dependencies (21:28). |
| m17 | 66d90934 | 73527fd9 | yes | finding 4. |
| m18 | 41120b42 | 73527fd9 | yes | contract set `d42a0ecb` (finding 2), `Fresh host commitment target required` from its older commitment module. |
| m19 | none | n/a | n/a | retired, operator. |
| m20 | 89f45bf6 | 161896f8 | yes | same E0063 compile fallback as m15 (transient); APFS commitment held 12 GB (`held-commitments`), not a code problem. |
| m21 | none | 02192c29 | no, 668102 incoming, 5798 checkout | cold join; attest `LimitExceeded(65536)`; contract set `d42a0ecb`. |

## Open families

| Blocker | Verdict |
|---|---|
| g1-m17-1 typescript drift | Not resolved. The trampoline retry exists (18:37) but m17 never promotes a fresh capture because its tree is unpromotable (finding 4). The cause was m17's reassert of `cut/dependencies/🟦️.ts` (history: m17 `b8584266` over m14's head `c9e06e7d` at 15:07:25). Republished the coordinator content at 21:2x; m17 moved from stage dependencies to native, re-check its drift. |
| g1-m18-257 fresh host commitment target | The leftover-parent fix (`leftover` input, 17:17) is in the tree; m13 and m18 still raise it because they run an older copy of the file (m13 is mid-fold) and old repo generations. Open, expected to vanish with the newest generation. |
| g1-m16-130 missing `semio-os-flow-host-authoring-plans` | Cause found, healed. g1-m08 published `read/authoring/Cargo.toml` with the dependency at 12-17 12:22:38 (base null, first publish pass of a stale tree); the coordinator held it (`probation`, `.cache/f/held-stale.jsonl`) while peers applied it; the crate manifest was deleted by g1-server at 12-18 06:26. The coordinator file (no dependency, equal to git HEAD) never produced an event. Republished 21:09 and 21:10; `cargo check -p semio-os-flow-host-read-authoring` passes here. |
| g1-m16-86 case-sensitive partition | Resolved: last report 15:05 (m14) and 14:04 (m16), none from a live worker since; the install path falls back to the native cargo lane when the partition is unavailable (g1-m16 log: "the release is built by a native cargo build in a machine-local cache directory"); only g1-m02 (down) still carried the cause. |
| g1-m08-56 `testRunTokenRunnerV1` | Resolved: source in flux. `sandbox/👤️owner` gained the export at 20:28 together with `image-sweep` and `reclaim`; the three modules import together now (bun import check). |
| g1-m11-235, g1-m20-199, g1-m20-202 | Resolved: `cargo check -p` of `semio-framework-repo-prelaunch`, `semio-framework-repo-cli-verbs`, `semio-framework-value-derive` and `semio-framework-repo-cli` all finish in the current tree; the workers compiled half-replicated or in-flux trees. |
| g1-m20-195 (bun test, `@semio-tech` absent -> installed) | Not resolved: same family as g1-m17-1 (stale sealed capture). |

## Code fixed (shared tree)

- `🔁️replica/⚙️engine/🔭️drift/🦀️.rs` `drift_report`: members without a value (`finishedMs` while a cycle runs) are left out, so the attestation validates. Test: `the_drift_audit_restores_a_diverged_file...` asserts no null member in a running first cycle (passes).
- `🩺️attest/🧬️schema/🔣️.json` `queue.blobs maxItems` 4096 -> 256, `rejudge/🦀️.rs QUEUE_BLOBS` 256, `🔁️replica/🟦️.ts queuedBlobsLimit` 256: the validator's `uniqueItems` check costs n(n-1)/2 nodes against the 65536 node budget (more than about 360 blobs refuse the whole attestation). Test `a_deep_backlog_and_a_running_first_drift_cycle_still_write_an_attestation` in `🩺️attest/🧪️tests/🦀️.rs` (passes; 256 write, 257 refused).
- These need a new green generation. No contract file changed, so the heal watcher does not start by itself; g1-m14's `repo-mcp` stage reruns on native source inputs and publishes the next receipt, after which the workers on `26f51fc7` pick it up. Not forced here (coordinator load 38 to 62).

## Data repair (coordinator tree, content equal to git HEAD)

A held or reasserted put leaves the fleet split because the coordinator's unchanged file emits no event. Two step nudge, the only thing the replica accepts: append a newline, wait for the put (about 15 s), restore the bytes, wait for the second put. Done for 17 Cargo manifests, 373 held-head files and 193 reasserted-head files of `🧰️framework` (all published, all bytes restored, `cmp` against the originals), plus `tools/🔣️.json` (put `69579878` then `cab9d4d6`). Not done: 2479 generated plugin artifact files (`✏️s/🔌️plugins`, `*.before.json`, `*.diff.json`), no effect on builds.

## Open code work (not done, needs the replica healer owner)

`🩹️held-release/↩️restore/🟨️.mjs` `heldRestoreVerdictV1` returns `restored` when `current === newer` and skips. That is the split described above: the coordinator refused the reassert, so its file already equals `newer`, but every peer that admitted the reassert keeps the older bytes. Proposal: for `restored` with the reassert still the newest event of the path, run the same two step republish (or emit a `Reassert` put with `base` = the reasserted sha) under `maximumRestores`, audit it, and add a fixture row plus the Python oracle row. Same for held `probation` and `publish-held` puts older than `maximumAgeMilliseconds` (24 h): today they are never released and never overwritten.

## Mesh verbs

`probe` (18 of 19 reachable, m09 never enrolled, m19 not in roster, m02 exit 255), `status` and `log` on every worker, `listing` on m16 (root only, so a file cannot be read: the verbs `read` and `listing` take no path). No `restart-replica`, `adopt` or `rebaseline` was issued: restarting would only reload the same code and `adopt` of `ad399a08` would spread the attestation bug; a rebaseline of m16 would have refolded the very put (g1-m08's) that was stale.

# Round 5 (22:20 to 22:35 CET)

State at 22:31: receipt `767dac29` (g1-server, 21:32) adopted by m03, m07, m10, m11, m14, m15, m20 (replica code `f09f680d`). A fresher receipt is being built by the coordinator (`install-final.log`, still compiling at 22:30); not published yet, so step (e) is partly open.

## (a) m03, m07 "worker status service did not answer"

- m03 and m07 passed to generation `767dac29`; m03 left the stage, m07 is at repo-mcp 2/6 again. The text in `why-not-ready` is the stale `lastFailure`.
- The failure notice on both (`restored`, `loaded: true`, `jobPid: null`, no launchctl trouble text) shows the install ran with `loaded` true and a job that is not running: launchd accepted the job and the service exited. The service's own log is `~/Library/Logs/semio-fleet-worker-status.log`; the gate verb `log` did not serve it, so the reason could not be read.
- Fix: the verb `log` now also serves that file as `worker-status` (`🕸️mesh` policy `log.statusService`, `meshLogV1`, test "the read-only verb log ..." passes). It reaches the workers with their next gate generation (not yet visible on m03/m07 at 22:31); then `repo fleet mesh call g1-m03 log` shows the exit reason. The coordinator's own service log shows clean listen/drain cycles, so the code works on a healthy account.

## (b) m20 compile errors

Not a divergence on m20 now: its log (`ready-log-repo-mcp-failed`, `ArchiveRuntime` E0063 at 19:55 UTC) is an hour old and m20 runs `767dac29` (adopted, contracts compatible); the error came from a half-landed peer edit (`script-runtime` against `fleet_archive`), `cargo check -p semio-framework-repo-cli` passes here. Resolve family g1-m20-* (already done for 199 and 202).

## (c) m08 `memory-low`

Real host pressure, not the reshape rule: `memory.json` says level danger, trigger `swap-ceiling`, 18 GB swap used, 380 MB swap free, 16 GB machine, available 3787 MB against a 4915 MB floor, compressed memory growing 333 MB/min, boot program 2.5 GB, one foreign git read. `stopped` and `end-orphans` find nothing. The warden hold is correct; it clears when the swap shrinks. Its sealed stage code also still has the `@semio-tech/process@absent -> installed` drift (old snapshot), which stays until it can run a stage.

## (d) expired records, catching up

| Worker | Finding |
|---|---|
| m01 | replica fine (synced, 0 incoming), but the readiness record is 41 h old: the `ready` child of `build-agent` has not written since the reboot (agent runs workers fine). Needs the agent/ready child restart; no mesh verb does it. |
| m04 (linux) | replica runs sealed fallback code `5397dd16` because its worktree code does not load (`Export named 'nativeImageBackingPhysicalBytesV1' not found`, `nativeDirectoryRefreshAgeV1` in an import chain of `fixed-images/script.ts`): files in its tree are stale. It is receive-only (rebaseline, 3687 lost files, 2401 rounds), event loop blocked 636 times, 734 stale-base writes. Slow machine catching up; its `build-agent` crash loops (`sidecarRetiresAfterHandoverV1` missing from its old `sidecar/shared`). |
| m05 (windows) | sealed fallback `a14c8916`: worktree code fails on `policy.heartbeatPatterns.map` (stale schema file), agent fails on missing `worker/🔁️properties/🟦️.ts`; 379 incoming, receive-only. |
| m06 | cold join: 100k incoming, activity `git 444409/445065`; its agent and ready roles crash on missing `🚧️blockers/✂️text/🟦️.ts` (not yet folded). |
| m21 | 667k incoming and moving at about 12 events/min (91 s turns, 2260 s without progress): it cannot catch up with an event production of several hundred per minute. The newest store snapshot is 03:33 (daily). Needs a fresher snapshot or a snapshot jump; open code work: take a snapshot when a joiner lags more than N events. Attest `LimitExceeded(65536)` is fixed in code (256 blobs). |

## Code gaps seen, not changed

- `retireDeadCompilerBirthV1` (`🏗️compiler/🍎️substrate/🌱️birth/♻️retire/💀️birth.ts`): a leftover that is mounted, published (custody record only, no lease rows), not held and committed is neither recovered (the recovery branch of `🏪️parent.ts` tests lease rows only) nor retired (`mounted` or `published` refusal), so m17, m13 and m18 fail the native stage with "Detach the image (hdiutil detach) and retry". Zero-touch fix: use `compilerImageCustodyPublishedV1` (record or lease rows) in the recovery branch, or detach and recover an idle committed image. That is the apfs-commitment lane of another agent.
- Explicit promotion keeps ready stages on a snapshot up to 4 h behind the tree (`promotion.agedMilliseconds`); m17 ran snapshot `deb0ed3f` promoted at 21:58 with 18 unpromoted changes including the retire fix of 22:15. The stage commands (`setup`, `dependencies sync`) are not in `promotion.current`; adding the ready stage commands there would make workers pick up fixes at once, at the price of promoting half-edited trees (the promoter refuses trees that do not load). Not changed.

## (e) Adoption check

Adopted `767dac29`: m03, m07, m10, m11, m14, m15, m20. On old generations: m06 `80cb0e85`, m08 and m12 `9b591e1e`, m13 `b552b79e`, m16 `96c2b1eb`, m17 `66d90934`, m18 `41120b42`; no generation: m01, m04, m05, m21. m03 and m10 still show `driftAudit.finishedMs` refusals: `767dac29` was compiled before the fix. The pending fresh receipt must be re-verified with `repo fleet why-not-ready` and `attest.json` faults; workers on generations before `767dac29` can adopt as soon as their contract set matches (m16 and m17 now do) and their native stage passes.

## Blockers

Resolved with evidence earlier: g1-m08-56, g1-m11-235, g1-m20-199, g1-m20-202, g1-m16-86. This round: see the command results in the chat summary (g1-m16-130 and g1-m17-1 resolved, no report since 21:06).
