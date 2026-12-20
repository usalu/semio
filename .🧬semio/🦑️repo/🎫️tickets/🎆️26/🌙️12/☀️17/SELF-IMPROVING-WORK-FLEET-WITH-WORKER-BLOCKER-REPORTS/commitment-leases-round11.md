# Commitment target and lease holders, round 11 (g1-m02-99, g1-server-1114, g1-m02-150, g1-m13-365)

Short form of the evidence: events of `.🧬semio/🦑️repo/🚧️blockers/g1-m02.jsonl` (20 sightings of g1-m02-99, 12-19 02:27 to 08:49 local), `g1-m18.jsonl` (4 sightings, 12-20 04:08 to 04:33 local), `g1-server.jsonl` (g1-server-1114), the worker logs of `/Users/Shared/semio-store/v1/origins/g1-m02` and `g1-m18`, and the tree.

## 1. g1-m02-99: "the host commitment target is the leftover of an earlier birth that a live process still holds"

### Who held it
- Not provable from the logs, and that is the defect: the refusal and the 20 + 4 blocker events name the path `~/.l/3f08/x/p` (the 16 GiB parent image of the compiler lane) and nothing else, no pid, role or age. The worker store is read-only for me below the worktree (`mesh listing` serves the worktree only), so `~/.l/` and the lease registry of m02 could not be inspected.
- What the logs do say: the refusal is the verdict `held` of `decideCompilerLeftoverV1` (`🌱️birth/♻️retire/🪬️adoption.ts`): the image is mounted or published and an exclusive try-lock of the image lease `native-fixed-image:<p>` or of the storage mapping lease fails (`compilerImageLeaseHeldV1`, any failure counts as held), or the quarantine of an unpublished leftover refuses because a lane lock (`m/u/k/lane-*.lock`) or an open file (`lsof +D`) uses it (`compilerStoreInUseV1`). The 20 m02 sightings span 6 h 22 min in 24 attempts, so the holder lived for hours: a stale user of the old parent, not a transient one. The most likely holders are rustc/cargo groups or readers of a previous native attempt of older code (the sentinel against orphaned cargo groups, `cargo-orphan-reaping.md`, is newer than those runs). The native-containment record of m02 at 09:27Z lists two "not-ours" processes (74578, a lease store on `/Volumes/SemioProcCS`; 86472 `script.ts dev mcp stdio os`), neither an image holder, so it does not settle the question.
- The last m02 sighting is 07:49Z; the next failure at 07:54Z is a different refusal (below), so the holder ended and the leftover was retired. m02 has been past native since 12-19 10:3x (it now runs `repo-mcp`, cargo output below `~/.l/3f08/x/p-16c1dec9/m`); m18 passed native after 04:33 today (its present native failure, "Frozen release Cargo preflight failed", is another fault).

### Why the birth neither waited, named nor chose another target
- Waited: no. `retireDeadCompilerBirthV1` answered `held` on the first judgement and `withDarwinHostCommitmentV1` threw at once; the stage failed, the readiness loop restarted it, and every restart met the same holder.
- Named: no. `HostCommitmentTargetRefusedV1("held")` carried only the path; the holder facts were thrown away (a boolean `held`).
- Fresh target: by design not possible. `x/p` is the parent that funds the child lane `x/p-<8 hex>` (`compiler-image-headroom-round7.md`): its path is fixed by the layout and the children carry its identity, so a birth cannot "pick another parent" without moving every child. The right answers are to wait for the holder and to name it.

### Fix
- Schema first (`🍎️host/🧮️commitment/🧬️schema/🔣️.json`): `Holders` (wait 90 s, poll 1 s, at most 6 holders named, role, holder, command, age and notice texts in en/de) and a new text of `Refusal.held` naming `{holders}` and the seconds waited.
- `🍎️host/🧮️commitment/🚧️refusal.ts`: `HostCommitmentHolderV1`, `HostCommitmentHeldV1`, `describeHostCommitmentHoldersV1`, `hostCommitmentHolderNoticeV1`; `HostCommitmentTargetRefusedV1` takes the held verdict and carries `holders` and `waitedMilliseconds`. `withDarwinHostCommitmentV1` accepts the held verdict from the `leftover` callback.
- `🌱️birth/♻️retire/🫳️holders.ts` (new): `compilerLeftoverHoldersV1` names the live holders: image lease and mapping lease (registry, queue ticket or open lease database, see 2), lane locks (pid and age of the lock file), every process with a file open below the image (`lsof -F pc +D`); one entry per live pid.
- `🌱️birth/♻️retire/💀️birth.ts`: `retireDeadCompilerBirthV1` now waits for a held leftover: it judges again every poll (so the moment the holder ends the leftover is adopted, or detached and quarantined), prints one bilingual notice naming the holders, publishes progress (`compiler-leftover-holder:<pid>`, cancellable), and only after the declared wait answers the held verdict with the holders found at that time and the waited time. Ports without `holders`/`pause` (the earlier tests) keep the immediate verdict. `🪬️adoption.ts`: optional ports `holders`, `pause`, `now`.
- Not changed: the `decideCompilerLeftoverV1` decision table (the birth still never retires under a live holder); the placeholder and inactive-image refusals of the sibling session.

### Verification
- `🌱️birth/🧪️tests/holder-wait.test.ts` + `holder-wait.json` + `holder-wait-oracle.py`: scripted held judgements (0, 1, 60, 89, 90, 10^6) with a fake clock; the result, the number of pauses and the waited time equal an independent Python reading of the same schema constants; the notice is printed once per wait; the refusal text equals the expected en and de sentence; real lane lock and a real `tail -f` file holder named and cross-checked against `lsof -t +D`. 4 pass.
- Regression: dead-birth 5 pass, leftover-adoption 5 pass, commitment `🟦️.test.ts` 7 pass (bun 1.4.2, one file at a time).

### The later m02 refusal "APFS host commitment would exceed free space above its reserve" (shortfall 694257255)
- Plain low disk, not related to the holder. 07:54:39Z: available 24 890 204 160 B, floor 24 510 719 591 B (8 percent class floor of the 233.75 GB volume), held 0, requested 4 GiB; admission needs min(request, 1 GiB) above the floor: 24 510 719 591 + 1 073 741 824 - 24 890 204 160 = 694 257 255. The volume was 0.38 GB above its floor. It is the sequel of the holder case in time only (the leftover had just been retired). The typed backoff `host-room` (round 7, `native-faults-round7.md` section 2: reclamation sweep once, then retry) already treats it as a resource wait, not a defect; m02 is now at 18.7 GB free (`status` of the mesh), below the floor, and ready only because its images exist. Operator step if native ever has to be born again there: free about 7 GB on m02.

## 2. g1-server-1114 and g1-m02-150: "Waited 0 s for native-fixed-image:<path> (shared) ... held by no process of the lease registry"

### Who can take the lock without registering
The lease is an SQLite file lock; the registry (`~/Library/Caches/semio/lease-registry`) is published by the TypeScript lease module of each process after it holds (`order.hold`, flushed after up to 100 ms). Holders that never show up there:
- native Rust claimants (`🏪️store/🔒️custody/request.rs` `QueuedRead`, `📈️grow/🦀️.rs`, `🖼️image-shards`, `🚢️fleet-status`), which use the queue protocol and byte-range locks directly;
- processes of older code (`repo cache gc` pid 73775 in `compiler-image-headroom-round7.md`);
- a holder that took the lock less than the registry flush ago, and sweeps or journal grants that hold for microseconds.
The registry lookup (`holderOf`) also reads only holds, never queued claims, although `native-fixed-image:` declares an unbounded writer preference, so a shared request fails behind a queued writer that holds nothing yet. And the holder was looked up lazily, when somebody first read `texts`, long after a short hold had ended.

### Why 0 s
`acquireExistingSharedResourceLeaseV1` (the existing-only reader of `🧱️fixed`, `🔒️mapping`) is by design a single non-waiting attempt (`busy_timeout=0`); a holder that is only busy for a moment (a sweep, a grant, a writer that has just taken the lease) failed the whole command, and the failure was a raw lock error or a `Waited 0 s` timeout.

### Fix (`🔒️leases`)
- `🔎️holders/` (new: `🟦️.ts`, `🧬️schema/🔣️.json`): `leaseUnpublishedHolderV1` names the holder from what the system knows whoever wrote it: the earliest conflicting queue ticket of another live process (the ticket name carries arrival and pid, the file the mode; `leaseQueueHolderV1` is pure) and else a process with the lease database open (`lsof -F p`), with its command (`ps`). Best effort, never throws, no `lsof` on Windows means nobody is named.
- `🟦️.ts`: `ResourceLeaseTimeoutErrorV1` looks the holder up through `leaseTimeoutHolderOfV1` (registry first, then the above), and does it at the moment a real wait (`timeoutMs` not 0, waited more than 0) ran out instead of when the text is read; try-locks that are meant to miss stay lazy and free. Its texts say "behind the queued claim of process N (command) for S s (it publishes nothing to the lease registry)" or "held by process N (command), which has the lease database open but publishes nothing to the lease registry (older code or a native tool)". `🧭️order/🟦️.ts` and `🧬️schema`: four new messages (en/de), `blockerVia` in the timeout row.
- `acquireExistingSharedResourceLeaseV1` waits out a short hold: `waitOutBusyLeaseV1` repeats the fresh non-queued try at the gate poll pace (20 ms doubling to 250 ms) for at most the schema-declared `gate.existingSharedPatienceMilliseconds` (3000, optional field of the order policy, contract, schema and `🔣️policy.json`); each try releases the admission gate, nothing queues (a writer is never starved); a holder that outlasts it is the typed, attributed `ResourceLeaseTimeoutErrorV1`, never a raw lock error; cancellation and every other failure end it at once.
- Not done: making the Rust claimants write registry entries. The queue ticket and open-file probes make every claimant attributable without a second publication path (a Rust twin of the registry entry would duplicate the entry schema and its prune rules). A holder that is neither queued nor open any longer is correctly still "held by no process" ("a hold that ended meanwhile").
- Cross-check of the stack: the `🌍️ground` / order suite (81 pass) and the timeout-refusal, fresh-nonwaiting, fresh-retrying suites pass.

### Verification
- `🔒️leases/🔎️holders/🧪️tests/🟦️.ts` (10 pass, repeated runs): the queue holder over 9 shared vectors equals an independent Python reading of the ticket names (`🐍️.py`); a real child process holding a queued exclusive lease with the registry off is named from its ticket in the timeout text (en and de), a real child holding a plain exclusive lease is named from the open database and cross-checked against `lsof -t`; the holder is named although it is gone when the text is read; a real second SQLite connection produces exactly the failure the reader waits out; the wait policy tested with a fake clock: pause sequence 20, 40, 80, 160, 250, a holder outlasting the patience gives up after exactly the patience, strict 0 never pauses, other failures and cancellation end it at once.
- The end to end reader is covered by two real tests with an issued control (`withScriptProcessEnvelope`, as the cleanup command test does): a real writer released after 400 ms is waited out; a real child holding a queued exclusive lease outlasts a 300 ms patience (policy file through `SEMIO_LEASE_ORDER_POLICY`) and the typed timeout names its pid.
- `repo typecheck --local --no-importers` of the touched files was started (snapshot capture of the overloaded host); see the final message for its result.

## 3. g1-m13-365: "Exact original parent child allocation required: no funded child at ~/.l/3f08/x/p-16c1... below ~/.l/3f08/x/p/m"
- Already fixed. All 25 events are 12-18 22:20 to 23:29 local on m13 (none since); `unfundedChildDecisionV1` turns the refusal into `orphan` (detached on the final attempt, or attached and unheld) and `retireOrphanChildOfRosterV1` removes the unfunded sibling `p-<hash>` (`native-faults-round7.md` section 4). The blocker is not in the open list any more. Re-run today: `🧹️cleanup/🎛️command/🧪️tests/🟦️.ts` 12 pass, 1 fail; the failure "existing native image admission waits for the SQLite directory gate" expects `existing-native-image-absent` and gets a `ResourceLeaseTimeoutErrorV1` (waited 2 ms, `resourceLeaseAdmission.operation: open`) thrown by `acquireHoldingGate` of `persistentOptionsGuardV1` (`🧹️cleanup/🎛️command/🟦️.ts:341`), a path none of my functions appears in (stack read with a probe replica of the test). It concerns the existing-native-image opener of the sibling session and is not touched; the coordinator should treat it as open.

## Residual risk
- The holder of g1-m02-99 on m02 stays unproven; after the next promotion a recurrence names pid, command, role and age and the birth waits 90 s first. A holder that lives for hours (an orphaned build group) still ends the stage after 90 s with a refusal that names it: the operator step is to end that pid.
- 90 s of waiting happens inside `retireDeadCompilerBirthV1` while holding the per-target resource (not the host ledger); other births of the same target queue behind it, as they did behind the failing one.
- `lsof +D` on a large mounted lane can take seconds; it runs only on the held path (twice per wait at most, 60 s bound each). The open-file probe of a lease database is bounded at 10 s.
- The lease registry flush delay of up to 100 ms is unchanged (attribution no longer depends on it).
- `💾️storage/🍎️image/🤲️shared-read` is an older duplicate of `📁️directory/🤲️shared-read` (same code, old names); left alone, nobody imports it.

## Files
Created
- `🧰️framework/🔨️modules/🏃️process/🔒️leases/🔎️holders/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🔒️leases/🔎️holders/🧬️schema/🔣️.json`
- `🧰️framework/🔨️modules/🏃️process/🔒️leases/🔎️holders/🧪️tests/🟦️.ts`, `🔣️.json`, `🐍️.py`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/♻️retire/🫳️holders.ts`
- same `🌱️birth/🧪️tests/holder-wait.test.ts`, `holder-wait.json`, `holder-wait-oracle.py`
- this report

Changed
- `🔒️leases/🟦️.ts` (timeout error holder, `waitOutBusyLeaseV1`, `leaseBusyFailureV1`, existing-reader patience; `leaseTimeoutHolderOfV1` was added concurrently by another session and is used as is)
- `🔒️leases/🧭️order/🟦️.ts`, `🧭️order/🧬️schema/🔣️.json`, `🧭️order/🔣️policy.json`, `🧭️order/📋️contract/🟦️.ts`
- `💾️storage/🍎️host/🧮️commitment/🟦️.ts`, `🚧️refusal.ts`, `🧬️schema/🔣️.json`
- `🌱️birth/♻️retire/💀️birth.ts`, `🪬️adoption.ts`

Removed: none. Temporary probes were kept in the session scratchpad, not in the ticket.
