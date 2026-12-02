# Stream-mux disconnects in browser scenarios

## Signature (5 reports: k2300-machines-update, m0500-history, m0500-machines-all, n0810-historyedit, n0810-machines-all)
`interrupted while the page was loading` at T, `can't establish` at T+0.2 s (the channel's 250 ms reconnect), then another `can't establish` every 20.5 s (Firefox's own connect timeout / failed-reconnect delay), 1 to 4 times. T is arbitrary (74 s to 937 s into a run), never at a page load; no navigation in the run (one `browsingContext.navigate`). "While the page was loading" is Firefox's generic text for a socket killed abnormally.

## Server side is exonerated
- Upgrade path (`🧑‍💻dev/🔌️vite-plugins/🔀️stream-mux-server`): `ws` `noServer` acceptor, async only for the one-time `import("ws")`; no backlog or connection limit; handshake answers in 1 to 9 ms.
- Probes against the live 6022 server: 50 concurrent handshakes (max 2 ms), 900 connect/close churn sockets (0 bad), Firefox-shaped raw upgrade requests including split writes (101 with the subprotocol; foreign Origin destroyed by design).
- 15 min of continuous handshake + HTTP probing every 200 ms during an active Firefox run: 4391 samples, worst 76 ms, 0 failures. The dev log has no restart or error near any of the 5 timestamps (restarts only 02:42, 02:56, 03:15, 09:04).
So "dev server not accepting the channel for ~20 s" is not what happens.

## Root cause (client)
`StreamMuxChannelV1.arm()` declared the link dead after 25 s without a received frame by running a timer that closes the socket. The pages run multi-second synchronous tasks (the reports show 4 s gaps in the console right before the first error; the Process scenarios replay and render BREP on the main thread). When the page stalls, the server's 10 s beats sit queued behind the stall, the due timer runs first, and the healthy link is closed by the page itself: Firefox logs the abnormal close, the 250 ms reconnect then fails inside Firefox's failed-connection delay, and each retry costs the 20 s timeout.

## Fix
`🔨️modules/🚪️io/🔀️stream-mux/🟦️.ts` `arm()`: when the watchdog timer itself fires later than `deadAfterMs + beatMs` after it was armed, the silence was the page's own stall, so it re-arms instead of closing. A truly silent server is still closed after the next 25 s.
Law: `🧪️tests/🧫️contract/🟦️.ts` "keeps a link whose silence was the page's own stall..." (fails without the fix: expected 1 close to be 0; 82 pass with it). Oracle is the explicit timer arithmetic of the contract bounds, run in vitest in-source mode with a scratch config.

## Harness
`verify-process-firefox-bidi.ts`: the `/semio-stream-mux` exclusions were removed again (3 places); stream-mux errors count as failures.

## Not proven
No Firefox rerun was made (an acceptance run was active); the stall-then-close link was derived from the timing signature plus the code path, not observed. If errors persist after this, the next suspect is a Firefox-side reconnect delay after any close, and the test to add is a connection-budget law counting closes per run.

## Follow-up: o1545 machines-all / machines-update (after the watchdog fix)
- Each report holds ONE document load (one navigate, one `transform freshness` banner); no reload or navigation. In both, the two errors carry the same timestamp (machines-update 93.1 s, machines-all 725.6 s) right after a console gap (79.3 s to 93.1 s: a ~14 s main-thread stall). That is one failed connect attempt (Firefox logs both texts for a socket closed while CONNECTING), not a killed established link. The 14 s stall is below the 25 s watchdog, so the first fix could not apply.
- Cause: `StreamMuxChannelV1.release()` closed the idle link when the 5 s linger timer fired. During a page stall the socket has opened at network level but its `open` event is still queued, so `readyState` is CONNECTING when the (earlier-queued) linger timer runs: `shut()` calls `socket.close()` on a handshake that was succeeding. Firefox logs `interrupted while the page was loading` plus `can't establish`, and the next stream pays the browser's failed-connect delay.
- Fix: the linger timer re-arms instead of closing while the link is not open. Law "never closes a link that is still connecting when the idle linger runs" (83 tests pass; the pre-fix code closes at the first linger).
- Verification: gated browser run `TAG=mx1-machines-update` (port 9576, preload `ws-trace-preload.js` logging every WebSocket new/open/close/error, `close()` caller stack and main-thread stalls as `[wstrace]` console lines) is queued behind the capacity gate (position 6 for 25+ min, memory floor); its report will land in `🗑️generated/mx1-machines-update-report.json`. Not yet confirmed in a browser.
