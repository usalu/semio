# 🪶️ What holds the memory of the MCP services (31 December, 17:43 to 17:58)

Asked by the main session. Nothing was changed; no service was started or stopped.

## What it is
- The rows `interactive-service` that were looked at are the **`semio`** server of `.mcp.json` (`repo dev mcp stdio os …`), not `repo mcp`. Evidence: `memory.json` of the machines names the holder `bun 📜️script.ts dev mcp stdio os`.
- `repo mcp` is native: 4 MB relay + 7 to 9 MB = about 12 MB per chat (hub, 9 chats, `ps`). It books nothing.
- The hub runs no `semio` server.

## Fleet, 17:52, from published `memory.json` (only the largest holders are listed there, so this is a lower bound)
49 launchers on 11 Macs, 15 433 MB together; most 200 to 260 MB; g1-m03, m07, m10 and m20 have some of 495 to 777 MB. This figure is the launcher alone, without its native child.

## Start and end
- Started by the chat's client, one per chat, at the start of the chat.
- Ends when the client closes its input. No rule ends it when idle: it stays as long as the chat is open.
- A chat that closes while a call is open or was cancelled can keep it up to 10 minutes (native relay, `drain` = 600 s; found by lean-builds; native).

## What fills it (hub, 17:52, load 83, each module loaded in its own fresh `bun`, two runs, `footprint`)
| Loaded | Modules | Footprint | Load time |
|---|---|---|---|
| nothing | 13 | 10 / 11 MB | 0 |
| gateway only | 23 | 12 / 12 MB | 0.03 / 0.55 s |
| light front (live) | 98 | 17 / 16 MB | 0.5 / 1.2 s |
| `mcp/🟦️.ts`, heavy way | 1549 | 87 / 85 MB | 10.3 / 9.3 s |
| `🛠️dev` command | 1252 | 68 / 65 MB | 12.6 / 6.7 s |

So 85 MB is loaded code. The rest up to 200 to 260 MB comes while preparing and is not given back; which part of it is what was **not measured**.

## Booking
In `grants.json` most rows are booked at exactly observed + 128 MB (340 for 212).

## The answer that exists
Stages A and B of lean-builds (`the-light-front-is-the-only-way-stage`, `the-light-front-takes-over-stage`). Their trial with an invented server: 57 MB used, 126 MB booked. Both fit live at 17:51. Open: official tests of A (waiting in the light line, tried once), types, a measurement with the real native server.

## Stages A and B taken over (18:07 to 18:40)

- lean-builds agreed; they keep the gate and the booking and want the measured use of the new front.
- A = `the-light-front-is-the-only-way-stage`, now 34 files, stage-sum `a6a816f7…`; only two test files changed (`light-front-mends.py`). B = `the-light-front-takes-over-stage`, unchanged (`8b4743df…`).

| Red at 16:13 | Cause | State |
|---|---|---|
| `kept-image` | the stand-in dropped its lease objects; the clean-up closed them (experiment: dropped = free after 3 s, kept = held until the kill) | mended, not run yet |
| `publication-observe` | fixed 40 ms per swap; the unchanged text was green when run again (29 of 29) | mended, not run yet |
| `exchange` | linked copy: unchanged launcher files are links to live and load live's front, refused with EPERM | runs on `the-light-front-with-its-launcher-CHECK-ONLY-stage` (`light-front-with-its-launcher.py`), not run yet |

**Measurement with the real server (planned):** after A is live and before B, on one calm worker that already has the native server: `mcp-front-trial.py off 10 <log>`, `… on 10 <log>`, then `--compare`. On the hub there is no native server and none is built here.
