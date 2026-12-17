# FLY: flight 89 landed, post-landing state and flight 90 plan (16 Dec)

## Flight 89
- Landed 19:07:16: install rc 0, promote rc 0 (darwin-aarch64 sha256 ee29c538...), current.json generation 588bd424bd47.
- Attempts: 15:32/15:36 promotion refused (FWC green exports half landed), 16:16 E0308 direct-tool-spawn go.rs, 16:55 and 17:19 E0599 awaits_handback, 17:57 repo-cli 23 errors (BLD), 18:19 green.
- Lesson: the build child's capture is the only compile gate here; each failed flight costs 25 to 35 min; errors of all crates appear in one pass, so fix the whole list before the next flight.

## Post-landing state (19:21)
- `repo cargo check` runs natively (no stale-binary-contract); daemon crate check running (only warnings so far).
- `repo doctor`: degraded, 0 errors, 17 warnings: pinned node differs, package.json newer than published generation (run `repo dependencies ensure`), orphan `repo relay --peers g2.. ` running 14522 s with no parent (owner decision), 126 type errors (40 outside tests, library/commands 28), replicas behind (vcs 60 %).
- Fleet: 14 of 19 workers present; missing m03, m06, m07, m18, m19; low disk m13 7.9 GiB, m16 0.8 GiB; m12 memory danger; hostname clash m18/m19/m20; fleet reader "signed fleet cache could not be reached".

## Flight 90 plan
1. Gate before the freeze: BLD's cargo-check closure over every crate with uncompiled drafts (`repo cargo check`, now native), plus the bun test paths of the lanes that posted GREEN FOR FLIGHT 90 (WRV 89b admission, DET drain, CLN change-rate, LIV fallback).
2. Trigger: WRV 89b green (lost updates are the top risk); latest 3 h after the landing (22:07) with what is green then.
3. Post a 10 minute freeze in coordination.md, then 3-minute notice, then capture with `fly89-loop.sh` (fresh prefix; it re-flies promotion refusals).
4. Before capture check by grep that each half-pair is complete (method and call, schema and drive, export and import).
5. After LANDED: cargo check of daemon and repo-cli, doctor, fleet adoption check, invite lanes.

## Addendum 19:35
- Daemon crate `repo cargo check` native: exit 0.
- MCP backend: fresh `repo mcp` of generation 588bd424 works (fleet_status OK); only fronts started before the landing (claude session pid 26878, pid 7288) keep answering "backend could not be started"; reconnect the MCP client. `repo service host start` refuses: CAS image (~/.cache/semio/cas.sparsebundle) not attached on this host (owner RCU).
- Adoption 28 min after landing: 0 ready, 14 working, 5 offline; only m11 moved on (stage dependencies 3/5), m08/m12-m17/m20 are in repo-mcp (2/5) with attempts counting, m01/m02/m04/m05/m10 still in native (1/5). Fleet reader unreachable, so no per-worker adopted generation is visible; judge again at 20:05.
