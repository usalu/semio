ready to land: FQ1b2, FQ2c2, FQ3a, FQ3b, FQ3c, FQ3d, FQ3e, FQ3f, FQ3g precheck OK in queue order; 51 tests pass in the proof overlay (tsc not run; the Windows launcher has not run on Windows).

# FQ3 (12/06): remote execution placement honours confinement and epoch, identity is the origin id, a short worker reclaims its own disk

## Dedupe
- FQ1a/FQ1a2 already carry the **checkout-test** protocol epoch (`checkoutEpochV1`, typed `incompatible-launcher`/`refused-placement` before upload). FQ3 does not touch it. What was missing is the epoch in the scheduler's own placement and status (all offload formats), so FQ3a adds it there.
- The worker already refused a command action on an unconfined sandbox, but only after placement and upload (`validateRemoteExecutionCommandActionV1`, `refusal.confinement`). FQ3a moves that decision in front of the placement.
- Disk: `collect` (dead work), the warden/disk-watermark controller and `admitBuildDiskV1` (DG1/DG2) exist; FQ3d only asks them from the worker before it refuses.
- Coordinator note 12/06: FQ1b conflicted with FQ1a2 and N6c. **FQ1b2** is FQ1b rebased on the queue closure of FQ1a2,FS2e,N5f,N6c,CB1b (only `offload/🟦️.ts` needed a hand merge: three edits on top of the N6c breaker/clock version), queued in place of FQ1b; FQ2c now waits for FQ1b2. All FQ3 parts are stacked after it.

## Parts (stage root /Users/ueli/semio-wave-sp/1206/FQ3)
| Part | Files | After | What |
| --- | --- | --- | --- |
| FQ1b2 (fq1b2) | 9 | FQ1a2,FS2e,N5f,N6c,CB1b | store status preflight (413/507/503 before upload), rebased |
| FQ3a (a) | 17 | PN1d,FQ1b2 | confinement contract + protocol epoch in placement and status |
| FQ3b (b) | 4 | FQ1b2,FQ2a,FQ3a | DNS-SD identity: `semio-<origin>.local` proxy host, never gated by the OS host name |
| FQ3c (c) | 4 | H445A0q,N6c | fleet status: shared host name is `info`, no rename hint |
| FQ3d (d) | 9 | HR2b4e,FQ2a,FQ3b | worker self-reclaim of disk before refusing, reason in the refusal |
| FQ3e | not staged | FQ3a | Windows confinement backend (next slice, below) |

## 1. Confinement (FQ3a)
- **Schema first**: `🔒️sandbox/🛡️confinement/🔣️.json` (policy: which action classes need what, backend per OS family, next slice, en/de texts) validated by `🧬️schema/🔣️.json`. Only the `command` class (`semio-offload-format=command-1`) requires `semio-confinement=full` and `semio-network=denied`; this is exactly what the worker enforced after the fact. rustc (`argv-1`) keeps running unconfined by design, and checkout tests are confined by the hermetic table of `repo test-file`, not by the worker sandbox, so they are not in the table (adding the class later is one data row plus confined test workers).
- **Placement**: `placementRequiredV1` adds the rows of the action's classes; the scheduler matches workers on what they **registered** (`remoteExecutionConfinementOfferedV1` drops any confinement row a worker claims itself and adds the registered ones). A worker that cannot confine is never dispatched, never counted compatible, and its standing row is typed `confinement`.
- **Typed outcome**: `refused-placement` with reason `confinement`, `network` or `backend-missing`; `backend-missing` is answered where the OS family has no confining backend (Windows: g1-m05), and the sentence names the next slice FQ3e. The decline of a non-gate action and the 30 s `unmatched` end now name the missing rows (`semio-confinement=full;semio-network=denied`) instead of the bare platform.
- **Worker**: `runRemoteExecutionWorkerV1` derives confinement/network from the same function (`remoteExecutionConfinementOfferV1`), so there is one definition.
- **Tests**: 8 hand vectors + 400 seeded workers against an independent Python model; policy equals `COMMAND_POLICY_V1`; spoofed rows ignored; en/de texts; a pure placement test (Windows worker never gets a command, still gets rustc; Linux without bwrap says `confinement`, not `backend-missing`); a real-scheduler test (unmatched message, status row).

### FQ3e: Windows confinement backend (next slice, not staged)
Contract to satisfy: `selectRemoteExecutionSandboxV1("auto")` on `win32` must return a strategy named `windows-job` (add it to `RemoteExecutionSandboxV1`, the hermetic table row of win32 and `STRATEGIES`) whose `wrap(spec)` runs the action
1. in a **Job Object** (kill-on-job-close, active process limit, no breakaway, UI restrictions),
2. under a **restricted token** (`CreateRestrictedToken` with DISABLE_MAX_PRIVILEGE, deny-only admin SIDs, low integrity) or an **AppContainer** profile whose only capability is read of the input root and write of the private root,
3. with the network cut: AppContainer without `internetClient` capabilities, or a Windows Filtering Platform block for the container SID,
4. with the input root as the only writable tree (ACL on the private root for the container SID).
It needs native calls Bun cannot make without FFI: implement as a small signed helper binary built by the toolchain (`win32-x64`), behind the same `RemoteExecutionSandboxStrategyV1` interface (`available()` = helper present and `CreateJobObject` works; `wrap` = `[helper, "--root", root, "--network", "deny", "--", ...argv]`). TDD: JSON vectors for the helper argument contract, the same Python oracle shape as the bubblewrap arguments, and a Windows-only integration test that proves a write outside the root and a socket connect both fail. When `available()` is true the worker registers `confinement:"full"`, the contract here places command actions on g1-m05 with no further change, and `nextSlice.windows` goes away.

## 2. Host name collision (FQ3b, FQ3c)
Root cause: the DNS-SD record used the OS host name as the SRV target and the advertisement was **gated** on it being unique (`fleetAdvertiseGateV1` silenced all five machines named uelis-mac-mini-5). The daemon cannot rename the OS host (it needs sudo), and it must not need to.
- Every machine now registers the service with its own host `semio-<origin>.local` and its own address (`dns-sd -P` on macOS/Windows, `avahi-publish -s -H` plus `avahi-publish -a` on Linux). The advertiser restarts when the published address changes. The OS host name is never published; a test pins that it is absent from the arguments.
- The gate keeps `duplicates`/`namedAs` for diagnosis but `enabled` is always true; the unverified-origin wait (`readFleetUnverifiedOriginsV1`) is gone.
- `repo fleet status` shows a shared host name as `info` with the sentence "harmless, identity is the origin id" (en/de); the findings, text, Python oracle and tests were changed together. `repo fleet hostname apply` stays as an optional cosmetic command; nothing asks for it.
- Note for the queue: N6c and FR1e conflict on `🚢️fleet-status/🟦️.ts` (precheck-visible, not caused here); FQ3c is staged on H445A0q,N6c and merges with FR1e by the refined merge when it lands, or needs FR1e's owner to restage.

## 3. Protocol epoch (FQ3a)
`🗓️scheduler/⚖️placement/🧭️epoch`: the epoch properties are `semio-offload-format` and `semio-checkout-test` (cross-checked against both policies). `repo remote-execution status` now has an `epoch` map per worker (values sorted); placement answers a worker that serves another epoch than the action speaks with a typed `incompatible-launcher` sentence (en/de, both values). Launcher receipts already carry the epoch as the required platform property; the worker's receipt is its registered properties. 5 vectors + 300 seeded cases against a Python model.

## 4. Worker self-reclaim (FQ3d)
- `🛰️agent/🧹️reclaim`: before the agent refuses for disk it asks the machine's disk recovery (`admitBuildDiskV1`: collectors in priority order, warden reclaim) for the room of **all** slots, in the background, once per minute, after the existing dead-work sweep. The admission never blocks; the next one (2 s later) re-measures.
- The `disk-full` refusal, which already reaches fleet status as the worker's `why`, now ends with `; recovery: running|freed|failed` (`; Bereinigung: ...`), nothing when there is no recovery or no shortage. The sidecar passes the real recovery; a machine without one says nothing extra.
- Tests: 7 vectors + 400 seeded cases against a Python model, single-flight/cooldown test, two cluster tests (recovery frees space and the worker serves; recovery fails and the refusal says so in both languages).
- Not done: the memory guard / no-headroom reasons of g1-m08, m10, m14, m16 and g1-server. The load report only carries a `why` for disk and readiness; adding the guard's own verdict (`needVerdict` facts) to the report is follow-up **FQ3f**.

## Follow-up round (coordinator note)
- Import rewrite: it exists only in the overlay copy of the agent file. The staged FQ3d and FQ3f agent files carry the real `decision/host` import; FQ3d now has `HR2b2i` (creator of that module) in its `after` list.
- FQ2c2 (rebase of FQ2c on FQ1a2, FQ1b2, FQ2a; non-ancestor paths rebased on live): queued, replaces FQ2c, precheck OK.
- FQ3e Windows backend: new strategy `windows-appcontainer` (AppContainer without the internet capability unless the policy allows the network, ACL grant on the input root and readable trees only, job object with kill-on-close, suspended start) behind `RemoteExecutionSandboxStrategyV1`; launcher is Windows PowerShell 5.1 with an encoded command, specification in `SEMIO_CONFINE_SPEC`. The confinement policy now names it for windows; `nextSlice` is gone and `backend-missing` is generic for an OS the policy gives no backend. Tests: vectors plus independent Python model (command, env, markers), launcher marker checks, order and offer, Windows-only integration test (skipped here). A worker on Windows with `auto` now offers full/denied and takes command actions.
- FQ3f: the worker's no-headroom reason now carries the memory need verdict of the smallest gate class (warden level and trigger, guard line, free memory against need and floor, swap rate) in en and de (`🛰️agent/🗣️refusal`). Vectors plus Python model.
- Why the five decline (evidence, not verified per worker): g1-server is genuinely over its memory, not a stale guard (warden guard with 8093 MB free is held by kernel pressure warn, swap-out 22.9 MB/s, 13 GB compressed, load 80, 10.3 GB admitted over 5 runs; the need rule treats the pressure and swap triggers as hard). m10, m14 and m16 run the workspace stage at 5/5 (10 h runs, 7 to 13 failed) so their guard follows real use. m08 is idle and the readers timed out (5 s) under host load 80, so its cause could not be read; with FQ3f landed `repo fleet status` names it. The thresholds themselves are unchanged: the smallest class needs floor + 2304 MB free (4352 MB on a 16 GB worker, 6400 MB on the 32 GB server), a cargo gate 6144 MB above the floor. A resume-above-floor rule is CM2g's, not changed here.

## Real-host proof of the Windows backend, and the status reader timeout
- Carrying FQ3e to g1-m05 is not possible yet: `repo fleet run --on g1-m05 --platform=win32-x64 test-file <file>` runs a catalogue operation against the worker's own replica (plus a changeset delta of the requester's working tree), and a stage is not in the working tree (stage only, no live edits). Run it as soon as FQ3a and FQ3e land: `repo fleet run --on g1-m05 --platform=win32-x64 test-file 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🔒️sandbox/🪟️windows/🧪️tests/🖥️windows/🟦️.ts`. Not run, so the launcher stays unproven on Windows.
- Status reader timeout, cause: `repo fleet status` ran 16 readers concurrently in one process with a fixed 5 s wall-clock timer per reader. At host load 90 on 10 cores the process got 15 percent of a core; readers that ran 11 to 13 s passed while eight others were declared failed after 14.7 s, and the message still said 5 s: the timer fired late because the event loop was blocked, and a reader that settled after the timer was lost. It is not specific to m08; every origin's facts (workers, storage, rates, memory) were missing at once.
- Fix FQ3g (`🚢️fleet-status/⏳️deadline`): the deadline charges at most two ticks (250 ms) between two clock ticks, so a gap the machine did not run the process in is not charged; the budget is 5 s of responsive time, the wall cap is 60 s (new text `error.timeout-wall`, en/de), both in the policy schema. Vectors plus Python model plus a starved-reader test through `collectFleetFactsV1`.
- With FQ3g and FQ3f landed `repo fleet status` can read m08's workers row and its memory verdict even at this load.

## Proof
- Precheck: all FQ stages OK incl. FQ3g (precheck8.out). Tests: 49 earlier plus 2 for FQ3g, all pass (proof9.log, proof13.log); the existing fleet-status suite was not run in the overlay (it needs a queued stage's cause schema); its three `collectFleetFactsV1` callers use budgets of 20 to 50 ms, which the tick clamp (`min(tick, budget)`) keeps.
- Overlay caveat: agent file import of `decision/host` rewritten in the overlay only; fleet-status main file taken from live in the overlay for the same missing-dependency reason.
- Not run: tsc; the Windows launcher on Windows.
