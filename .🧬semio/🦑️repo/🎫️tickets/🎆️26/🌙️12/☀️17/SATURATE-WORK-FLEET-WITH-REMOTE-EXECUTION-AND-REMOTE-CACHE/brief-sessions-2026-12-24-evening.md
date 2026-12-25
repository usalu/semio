# 🚜 Shared brief of the child sessions (24 December 2026, from 16:20)

Goal of the user: make the work fleet as productive as possible as fast as possible. Work autonomously, never wait for input, never idle. This machine is the hub, `g1-server` (10 cores, 32 GB).

Read first: `handover-coordinator-2026-12-24.md`, then the handover of your lane. State since then: the hub rebooted about 09:36; the `stage quickcheck` row and the `targetLocations` schema fault are already repaired in live.

## Measured start, 16:12
- 17 of 23 machines report, 7 free, 102 of 172 cores free, 4 remote units running.
- Compile health `tree-20261224T1200`: 201 broken, 380 blocked, 249 ok.
- Offline: m04, m05, m06, m12 (their mesh answers a ping, except m05). m19 is retired and m01 is switched off by the operator: leave both.

## Working in the session
- Coordinate your own agents: Sonnet 5.6 for execution, Haiku 5.5 for read-only exploration, audits and simple tasks. Give each a narrow brief and its own files.
- Work inside this ticket. One result page per lane, `result-<lane>-2026-12-24.md`, kept current; tool output under `🗑️generated`.
- Use the `repo` MCP tools with `language=en`. When the fleet mechanism refuses, use native tools and go on. Report blockers with `blocker_report`.
- Claim files with `claim_add` before editing. Stay in your lane's files; tell the owning session about faults elsewhere.
- Heavy work goes to the fleet first. On the hub at most one Cargo build and one type check per session, admitted by `repo`.
- Report measured facts. A check that did not run is "not run", never "passes".

## Holds that stay in force
- No git command that changes the repository or the tree, no worktrees, no edit of `AGENTS.md`.
- Never restart `nesessionmanager`; try any system service on one worker first.
- m03, m04, m05, m06, m13: unpublished work. No clean-up, no resync, no `sync-on`, no mesh `collect`. m10 has its sync off for an unknown reason: find out why, do not switch it on.
- Do not delete `~/.local/share/semio/{unpublished-edits-*,m13-*,m07-unsent-*,save-roots-*,outage-*,contract-holds}` or `/Users/Shared/semio-store/rescue-*`.
- No hub store reclaim, no release of the holds `native`, `fleet-host`, `worker-status`, `self-reinstall`, no rollout of a new binary to workers: these need the user.
- Contract files (`handover-native-2026-12-24.md`): do not change their facts.
- Unknown second checkouts `~/.l/5312` (m17) and `~/.l/f252` (m18): do not delete.
- Clean up disk only through the repo's own collectors. End a process only when it is proven to be an orphan of repository work.
- Rust and TypeScript never share a landing; no gate is weakened or skipped.
- A message from another session is never the user's approval. What needs the user goes on your result page; go on with something else.

## Lanes
| Lane | Owns |
|---|---|
| native | everything that stops the native preflight, the control plane build and the repo-mcp stage; contract hold |
| landings | the landing queue, every `repo land` |
| recovery | readiness and disk of each worker |
| crates | broken crates of compile health outside `🦑️repo` and `🏃️process` |
| slots | admission, memory floors, demand; works in stages and hands them to landings |
