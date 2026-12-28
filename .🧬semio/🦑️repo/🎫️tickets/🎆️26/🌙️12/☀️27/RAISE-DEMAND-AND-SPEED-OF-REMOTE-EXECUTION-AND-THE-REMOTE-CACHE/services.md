# 🛎️ Long-running services on the workers, 27 December 2026, 09:40

Read-only from what the machines publish (`services-census.py`). Each machine names only its 12 largest processes and 8 largest bookings, so small ones are missing. 61 service bookings; 47 `mcp stdio os` servers visible with 17.1 GB (median 306 MB each, 196 to 798). Besides them only the graph services and one browser tool.

## What can be said about their clients

- Every server visible with its parent has one; none hangs on process 1. For 19 the parent is not published.
- The parent is always the small `repo` launcher. **Whether a client still sits behind it is not visible from outside**, nor is the last request: neither is recorded or published. Reading it needs a look on the machine itself.
- The server ends when its input closes (`🌉️mcp/📡️stdio/🚪️gateway/🟦️.ts`, `client … on("close") → stop(0)`), so an old one most likely still has a client that keeps the pipe open. No leftover is proven, as on 23 December.
- 1 to 3 % CPU without pause, for 17 hours and more: they are not fully at rest.

## 1. For the user: what could be closed

Servers older than 3 hours: 21 with 6.2 GB. A server belongs to one conversation or window of an app; which one is not recorded. Closing the app ends all its servers; whether closing a single conversation is enough is not tested.

| Machine | Old servers | MB | Sessions there (last active) | Suggestion |
|---|---|---|---|---|
| g1-m11 | 7, 4 to 12 h | 1,799 | 11, most of them at work | close conversations no longer needed, app stays |
| g1-m22 | 4, 17 to 18 h | 1,335 | 12, half of them at work | same |
| g1-m16 | 4, 18 to 19 h | 1,309 | 1 Codex idle for 30 min, 1 other idle | **quit and reopen the ChatGPT app**: the best candidate |
| g1-m18 | 3, 9 to 19 h | 1,113 | 9, a third at work | close conversations no longer needed |
| g1-m08 | 3, 4 to 18 h | 660 | 1 Codex and 1 other, both at work | when they are done |

The apps themselves (ChatGPT, Claude) hold 0.5 to 7.4 GB per machine, most on g1-m11; that includes open conversations.

## 2. The lasting change: what exists

| Wanted | State |
|---|---|
| ends when the input closes | exists, works by the code |
| finds servers whose client is gone | landed (`mcp-leftover-stage`), found none so far |
| ends its heavy part after a quiet time and comes back by itself | **written, never landed:** `mcp-idle-release-stage`, TypeScript, 6 files, 12 tests. A small front keeps the client's pipe and starts the large process again at the next request, so the client notices nothing. Only `📜️script.ts` has moved on live and needs a merge. The real run is missing; it builds the native server |
| several sessions share one server | does not exist. An HTTP server for several clients exists as a separate tool (`os-mcp-http`); whether sessions are kept apart there is not checked |

Limits of `mcp-idle-release-stage`: it releases only sessions that did nothing but list, read or search. Whoever prepared or opened something keeps the large process, because state lives in it. It works only for servers started after it reaches a machine. How many sessions are of the first kind is unknown.

## 3. Proposal

Replaced by `mcp-front-design.md` after a measurement: a light front for every session, with the heavy process only while it prepares something. `mcp-idle-release-stage` is then not needed. No sharing, and no end merely for "no request for N hours".
