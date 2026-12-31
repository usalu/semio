# Hand-over: the graph server reads the whole graph only when somebody asks

Stage `a-whole-graph-is-read-on-request-stage`, sum `c617ac2dda6be7ae4634a68cac926eb01de22d9cc4b99a24b2d41653cb7b9db7`, 4 files.

## Why
- Measured on 31 December: a self-started read held 3,109 MB resident after 3 minutes 25 seconds, still in its preparation. After an ordered stop it began again within seconds (06:17:41 and 06:22:38).
- One read ran from 05:08 until it was ended at about 06:18. While it ran, tests and type checks waited for memory (coordinating session: 1,017 MB below zero at 06:15).
- Until the switch is live, a stopgap of the coordinating session ends every read with the reason `refresh`.

## What changes
- `🔄️refresh/🔣️.json` says `"refreshesItself": false`; `🕸️graph/🟦️.ts` asks it before a read nobody requested.
- A requested read starts by a branch of its own in `🙋️wanted/🛠️server/🟦️.ts` and is not touched (read, not tried on a running server).

## Landing
1. The folder `🔄️refresh` (3 new files): live since 06:31:42.
2. `🕸️graph/🟦️.ts`.

Way back: `base/a05cbc08…` for `🕸️graph/🟦️.ts`, then delete the three new files.

## Papers
| Paper | State |
|---|---|
| Reach | clean, two steps |
| Tests | 31 green, 3 red; the red ones are live's own (report, section 24) |
| Same two files on live's text | queued |
| Types | clean at 13:42 for the 3 changed TypeScript files (4,980 files loaded, 0 of them live's, peak 2,126 MB); the importers were not judged, the stage changes no exported line |
| Would-promote | **missing**; needs a new copy, so 28 GiB free on the hub (23.4 at 13:43) |

## Not run
- The switch on a running graph server. After the landing: no new `read-record.json` with the reason `refresh`, and one requested read that still answers.
