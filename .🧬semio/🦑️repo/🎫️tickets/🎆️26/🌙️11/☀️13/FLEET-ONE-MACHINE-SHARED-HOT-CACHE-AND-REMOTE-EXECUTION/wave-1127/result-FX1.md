# FX1 (12/07 20:25): why no land gate ever runs on a fleet worker

Sources: `repo fleet status --detail` and `--json --section=workers|fleet` (20:19-20:22, read-only), `.cache/f/sidecars/build-scheduler.log(.1)` (13:25-19:21Z, 5 400 lines, scheduler on this machine), today's 17 `land-B*.txt` logs (141 "no fleet worker verified it" lines), code: scheduler `⚖️placement`, `🧊️cooldown`, agent load report, `🚦️ready`, worker `promoteImplementationV1`. The sidecar HTTP port 8981 answers 401 without the fleet token (404 for health/status), so the CLI above is the authorised read of the same data.

Where the workers "give feedback": (1) the scheduler line `scheduler declined: <op>/<n>: N workers, M compatible, K with headroom, 0 eligible ...` with one reason per worker; (2) `scheduler refused: <op> by <host>-<pid>: <cause> (<worker text>)` with the worker's own text; (3) `repo fleet status --json --section=fleet` (load report: headroom, worker state, `why`), `--section=workers` (readiness record: stage, refusal, tree verdict, memory).

## 1. Per-worker table (20:21)
Ours: sealed snapshot of this machine `f7ba01f650b6` (promoted 16:40, 51 unpromoted changes), replica tree code `efab5d40bde1ff3e`. The sealed code of a worker is NOT published anywhere (neither load report nor readiness record): "code vs ours" is only visible in a refusal text, so the column says what the worker last said.

| worker (scheduler host label) | reachable | replica tree | gate-load report (headroom / why) | last implementation or readiness fault | gate-eligible? |
|---|---|---|---|---|---|
| g1-m01 (uelis-mac-mini-5; label shared with m07/m12/m17) | yes 3 s | diverged (14 files) | no / `no-headroom` 0 MB above floor 3276 | stage workspace failed exit 1 x5, 6 failed/3 stalled in 12 h; sealed: `Expected: repo test-file...` (usage, until 16:12) | no |
| g1-m02 (...-01-wlan) | yes | diverged (14) | no / 4 local requests wait (cargo-orchestration 1024 MB) | stage native attempt 21 (no refusal) | no |
| g1-m03 | OFFLINE 2.6 h | stale | - | - | no |
| g1-m04 linux | yes | ok | absent / `not-registered` (disk collecting: needs 1.49 M inodes, 462 k free) | stage tools; also lacks Arch=arm64 (amd64) | no (arch + disk) |
| g1-m05 windows | yes | diverged (32) | not in load list | stage native attempt 36, 19 failed; lacks Arch=arm64 | no (arch) |
| g1-m06 (...-04-lan) | yes | ok | YES busy, headroom | stage native failed exit 2 (30 attempts); sealed refusals today: not-ready 27, memory 35 | sometimes; memory class refusals |
| g1-m07 (uelis-mac-mini-7) | yes | ok | no / 1 local request waits (command 6144 MB) | stage native `source-transient` (backoff); **sealed implementation refusal: `exact managed workspace Source binding required` x59 (16:09-18:58)** | no |
| g1-m08 (semio-g1-m08) | yes | diverged (14) | no / local run-many 2925 MB waits | `Expected: repo test-file` x4 (until 16:20) | no |
| g1-m09 | NEVER wrote a record | - | - | enrolled, no readiness record | no |
| g1-m10 (semio-g1-m10) | yes | ok | no / local cargo 1804 MB waits; level `danger`, hold | Source binding x1, usage x3 (until 15:21) | no |
| g1-m11 (...-08-lan) | yes | diverged (15) | YES idle, headroom (the only idle one) | stage workspace failed exit 1 x13; **sealed implementation refusal `exact managed workspace Source binding required` x263 (13:26-19:21, still now)** | no: every gate action it takes is refused |
| g1-m12 (also labelled uelis-mac-mini-7) | yes | diverged (13) | no / local command 6144 MB waits | stage native failed exit 2 (30 attempts) | no |
| g1-m13 | OFFLINE 48 h | stale | - | - | no |
| g1-m14 (semio-g1-m14) | yes | ok | no / 0 MB above floor | `Expected: repo test-file` x43 (13:25-16:42, then gone) | no |
| g1-m15 (uelis-mini-6) | yes | stale (92 files) | not in load list | - | no |
| g1-m16 | yes | ok | no / 4 local requests wait (run 4145 MB) | Source binding x1 (13:27) | no |
| g1-m17 (uelis-mac-mini) | yes | ok | absent / `not-registered` | registry handoff refused x9 (17:15-17:26) | no |
| g1-m18 (mac) | yes | ok | no / local cargo 4027 MB waits | - | no |
| g1-server | requester | - | - | - | never (rule: worker of the asking machine) |

One idle worker in the whole fleet right now (m11), and it is the one with the stale launcher.

## 2. Reason distribution
Today's 17 land logs, 141 refused fleet attempts: no-idle-machine 105 (74 %), infrastructure 34 (24 %: stream cancel 8, cache health unreachable 7, upload too long 4, store unreachable 2, 503/507 ...), queue-timeout 1, remote-failed-local-redo 1. Inside the 105 (a line can carry several): "has room but 0 eligible" (pin or memory need) 31, **sealed implementation not the one of its replica 28**, "not ready for gate work" 20, requester's own worker 13, arch 4, cooling down 3, memory need 2, no need report 1. "0 eligible" in every count line (best seen: 2 with headroom).

Scheduler log, 13:25-19:21Z: `refused` by cause: not-ready 140 (of which **sealed implementation 83 + 8+ older, all `Source binding` or `Expected: repo test-file` or `registry handoff refused`**), memory 120 (needs 512-2304 MB, 45-1974 MB free above floor 3276), draining 4, swap/pressure/queue-order/load 5. By text of the implementation refusals (full log pair): Source binding 345 (m11 263, m07 59, 02-lan 23, m16 1, m10 1), usage 57 (m14 43, Mini-5 7, m08 4, m10 3; all ended by 16:42), registry handoff 9 (m17).
Placement lines: "not ready for gate work" is the placement text for `need.admits=false` (draining, ready() false, disk, load-saturated, lease does not fit, or the scheduler's own `refuseGate` after one memory refusal until the next report); it does not name which.

## 3. Meaning of "the sealed implementation of this machine is not the one of its replica"
Worker side, `promoteImplementationV1`: before each request the worker runs `SEMIO_REPO_SEAL=promote repo test-file` in its checkout; exit 0 proves its sealed snapshot is its replica's live tree (RX4a). Anything else becomes the typed refusal `not-ready` with that text plus the last 300 chars of its stderr. Why on every worker: (a) the sealed snapshot is per machine and replication moves the tree, never the snapshot, so every worker is behind after every landing and must promote on first use; (b) the promotion runs through the worker's installed `repo`, and that `repo` is on three machines too old to do it: `Source binding required` (launcher older than `🚀️launcher/🔖️current`, refuses every command), `Expected: repo test-file...` (an old snapshot without the promote mode, only until 16:42; resolved by the 24 h age promotion), `registry handoff refused` (seed baked for another root/registry sha). Workers do adopt new snapshots when the launcher works (usage class vanished by 16:42, g1-m14/m08/m10 now silent) but not when the launcher is stale, because the repair is exactly what `repo` cannot do.

Why m11 never recovers: readiness keeps `Ready` on a failed refresh (`refreshKeepingFailureCodes` includes `stage-failed`), so its load report says `admits=true, headroom=true, idle`; the ready loop sends a stage after native back to native for the stale-launcher signature only ONCE per digest (`bootstrapSent`, `readyBootstrapRerunV1`), and native fails exit 2 on m06/m12 (m11 workspace stage keeps failing exit 1, 13 attempts); the gate-time promote failure never feeds the ready loop at all. The scheduler then cools the worker down for `not-ready` (10, 20, 40 s, "N in a row"), and `RefusalCooldownsV1.revalidate` ends a worker-wide cool-down as soon as a fresh report says the machine admits work: the same report that keeps saying yes. Result: m11 is offered a gate action every ~80 s all day (263 refusals) and answers the same sentence each time.

## 4. Mapping to queued fixes
| reason | fix |
|---|---|
| need 6144 MB vs room 4.4-5.5 GB (cargo gate) | RX3a (queued), RX3b worker jobs |
| stale readiness records, not-ready for 12 h, "Incomplete fleet observation" | RX3f, RX3g (detail 1200 chars; the land log still cuts the worker text after ~80 chars, so the stderr tail is invisible in land logs) |
| infrastructure: store 503/507, upload too long, cache health unreachable, stream cancel | RX2b/d/e, CS2*, OPS1/RC1 |
| concurrent attempts, repeated attempts after the first infrastructure answer | TH3a (circuit breaker) |
| gates after a first failure, serial local runs | TH1 ranking (TP1c) |
| worker runs a 24 h old snapshot | RX4a (promote before each request) - but RX4a is what now surfaces the stale launcher as 28 of 105 refusals |
| arch (m04/m05), offline (m03/m13), no record (m09), requester's own worker | structural; fleet inventory, not code |
| workers busy with their own local requests ("N local requests wait", 0 MB above floor): 9 of 12 compatible workers | lending policy (`no-headroom`); not covered by a queued fix; partly RX3a (smaller declared need) |
| UNCOVERED A: a worker with a stale launcher stays `Ready/idle/headroom` and is re-offered every ~80 s | none |
| UNCOVERED B: the stale-launcher send-back to native happens once per digest and native itself fails exit 2 on m06/m12, workspace exit 1 on m01/m11, with no worker-side log on the requester | RX4a keeps stderr on the WORKER only |
| UNCOVERED C: duplicate host labels (m07 and m12 both `uelis-mac-mini-7`; m01, m17 near-duplicates): scheduler `refused ... by <host>-<pid>` cannot be attributed to an origin; fleet status itself reports `duplicate` | none |
| UNCOVERED D: `not ready for gate work` hides which of five `admits` terms is false | none |

## 5. Not implemented, why
No stage written. The decisive repair is machine-local (rebuild the launcher on g1-m11, g1-m07, g1-m12/m06 native: `🚀️launcher/📥️install/🐚️.sh`), the native-stage exit 2/1 causes are not observable from here (no worker stderr; SSH not allowed), and a ready-loop change I cannot reproduce would be unverified. Proposed stages for a next wave (each small, test-first):
1. FX1a (ready): a failed refresh whose evidence matches `staleLauncherPatterns` is evidence about the machine itself like `tooling-compiler`: drop `Ready` (new code `stale-launcher`, not in `refreshKeepingFailureCodes`), so `admits=false` and the scheduler excludes it with a typed reason instead of offering gates; allow the native send-back again after `bootstrapSent` once the native stage finished and the signature persists (backoff cap), and let the worker's promote refusal with that signature write the same marker.
2. FX1b (scheduler): typed refusal cause `implementation` with worker-wide scope and a cool-down that `revalidate` does NOT end on an `admitted` report (ends when the worker's code/readiness digest changes or after 30 min); the declined line names it.
3. FX1c (diagnostics): `need.admits` carries its first false term (code + en/de) in the load report, and the declined line prints it instead of "not ready for gate work"; refusals name the origin, not host-pid.
4. Operator now: rebuild the launcher on m11 and m07 (they are the only workers that currently accept gate work), fix duplicate host label of m07/m12 (`repo fleet hostname apply`), bring m03/m13 back, resolve m09.
