# Gateway discovery hold

## Root cause
The 20 s `DiscoveryHold` bound was a timer whose only action was `answerEmpty`, and `answerEmpty` does nothing unless the frame is still in the gateway queue. The queue entry is removed in three places that do not answer the request:

- the handshake completes (or `begin()` runs in modern mode) and `queue.splice(0)` forwards every queued frame to the native child;
- a restart replays queued frames to the new child;
- a ready gateway dispatches a discovery request straight to the child, and no bound was ever armed for it.

From then on the timer fired as a no-op, and the only party who could answer was the child. The child reads its component models under the same lease contention (`cargo:published-reader` waits), so it stayed silent. The gateway sent no list_changed either, because it believed the request was answered by the server. Result: initialize answered by the warm reply, `tools/list` never answered, zero tools for the session.

Not the cause (checked): the timer is not cleared on the failure path, and the `expected` promise only widens what is held. `serveUsable` runs `probe.fingerprint` and `probe.snapshot` synchronously in the gateway process, but that blocks for a bounded time, not 240 s.

## Fix
`📡️stdio/🚪️gateway/🟦️.ts`: the bound is now tracked per request id (`deadlines`), independent of where the request is.

- Armed on arrival of any discovery request in every non-failed state: held in warming, in modern mode, queued during a restart, and forwarded to a ready child.
- On expiry: the request is removed from the queue if it is still there, otherwise its id is remembered in `late`; the empty WarmDiscovery lists answer.
- When the real response arrives (current or retiring child): the deadline is cancelled; if the id is `late` the response is dropped and `list_changed` is announced, so the client refetches the real lists.
- If a child exits or crashes holding a `late` id, no second error is sent.
- Cancelled notifications, `fail()` and `clientClosed()` cancel deadlines.

Schema description of `DiscoveryHold` in `🧬️schema/🔣️.json` now states the guarantee holds in every state.

## Tests
New journeys in `🧪️tests/🔣️.json` `discoveryHolds`: forwarded to a silent child after handshake; held, then forwarded at handshake to a silent child; answered by the child in time (no second answer). The first two failed before the fix. `repo test-file -- 🧪️tests/🟦️.ts`: 66 pass, 0 fail. `repo typecheck` on the gateway: passed.

## Open
Only discovery has the bound. Other requests to a blocked child still wait for it, which is the intended behaviour. The launcher admission (`admit` lease waits in `serveUsable`) is unchanged; a long lease wait now only delays the real lists, not the empty answer.
