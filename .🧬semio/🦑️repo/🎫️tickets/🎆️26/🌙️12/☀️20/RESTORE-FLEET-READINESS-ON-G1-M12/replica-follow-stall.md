# Replica Follow Stall

At 2026-12-20 16:54 UTC the replica process was alive with fresh health and boot heartbeats. Its launchd log showed no applied event after 16:42:16, despite repeated follow calls lasting roughly 1–18 seconds. The attested checkout queue grew from 264 to 268 between samples. A heartbeat sample at 16:55 showed the apply step for several consecutive seconds without a completed-count change. The first eight attested queued blob paths existed in the store, though this sample neither verifies every blob nor identifies the blocked path. The current health report contained no failures. Blocker g1-m12-1046 records this evidence.

The apply path includes transactional set gating, staging and normal per-path operations; the heartbeat does not distinguish them. Its source has ongoing shared changes, so no reset, restart, overwrite, or speculative code change was made. Diagnose the live stalled operation and its exact path before deciding on a fix; preserve queued and local data.

The storage maintenance file locally differs from the shared Git index by 68 insertions and 294 deletions, including removal of exports required by the current script. This is not sufficient evidence to replace it with indexed bytes: doing so would overwrite concurrent edits. Blocker g1-m12-1043 records the incompatible source.

The apply staging directory and partial-copy directory were empty in a single sample; the set ledger ended with a completed set, not an unmatched set-applying record. These observations are not a stack trace and do not locate the stall.

At 16:56:52 UTC the daemon logged new successful applies and at 16:57 the attested checkout queue had fallen to 173. It subsequently rose to 183 as changes continued. The observed stall ended without intervention; its cause and whether it can recur remain unknown. Readiness alternated between its previous repo-mcp error and replica-catching-up.

At 16:58 `repo fleet hostname apply` reported semio-g1-m12 already configured. On macOS that command checks LocalHostName; Node os.hostname still returned Uelis-Mac-mini-7.fritz.box. The address module now derives its advertised fleet name from origin; the previous fleet worker status had still displayed the old OS name. Verify fresh service registration and advertisement after readiness instead of assuming the two host-name fields are identical.

A read-only decode of the checkpoint saved at 17:00:26 showed 1,004 total queued rows, including historical .git and ignored ticket/generated paths; these totals are not equivalent to the attested checkout queue. It contained 137 framework-source rows. The oldest sampled framework row, the scheduler capture TypeScript file, referred to g1-m16 content sha256 a93c2405f5822198cc23da3ca705a3d4085a165869875c731ae93f7e50e901a4. That store blob was present and hash-verified; the local file had a different hash ab037f0b44358eb8bbb4299f80eaa236c239d9790179e55f842c213d631dd376. This is a checkpoint observation, not proof of the current in-memory queue or an instruction to replace either version.

A 17:04 fleet mesh read confirmed that g1-server currently has the scheduler capture file at the queued blob hash a93c2405f5822198cc23da3ca705a3d4085a165869875c731ae93f7e50e901a4, different from the local file. Thus at least this source path really was behind at the time of the checkpoint; preserving both versions remains necessary.

At 20:36 UTC the live daemon heartbeat reported apply with total 834 and `done` changing from 667 to 659 over 30 seconds; the meaning of this decreasing counter has not been established. The daemon PID remained alive and its heartbeat timestamp advanced. No `applied` log entries appeared in the inspected recent log after 20:27:48; the apply phase is active but this alone does not establish that worktree changes are reaching completion.

At 20:39 UTC source inspection clarified the daemon progress fallback: outside active refold, proof, seed or comparison, it reports `peak - replica.queue.len()` out of the largest queue observed during that process. Thus a declining `done` can reflect a growing queue, not forward progress; the beat alone does not establish catch-up. The most recent observed beat was 642/834.

At 20:41 UTC the live store activity record reported 768/834 in the daemon queue progress fallback, up from 640/834 at 20:41. This indicates the in-memory queue decreased by 128 over that interval, although the store may still contain newer events and full convergence remains unverified.

At 20:48 UTC the live daemon heartbeat reported 834/834, consistent with an empty in-memory queue under the fallback calculation. The separate store-facing status still reported 818 incoming items, 13 events behind across four origins, and no verified shared-source sweep; its convergence checkpoint was older than the heartbeat. Full catch-up is therefore not established.

Correction at 20:51 UTC: 834/834 establishes an empty in-memory queue only if the daemon is using its queue fallback. Its progress code instead reports refold/proof/seed or rebaseline progress while those activities are active; the `refresh-read` phase does not prove which branch was used. The recent checkpoint and current status still showed 815 incoming, so do not claim the in-memory queue was empty. The TypeScript status implementation reports the queue size loaded from local state, not the heartbeat counter; the exact reader used by this installed command remains to be verified.

At 20:53 UTC the native `repo replica status` source was traced: `facts::gather` computes incoming by counting manifest paths whose local known entry is absent or has a different HLC in the loaded checkpoint. It does not read the daemon’s in-memory queue. The 815 value is therefore a checkpoint mismatch count, not direct proof of 815 queued apply tasks; it still needs reconciliation with the live tree and checkpoint before claiming convergence.


At 21:29 UTC `repo replica status --json` reported sync enabled, daemon running, store ok, and a `converge` record with status `converged` at 21:26:35 UTC. Its shared-source trust record had a non-null `verifiedMs`. This is the replica’s reported state at that instant, not proof that all historical conflicting versions were integrated.


At 01:08 UTC the `repo replica verify` route was inspected. When a daemon is running it writes a nonce into the single `.cache/f/verify-request.json`, waits up to one hour for the matching report, and removes that request on cancellation. It is not a passive status read, and a concurrent request could be replaced. No verification was started while the build and current daemon walk are active; a full verification remains necessary when its slot and resources are available.
