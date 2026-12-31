# 🪶️ The light front of the MCP server `semio` (stage, 30 December 2026)

`mcp-light-front-r2-stage`, 27 files, sum `d3ba22b9…`. Lands switched off (`SEMIO_MCP_LIGHT_FRONT=on` switches one server on). Open sessions keep their server until they end.

**What it is for.** Every session starts a heavy server (on the workers about 220 MB used, 350 booked, 7 to 8 per machine). The front keeps the client's pipe and the native server and starts the heavy preparer only while there is something to prepare.

**Saving per machine with 8 such servers (m10, 22:18), use and booking apart:**

| | Used | Booked (what the gate counts) |
|---|---|---|
| Today, measured | 1,845 MB | 2,869 MB |
| With the light front, estimated | the front 34 to 50 MB each (remote-cache-exec) plus the native server, whose size is NOT measured | front plus 64 MB: about 100 to 115 each, 800 to 920 together, if the gate charges what the front asks for (being checked) |
| Saving, estimated | not known until the first watched sessions | about 1.9 to 2.1 GB |
| Without the server (question 5f, the user's) | 1,845 MB | 2,869 MB |

On ten of the fifteen machines the booked and the reserved figure are the same; they differ on m02, m06, m08, m12 and m22 (`service-bookings-2026-12-30.md`). It comes back only as sessions start anew.

**How often sessions start (memory.json, 22:04):** of the 8 servers on g1-m10 seven were 6 to 35 minutes old, one almost 6 hours. Every start stages the catalogue and the native program anew. On g1-m22 a server of 7 minutes stood at 581 MB, the seven others (23 to 98 minutes) at 204 to 222; probably the preparing, not proven. How often a staging really builds is not published anywhere; the first watched sessions must show it.

**OFFICIAL, 22:00:** 223 of 224 green, publication-observe 29 of 29. The red one, "the declared owners cover the generated mounts of the workspace graph", can never be green in a copy with links (green on live, 22:01); accepted by the main session. would-promote: promotable.

## An unsteady test, on live as well

`publication-observe` failed one of 29 on the stage by hand (a missed swap). Live's own text of that file gave 18, 18 and 19 of 19 in three runs, each time another case (remote-cache-exec, about 11:15, hub, load about 40; `after-0030.md` of FAST-LANDINGS-AND-TESTS, point 40). Timing is supposed, not proven. The two texts have not been run side by side on the same evening.

## The trial after the landing

`mcp-front-trial.py on|off <minutes> <log>`: a client of its own, no session of the user. Compares with `--compare`. **Differs from the wish of the main session in one point:** `leases_status`, `capacity_status` and `show_projects` are tools of the OTHER server (`repo mcp`). The trial calls up to three tools of `semio` that declare themselves read-only and need no argument.
**To clear before the start:** the entry in .mcp.json names a target to generate the catalogue (`--catalog-target @semio-tech/s-dev-composition:generate`). Whether a start on the hub sets off a build by that is not known yet.
