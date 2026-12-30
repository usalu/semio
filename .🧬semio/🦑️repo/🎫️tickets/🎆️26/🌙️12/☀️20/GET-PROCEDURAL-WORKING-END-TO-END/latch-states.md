# Window tick latch: states and who sends the next tick (27 Dec)

Fields: `armed` (a tick was dispatched and has not run), `fresh` (never ticked), `unfinished` (work left), `owed` (a tick or new inputs arrived while answers were in flight), `in_flight` (extension answers outstanding). `window_tick_owed` = not cancelled, not halted, `(fresh || unfinished) && !armed && in_flight == 0`. After `latch-never-strands.py`.

## Transitions

| Event | Effect |
|---|---|
| latch admitted | `fresh` |
| `arm_window_tick`, `in_flight == 0` | `armed`, clears `fresh`, `owed`; the caller dispatches |
| `arm_window_tick`, `in_flight > 0` | `owed`; nothing dispatched |
| `arm_window_tick`, already `armed` or halted | nothing |
| tick runs (`begin_window_tick`) | clears `armed` |
| tick noted (`note_window_tick_outcome`, `publish_..._evaluation`) | `unfinished` as noted, `in_flight += sent`; `owed` kept |
| inputs moved (`note_window_inputs_moved`: document stamp, gesture, new content) | `unfinished`; `owed` too if `in_flight > 0` |
| answer settled by a receiver (`settle_window_extension`) | `in_flight -= 1`; last one with `owed`: `unfinished`, clears `owed`. Never arms |
| answer given up (`settle_flow_window_reply`, `give_up`) | `in_flight -= 1`; `unfinished = owed`, clears `owed`. Never arms |
| answer settled by the flow editor's resolve job (same, `give_up = false`) | arms when work is left; that job dispatches the tick |
| cancel | whole latch reset, evaluation cancelled until resumed |
| abandon | clears `unfinished`, `fresh`, `owed` |

## Reachable states with work left

| State | Who sends the next tick |
|---|---|
| `fresh` | the `previewEval` run job (`Dispatch`), or `pending_effects` starting a run |
| `unfinished`, idle (not armed, `in_flight 0`) | the run job (woken by the receiver or the gesture); `pending_effects` starts a run when none is active; an inline continuation |
| `armed` | the caller that armed it (run job `port.dispatch`, a command's effect, the flow resolve job) |
| `in_flight > 0` (with or without `owed`, `unfinished`) | the last answer's settlement turns it into the idle `unfinished` state |
| answer given up, `owed` was set | idle `unfinished`: the run job |
| answer given up, `owed` not set | none, on purpose: a fault for the current inputs stops |

## Remaining hole

`armed` with a dispatch that the host refuses or drops before the guest runs it (seen: `flowEvalTick` refused with "before any capacity was measured") stays armed: nobody sends. Only the host repeating the dispatch (in the published shell) recovers it. A guest-side answer would be to disarm on a reported dispatch failure; not implemented.
Also not covered: an extension answer that never arrives keeps `in_flight > 0` until a cancel.

## Law

`flow host 🧪️tests/.../🧫️fixtures/🔒️latch-transitions.json` with its test in the bridge laws: inputs moved / tick during flight then accepted; given up after moved inputs; fault for current inputs stops; two in flight; cancel. A rejected (overtaken) publication does not touch the latch beyond the settlement the receiver already did, so it is the "accepted" row; its own law is `stale-publication` in the plugin tests. Not compiled.
