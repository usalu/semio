# 🔌️ A session of the MCP server `semio` that stays without tools (31 December 2026)

**What a user meets today:** when it happens, the session has none of the server's tools for as long as it lasts, until somebody starts the server or the session anew. The client's log says `semio-os-mcp is unavailable: the server exited with null`, and before it `Live Script service capacity required`.

**Cause (proven by a test):** after its start the server gives back most of its booked memory and books it again before the next server start. When that is asked for from an event of the client's input, the call has lost the context of its booking and is refused as "not live". The booking itself is in order.

**Since when:** older than the light front. On 31 December, 00:37, the same five cases of the test failed on the texts from before the landing of 00:06:04 and on the present ones.

**How often:** `trial-off` had it in its first start. In ten counted starts on live with the front off and an invented server (`off-starts.py`, hub's load about 50) see the table below. How often real sessions met it is not known: no record shows it.

| Start | Tools after | Message |
|---|---|---|
| 1 | none | yes |
| 2 | 12.3 s | no |
| 3 | 16.3 s | no |
| 4 | 8.6 s | no |
| 5 | 14.7 s | no |
| 6 | 11.7 s | no |
| 7 | none | yes |
| 8 | 22.5 s | no |
| 9 | none | yes |
| 10 | 8.4 s | no |

**3 of 10 starts had the fault, and exactly these three got no tools.** The client asked for the tools every two seconds; that is quicker than a person and may meet the bad moment more often than a real session does.

**Mend:** `the-preparer-ends-clean-stage` (5 files). After its landing the same ten starts are made again; expected 0 of 10.

## After the landing of the mend (00:48:14)

Ten starts, front off, each proven by a real call that only the running server can answer (the list of tools alone can come from a store before a server runs, so a first series of ten without a call, 0 of 10, says little).

| Start | Tools listed after | Call | Message |
|---|---|---|---|
| 1 | 0.3 s | answered after 7.9 s | no |
| 2 | 0.1 s | answered after 4.9 s | no |
| 3 | 13.8 s | answered after 13.8 s | no |
| 4 | 0.1 s | answered after 6.8 s | no |
| 5 | 4.3 s | answered after 4.4 s | no |
| 6 | 0.1 s | answered after 14.1 s | no |
| 7 | 5.5 s | answered after 5.5 s | no |
| 8 | 4.5 s | answered after 4.5 s | no |
| 9 | 22.6 s | answered after 22.6 s | no |
| 10 | 0.1 s | answered after 5.7 s | no |

**0 of 10 had the fault, all others served.** Before the mend it was 3 of 10.

## A second fault: a session that does not end after a cancelled call

**Where:** in the installed native `repo` program, which passes the client's input on to the server. When the client leaves, its end reaches `repo`, but `repo` keeps the line to the server open as long as an answer is outstanding (process list and open files of a hung session, 31 December, 00:52, `mcp-session-hangs.py`). A call that is open but NOT cancelled is answered, and the session ends right after (3.1 s). A cancelled call that the server never answers keeps everything alive for **at most ten minutes**: `repo`, the front or gateway, the server and their bookings. (Corrected 00:59; it said "for ever" here. `🔌️mcp/🛡️front/🧭️supervisor/🦀️.rs`: a cancelled request leaves only the queue, not the requests under way, and after the client's end `repo` waits for those up to `drain` = 600 s.)

**Not the cause:** gateway and light front. Without `repo` before them they end within milliseconds.

**How much it matters:** the real native server answers a cancelled call too, once the work ends (read, not run). So the fault should show only while such a call still works, or when a server hangs. Seen only with the invented server.

**Mend:** in the native program, so with the next native release: when the client has left, a few seconds of patience, then the line to the server is closed whatever is outstanding. The text stands in `native-release-list.md`.

**Leftovers on the workers:** the records cannot tell. `grants.json` lists servers with their age, but `ownerAlive` there means the server's own process, not its client. On 31 December, 00:48, 82 servers were listed on 14 machines, 26 of them older than 5 hours; whether anybody still uses them is not in any record. This fault does not explain the old ones, because it lasts ten minutes at most. The coming counts file of the front cannot count it either: `repo` keeps the front's input open, so the front does not see that its client has left.
