# 🔭️ Watching the first two hours after B (31 December)

Two machines. `<m>` is the machine's name. Figures count only for sessions **started after B** landed there.

## The counts: `/Users/Shared/semio-store/v1/origins/<m>/mcp-front.json`

Written every 300 s by the readiness role. **The hub has none**: read `mcp-front/tally.json` in its host capacity folder instead (same counts; start times as a list `startMs`).

| Field | Says | Look for |
|---|---|---|
| `atMs` | when it was published | older than 10 minutes: nobody publishes |
| `countedAtMs` | when a front last counted | not moving although sessions start: the fronts do not count |
| `sinceMs` | since when it counts | a fresh value after hours: the file was torn and began anew |
| `starts` | sessions the front served | should rise with every new session |
| `failed.staging-failed`, `.preparer-ended`, `.not-taken-over` | sessions that found no server | anything above zero: read that machine's client log |
| `preparersRestarted` | preparations started again | rising steadily: something fails and is retried |
| `failedAnswers` | error replies sent to clients (protocol errors; a tool's own `isError` result is not counted) | rising with `failed` at zero: errors from a running server |
| `startMedianMs`, `startLongestMs` | from the front's start until its server is ready, last 50 | compare the two machines; the longest is what a user waits |

No record yet means no front has counted on that machine.

## Memory per server

| Record | Fields |
|---|---|
| `origins/<m>/grants.json` | `top[]` with `operation` = `interactive-service`: `bookedMegabytes`, `observedMegabytes`, `ageSeconds`. A front is small; a preparer is the large one and should be gone 10 s after its work. Only the 8 largest grants are listed |
| `origins/<m>/memory.json` | `subjects.top[]`: `megabytes`, `elapsedSeconds`, `pid` |

## What no published record holds

- **A single failed answer's cause**: only the client's log on that machine (`~/Library/Caches/claude-cli-nodejs/<project>/mcp-logs-semio/*.jsonl`; inferred, the hub has no such folder). The front writes `this session has no server yet: <reason>` there.
- **A session that ended late, a server that outlived its client**: the front cannot see the client's end.

## When to go back

Proposal, for the main session: go back (`repo land the-light-front-takes-over-ROLLBACK-stage`) if any session is left without tools for more than 5 minutes while its machine has a good publication, or if `failed` rises on both machines. The way back reaches sessions started afterwards.
