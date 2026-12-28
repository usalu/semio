# CAD build admission, 28 December

The exact local CAD component and all three local extension builds have entered the managed Cargo queue. The scheduler has accepted the separate Building extension action on g1-m14. At the final sample every attempt was still before its first Cargo compiler unit.

## Local admission

- Core run `20261228T020622819Z-86570-lxy8id` completed generated-source preparation and claimed release lane `p86847`. Its Cargo child needs 1,248 MB. At 02:20:56Z it was short 2,865 MB. At 02:24:33Z the latest recorded wait was 1,057 seconds, with a 2,494 MB shortfall. In one earlier sample the governor calculated a maximum of 921 MB available to this operation even after the host’s managed runs had finished.
- The extension Cargo children were PIDs 3298, 3299 and 3300 in the 02:20:56Z capacity ledger. Each asked for 1,136 MB and was 2,753 MB short. Core was already ahead of all three. Two older 8,907 MB requests were also short of memory. No evidence supports changing queue order or replacing the current requests.
- Local disk was at the soft waterline, with 21,045,690,368 bytes free against the hard floor of 14,495,514,624 bytes. The actual admission verdict was memory. Reclaiming a disk cache or switching storage cannot satisfy that verdict.

## Exact artifact and lane reuse

- The previous exact RC13 component came from `pb5dd9/t-ce555540/wasm32-wasip2/release/semio_hub_cad_component.wasm` with SHA-256 `b7bfe72d9f958e02722c7b50f3affd02abd631994097b5b926af942df4ee4b33` in release receipt `20261227T060541108Z-29816-a2566a`. The lane is absent from the current native fallback store. Current release lanes `p86847`, `p189b9`, `p1a407`, and `pe383a` have no CAD target artifact. The ticket’s current `cad-fleet` and `cad-extensions` output folders contain no delivered files.
- Keep the current shared Cargo lanes. The supported lane pool prefers compatible same-workspace, profile and crate-set reuse. A fresh lane deliberately starts empty, while shared unit cache reads still happen through the guarded build. The managed caller already chose a new available lane for the live core after preparation. The CLI has no selector for adopting a prior arbitrary lane.
- Read-only `repo cache status --json` succeeded in `20261228T022347851Z-38988-jd6pyq`. It marks the existing fallback store as Cargo-owned without a measured size and contains no exact action-result receipt for the new guest.
- The macOS missing compiler-partition notice is the repository’s declared fallback to its native machine-state store. It preceded successful generated preparation and lane acquisition. Provisioning or attaching a different partition would change storage custody and still leave the host memory gate in force.
- `repo remote-cache status` returned `Invalid remote-cache observation`. This is an observation failure. There is no verified hit or miss for an exact new component. Continue normal guarded unit caching when a current Cargo job admits.

## Fleet readiness

- The Building action `20261228T021120035Z-1036-00uwm6` passed scheduler acceptance and the exact replica cut on g1-m14. The nested Cargo run is `20261228T021239189Z-53636-ka41le` on that worker. It claimed lane `p11f1c` and asked for 1,920 MB with an initial 3,501 MB deficit. The progress counter `4 of 32` first appeared immediately after lane acquisition. It counts lane occupancy, and the next line explicitly reported memory waiting. At 02:24:33Z there were zero compiler units and the parent reported 13 minutes 10 seconds elapsed.
- g1-m08 and g1-m12 respond via the authenticated mesh. That status operation establishes reachability, distinct from Cargo eligibility. The Building scheduler’s explicit rejection for g1-m08 says it withholds tools, Cargo and run after the frozen native operation catalogue differs from its authored catalogue. Direct g1-m12 status measured 12,358,557,696 bytes free, below the local Darwin build hard floor. No healthy Cargo trust verdict was shown for it. Direct g1-m14 status measured 38.9 GB free and reported no orphan processes or zombies. g1-m21 reported launcher `stage-held`. g1-m07’s prior scheduler verdict was a sealed implementation mismatch.
- Readiness for the other apparent free hosts refused with `The fleet store could not be read`. The later exact fleet request `20261228T022108460Z-31742-qqz5vd` stopped at replica-cut preparation with `launcher-bound fleet reader unavailable`. Let the normal worker or transport recover and recheck with `repo fleet why-not-ready <origin>` and the existing signed fleet build route. A responding mesh gate alone does not clear a worker trust refusal.

The available authorized route remains the existing held requests and signed action. Wait for existing resource holders to finish naturally and keep additional heavy host work out of the way. Only a fresh declared readiness verdict and sufficient resources justify a new exact action on another worker after the existing applicable action has settled. No process, cache, shared Git state, product source or release checkout was changed during this audit.

## Long-lived local service grants

The 02:46Z process and capacity snapshot in `20261228T024630666Z-98984-ca5zt7` matched the following five live interactive services. The same still-running Codex app-server PID 90010 owns each wrapper through a live `repo dev mcp stdio os` parent. Each wrapper has a live `semio-os-mcp stdio` child and its own lifecycle reaper. No Cargo or rustc child appeared in these trees, and none of these five PIDs appeared in the capacity queue. The serving transition and retain-reservation flag are recorded for all five grants, which share one Codex session identity.

| Grant PID | Repo parent | Native MCP child | Fleet phase label | Reserved MB | Observed MB |
| --- | --- | --- | --- | ---: | ---: |
| 64868 | 64866 | 66234 | cargo source admission | 474 | 346 |
| 85706 | 85705 | 86451 | Cargo published reader | 371 | 243 |
| 11979 | 11971 | 30557 | Cargo published reader | 366 | 238 |
| 5762 | 5760 | 6288 | Cargo published reader | 366 | 238 |
| 96396 | 96389 | 97600 | Cargo workspace selection | 487 | 359 |

Fleet detail classified all five as running interactive services, with no waiting reason and no reported exclusive resource. These are service records, with no corresponding standalone Cargo run in the current local run journal for those process IDs. The last progress text can come from their bootstrap. The authored published reader publishes the label as it hashes the native executable and closes its read handle in a finally block. The published-reader text therefore does not establish a current reader wait.

The service owner’s orderly session close is the scoped release route. A process-age verdict cannot establish inactivity of its client. The declared orphan diagnostic is `repo fleet collect g1-m16 --what=leaked-processes --dry-run`. Its eligibility excludes any live grant or a still-owned process, so none of these five qualifies on the evidence above. No collection request was issued and no process was stopped.


## Compiler and fleet follow-up at 02:58 UTC

The Building action `20261228T021120035Z-1036-00uwm6` entered compilation on g1-m14. Its log explicitly describes `2042 of 8192` as the partial parent memory grant. The repeating fleet summary reused that value as a progress counter. It does not measure source units. There are 22 named Cargo compilation starts. The last was `semio-framework-actor-pack`. Near 26m51s–27m, the nested compiler requested additional grants including 623 MB for `io_base64`, 575 MB for `syn` and 609 MB for `value_sort`, with 334–527 MB available at the last recorded waits. The worker's outer 3,800 MB fleet grant, inner 2,042 MB Cargo grant, 3,276 MB reserve floor and 1,024 MB light-lane reserve all appear in those lines. The stream then repeated its summary without a later compiler line or terminal result. This proves an observed per-unit memory hold. Fresh evidence does not establish whether the same child remains blocked, whether it progressed without streamed output, or why the last recorded growth timeout produced no visible terminal result. A direct authorized mesh request for the nested run journal returned `protected` in `20261228T025803071Z-32993-h3vuz4`.

The ready/degraded native bootstrap diagnosis `20261228T025635005Z-28840-jvxpc0` names a failing `semio-framework-repo-cache-custody` compiler unit. It contains no compiler diagnostic and refers to the worker's native readiness stage. The Building action's streamed Cargo output contains no matching failure. Treat the native-stage fault and Building memory hold as separate observations.

Core retry `20261228T025335027Z-20904-06exrq` is still local. PID 20904 owns a repository launcher descendant and PID 21584, the locked offline Cargo metadata subprocess without `--no-deps`. The latter was in `tool-query` memory admission for 512 MB at 02:58:12Z, short by 3,551 MB. This explains the pins-and-lock phase before a remote build can dispatch. The original held core lane is separate.

g1-m15 and g1-m17 both answered authenticated mesh status, and both were busy with `no-headroom` in the fleet host view. g1-m15 had 5.6 GB available, 4.6 GB swap and 20.34 GB disk free. g1-m17 had 4.0 GB available, 2.4 GB swap and 31.96 GB disk free. Declared readiness reads for both refused because the fleet store could not be read, so neither has a verified Cargo eligibility or exact-cut alternative. The scope was read-only. No action was cancelled or dispatched.
