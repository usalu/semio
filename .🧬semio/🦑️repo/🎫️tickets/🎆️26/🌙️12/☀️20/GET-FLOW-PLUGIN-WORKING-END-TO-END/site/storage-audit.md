
## Rust payload lane readiness, 23:09 UTC

Read-only fleet status showed g1-m21 worker `ready`, one-second heartbeat, workspace stage, 112.36 GB free; host execution idle with headroom and no queue. The status reader warned of a five-second timeout and `fleet why-not-ready` could not read the fleet store, so serving and exact source-pin eligibility are unproven. Local replica daemon PID 23215 reported ready, 815 ms heartbeat; the current local cut included g1-m21 segment 2/31147 bytes, timestamp 1798326523850, about 50 seconds old when inspected. No fleet task was submitted.

Local capacity reported disk hard with 11,256,770,560 bytes free and memory headroom -1265 MB, 13 grants and eight waiting. The ledger reports 13,791,707,136 bytes nominally reclaimable in the mounted dependencies image, but that is not proof of an admitted safe reclaim; the earlier owner GC was unsuccessful and active owners remain protected. No new proven inactive local candidate or admitted local test route was found.

## Replica cut staleness, 23:20 UTC

`repo replica status --local` verified daemon PID 23215 with 559 ms heartbeat and reported staged binary digest `fb1d489bee6b1ff43b9af8d6533f8103549c396a83b92c89f23950efc9ef9ce7`. Immediately thereafter `.cache/f/replica-cut.json` had age 216,581 ms, 24 origins and 1003 bytes. Live schema `fleet-status/🧬️schema/🔣️.json:5753` specifies 2000 ms heartbeat, 30000 ms freshness, at most 512 origins and 65536 bytes. The sample is well under the size limits. A staged binary is not proof of the running daemon generation.

In current source, `replica/🏃️daemon/🦀️.rs:642` publishes only after a complete loop step, after operations including follow and git. `🏃️daemon/🩺️report/🦀️.rs:131–155` silently refuses oversized records or failed writes and defines `LiveCut::beat` for a long publish pass. A bounded source search found calls to `beat` only in unit tests, not production. Long operations before the loop tick could thus explain a stale cut alongside an independently fresh heartbeat, but neither a long active step nor matching running code was proven. No supported on-demand bounded cut refresh was established, and no restart or mutation was performed.

## Idle image compaction, 23:46 UTC

`repo cache status` reported dependencies image `.cache/b/d` mounted, 17,210,318,848 host allocated bytes, 3,197,800,448 used, and 14,012,518,400 nominal reclaimable. Registry snapshot from `repo leases status` showed shared live holders for products, tools and graph, but none for dependencies; a missing registry row is not proof that its exclusive lease will succeed. Graph remains active.

`repo cache --help` documents automatic return of idle image blocks as part of `repo cache gc`, subject to ownership. The previously attempted idle dependency collection failed. Current `🏗️build/🧹️cache-gc/🛌️idle/🟦️.ts` defines a bounded, non-waiting exclusive `compactOnIdleV1`, but bounded source search found no production call. The actual `⌨️command/🟦️.ts:408–429` routes `--idle` to dependency-generation collection and image settling, not this compactor. The image-drain module describes a CLI option, but that option has no current command binding or help entry. Therefore no additional supported targeted image compaction command or proof of reclaimability was identified; no image was detached or mutated.

## Scheduler memory, 02:53 UTC

`repo capacity status --json --summary` reported 4196 MB available, 2457 MB floor, -1197 MB admitted headroom, 14 grants and seven waiters. The Flow graph PID 33417 was first listed, requesting 1536 MB with memory refusal; later requests reported queue order. `--charges` shortly afterward reported 8167 MB committed and 1810 MB unrealized, with headroom -615 MB, demonstrating a moving sample. Two largest observed grant owners were PIDs 44312 and 44307 at 1523 and 1479 MB respectively. PID 48977 is a progressing NodeGraph Rust wasm owner with active compiler custody according to `repo leases status --json`.

A read-only PID existence check found all sampled grant owners, including these and long-lived interactive services, alive. No orphan grant or independently safe cancellation was established. Wait for managed admission as live work completes; observation commands are `repo capacity status --json --charges` and `repo leases status --json`. No work or resource state was changed.

## Image route recheck, 02:59 UTC

Current source still has no caller of `compactOnIdleV1`; the idle command only calls `runIdleCacheCollectionV1`. Live ledger: dependency image host allocated 17,022,742,528 bytes, used 3,197,837,312, nominal reclaimable 13,824,905,216. Lease registry showed no dependency holder, but active products/tools and compiler images were shared held. Registry absence does not prove exclusive custody or successful reclamation. No new supported targeted online/idle owner command or secondary safe reclaim was established; no physical operation was attempted.

## Restart-hold check, 13:54 UTC

The exact-lane owner `🦀️cargo/🗃️unit-cache/🧹️gc/🎯️selected/🟦️.ts` refuses a lane while `laneRestartHeldV1`, a live owner, build claim or compiler is present, and repeats guards on removal. The lane owner exposes guarded hold extension; this bounded search found no public authenticated early-abandon operation. No hold was bypassed.

A read-only inventory of recorded lane sizes over 100 MiB (`20261227T135405014Z-64134-32d9wb`) found the two held old Flow lanes and the Forms peer lane, with no additional eligible candidate established. Hold expiry in metadata is `p06c2ef` 14:11:08.046 UTC and `p22f75e` 14:13:04.828 UTC (`20261227T135412757Z-64349-zawte3`). Expiry is the next natural opportunity for the existing exact-lane owner to recheck all guards, not automatic permission or a guarantee of reclaim. Nothing was deleted or altered.
