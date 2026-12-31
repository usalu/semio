# 🧮 Capacity blockers: proposed decisions (22 open, kind capacity)

Source: `🗑️generated/blockers-a.txt` in this folder. Times are local (CET). Fleet state read from `/Users/Shared/semio-store/v1/origins/<machine>/` (host.json, memory.json, waiters.json) at about 04:27 to 04:30 CET on 31 December 2026. Every machine in the table now shows memory pressure "normal", zero waiters and no queue, so the reports are history; the blockers are still `open` in the file.

Decision counts: accepted 7, deferred 1, duplicate 14, rejected 0.

## Groups by true cause

- **A. Light jobs queued behind heavy reservations (no small-job lane, unfair admission).** Primary: g1-m18-1334. Duplicates: g1-m10-1099, g1-m10-1098, g1-m10-1100, g1-m10-1103, g1-m10-1097, g1-m21-781, g1-m21-783, g1-m21-784, g1-m18-1337, g1-m18-1338, g1-m18-1340, g1-m07-992.
- **B. Reservation larger than what the host can give.** Primary: g1-m15-688 (three 4944 MB requests on 16 GB). Duplicate: g1-m18-1339 (2112 MB asked, 1960 MB available). Separate: g1-m07-994 (fixed 16282 MiB compiler child that cannot regrow).
- **C. Disk and swap nearly exhausted on one machine.** g1-m16-1233 (disk 13.3 GiB free, swap thrashing at 89 MB/s when read).
- **D. Test killed by the warden under host pressure, never retried.** g1-m21-782.
- **E. Scoped test or typecheck call timed out with no receipt.** g1-m21-786. A tooling fault, not ordinary waiting.
- **F. No eligible remote worker.** Primary: g1-m16-1232 (m01 operator-disabled, m12 sync paused by the user). Duplicate: g1-m18-1341.
- **G. Stall with no progress.** g1-m15-691: the Cargo lock resolver stopped at workspace 2 and an earlier run could not resume from partial output at workspace 87.

## Table

| id | machine | reported (CET) | cause, as the text states it | decision | group | evidence used |
|---|---|---|---|---|---|---|
| g1-m07-994 | g1-m07 | 30 Dec 20:32 | Funded compiler child is fixed at 16282 MiB and cannot regrow; release needed 5740 MiB, the image offered 4189 MiB; reclaim gave nothing. | Accepted, p1, owner lean-builds (size the compiler child to the unit and the 16 GB host) | B | Blocker text. m07 record 04:29: 4692 MB free, swap 1009 MB used, 23.7 GiB disk free, no waiters. |
| g1-m15-691 | g1-m15 | 30 Dec 19:24 | Frozen Cargo lock resolver stalled at workspace admission after the first of 254 workspaces; its 512 MB child waits for admission; an earlier run died at workspace 87 and cannot resume from partial output. | Accepted, p1, owner remote-exec (persist verified lock checkpoints). Kept apart from ordinary waits because it made no progress. | G | Blocker text. m15 record 04:27: 5138 MB free, swap 6872 MB used and growing in compressed memory, grantable 407 MB, no waiters. Whether the resolver process is still alive is not shown; not checked. |
| g1-m16-1232 | g1-m16 | 30 Dec 18:09 | Block release queued while both nominally free workers are ineligible: g1-m01 operator-disabled, g1-m12 readiness stale and replication paused on purpose. | Deferred: reason, m01 is one of the user's machines and the m12 sync pause is the user's decision; a yes from the user is needed before m01 takes our jobs. | F | Blocker text (the why-not-ready output it cites was not opened). Coordination doc (machine list and m12 rule). m16 record 04:30: 6246 MB free, swap 5334 MB used. |
| g1-m16-1233 | g1-m16 | 30 Dec 19:19 | Native pcurve admission and GLB test cannot compile under critical swap and near-full disk. | Accepted, p0, owner worker-readiness (disk and swap headroom on g1-m16). | C | Blocker text. m16 record 04:30: 13.3 GiB disk free (below 24 GiB), swap 5334 MB used, swap-out 89 MB/s, swap free 809 MB. Cause still holds. |
| g1-m18-1339 | g1-m18 | 30 Dec 19:12 | Cargo asked 2112 MB; the host had at most 1960 MB free even after managed runs ended, under external load; two test sessions queued. | Duplicate of g1-m15-688 (request above available headroom). | B | Blocker text. m18 record 04:30: 4641 MB free, no waiters. |
| g1-m15-688 | g1-m15 | 30 Dec 18:50 | Headroom at -993 MB, 10 waiters; three 4944 MB Cargo requests waiting (about 14.8 GB asked on a 16 GB host). | Accepted, p1, owner lean-builds (per-unit reservation sizes). | B | Blocker text. m15 record 04:27: 5138 MB free, grantable 407 MB, no waiters. |
| g1-m18-1334 | g1-m18 | 30 Dec 18:32 | A 256 MB single-job reservation waited behind 3072 MB and 2048 MB requests and was cancelled rather than wait. | Accepted, p1, owner worker-readiness (a small-job admission lane; small requests must not queue behind large ones). Primary of group A. | A | Blocker text. m18 record 04:30: 4641 MB free, no waiters. |
| g1-m10-1099 | g1-m10 | 30 Dec 17:59 | Read-only repo tools exec waited indefinitely for host recovery. | Duplicate of g1-m18-1334. | A | Blocker text. m10 record 04:30: 8300 MB free, 30 GiB disk free, no waiters. |
| g1-m21-782 | g1-m21 | 30 Dec 19:54 | Native WGPU test and check attempts got SIGTERM during dependency compilation while the host swapped; the warden stopped a dependency; suspended work is not retried when headroom returns. | Accepted, p1, owner worker-readiness (retry suspended work; attach the termination event to the receipt). | D | Blocker text. m21 record 04:29: 5551 MB free, swap 904 MB, 86.8 GiB disk free, no waiters. The host is calm now, so the retry gap matters more than the pressure. |
| g1-m10-1098 | g1-m10 | 30 Dec 17:57 | Focused EPS regression test has not started while the host is under memory pressure; the red run was cancelled before it started. | Duplicate of g1-m18-1334. | A | Blocker text. m10 record 04:30. |
| g1-m21-786 | g1-m21 | 30 Dec 20:50 | Scoped test and typecheck calls passed the 300 s MCP timeout without a receipt; headroom negative, six requests queued. | Accepted, p1, owner worker-readiness (bounded scoped calls stay observable and always end with a persisted receipt). | E | Blocker text. m21 record 04:29: 5551 MB free, no waiters. |
| g1-m21-784 | g1-m21 | 30 Dec 20:27 | Focused catalog tests wait for shared machine capacity. | Duplicate of g1-m18-1334. | A | Blocker text (short; no detail given). |
| g1-m21-783 | g1-m21 | 30 Dec 20:12 | Repository tool execution waits for memory while a release is running. | Duplicate of g1-m18-1334. | A | Blocker text. m21 record 04:29. |
| g1-m21-781 | g1-m21 | 30 Dec 19:45 | Bore test waits for machine capacity. | Duplicate of g1-m18-1334. | A | Blocker text (short; no detail given). |
| g1-m18-1341 | g1-m18 | 30 Dec 19:23 | Managed Chromium release retry queued behind host memory reservations; fleet hosts receive-only, busy or lacking readiness. | Duplicate of g1-m16-1232 (no eligible remote worker). | F | Blocker text. m18 record 04:30: 4641 MB free, no waiters. Other machines' readiness not read. |
| g1-m18-1340 | g1-m18 | 30 Dec 19:16 | A narrow PSD library test went through the Cargo ingress gate; host memory pressure prevents immediate verification. | Duplicate of g1-m18-1334. | A | Blocker text. m18 record 04:30. |
| g1-m10-1103 | g1-m10 | 30 Dec 19:01 | Two repo test-rust requests pending; no Rust compile or test result yet. | Duplicate of g1-m18-1334. | A | Blocker text. m10 record 04:30. |
| g1-m18-1338 | g1-m18 | 30 Dec 18:45 | Lightweight IFC test waits behind capacity reservations. | Duplicate of g1-m18-1334. | A | Blocker text. |
| g1-m18-1337 | g1-m18 | 30 Dec 18:45 | Managed Chromium acceptance waited over two minutes behind reservations and a busy ledger; no unmanaged browser was started. | Duplicate of g1-m18-1334 (its request that the ledger report the holder is a separate, small item for worker-readiness). | A | Blocker text. m18 record 04:30. |
| g1-m07-992 | g1-m07 | 30 Dec 18:34 | Online Cargo lock update waits for capacity behind an active release. | Duplicate of g1-m18-1334. | A | Blocker text. m07 record 04:29: 4692 MB free, waiters 0. |
| g1-m10-1100 | g1-m10 | 30 Dec 18:24 | Repository test and tool commands wait for host recovery. | Duplicate of g1-m18-1334. | A | Blocker text. m10 record 04:30. |
| g1-m10-1097 | g1-m10 | 30 Dec 17:52 | Animation integration target not compiled or run while native build capacity is occupied. | Duplicate of g1-m18-1334. | A | Blocker text. m10 record 04:30. |

## Notes on the decisions

- Group A has 13 ids in total, all sharing the cause "small work queued behind large reservations on one host". The root fix is the admission lane on g1-m18-1334. Duplicates are judged from the text only; ledger history was not read.
- Blockers are accepted only as capacity items with a named owning stream. Nothing here changes a mark, a class mark, a machine's operator setting or a user-held decision.
- Not read: the evidence logs and ticket files named in the blockers, and the records of g1-m01, g1-m12 and the hub. Nothing under other machines' `.cache` or logs was opened.

## Not shown, or unsure

- g1-m15-691: whether the resolver is still alive. Not shown in the text; not checked.
- g1-m10-1099 says "waits indefinitely". The text does not show whether it made progress. It is kept in group A; if the coordinator sees it as a stall, move it to group G.
- Short blockers g1-m21-784, g1-m21-781 and g1-m10-1098 give no detail beyond "waits for capacity"; their duplicate status rests on that line alone.
- Fleet records are a snapshot taken after every firstAt time (17:52 to 20:50 CET, 30 December), so they cannot show whether the original waits ended in a result.
