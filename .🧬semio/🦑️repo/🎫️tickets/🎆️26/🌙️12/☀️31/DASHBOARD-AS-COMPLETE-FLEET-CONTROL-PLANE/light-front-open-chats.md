# 🪶️ Light front: what happens to chats that are open (31 December, 19:24)

Asked by the coordinating session before step 3. **Read** = from live's source shortly before, nothing was run for this paper. **Concluded** = follows from what was read, not shown by a run.

## Short answer
1. **Landing A (steps 1 to 3) changes no chat's server**, open or new: the switch is off. The question becomes real with **B**.
2. **An open chat keeps its old launcher** until that process ends. A landing ends no process (concluded).
3. **It does not break the connection.** The chat is connected to the native relay, not to the launcher. If the launcher ends for any reason, the relay starts a new one, and **after B that one is the light front**.
4. **A call can be lost only if the launcher ends while the call runs**; the chat then gets an error in English and German. A landing does not cause that (concluded).

## Files
- relay = `🛍️products/🦑️repo/🔨️modules/🔌️mcp/🛡️front/🧭️supervisor/🦀️.rs`; its start = `…/🛡️front/🚪️launch/🦀️.rs`
- entry = `🦑️repo/🔨️modules/📚️library/🚨️policy/🧭️entrypoints/🟦️.ts`
- launcher = `💻️os/🔨️modules/🌉️mcp/🟦️.ts`

## 1. Who keeps the old launcher, and until when

| Fact | Where | Kind |
|---|---|---|
| The relay serves `dev mcp stdio os` and starts the launcher as its child | launch 39, 142 to 146; relay 208 to 218 | read |
| The light front is chosen only at the start of a launcher, and today only with `SEMIO_MCP_LIGHT_FRONT=on` | entry 18 | read |
| B replaces exactly this line: no switch any more | B's `entrypoints`, line 18 | read |
| A running command stays with the text it loaded; an edited module is left to the next command | entry 9, 13 (docstring and pin) | read |
| The launcher's own watch looks at the published native program and the model heads, not at TypeScript files | launcher 255 to 293 | read |
| No file of A or B is loaded late by a running heavy launcher: gateway, preparer, protocol and capacity are imported at its start | launcher 3, 4, 9, 11, 49 | read |

So the old launcher stays until one of these:

| End | What comes then | Kind |
|---|---|---|
| The chat, or the app, closes the connection | relay and launcher end; if a call is open or was cancelled, up to 600 s later (relay 46, 351 to 356, 497 to 500) | read |
| The launcher crashes or is killed | the relay starts a new one after 5 s, doubling up to 60 s (relay 44, 424 to 443, 451) | read |
| The installed `repo` program changes (`current.json`, `dispatch-native.json`) | when no call is open, the relay replaces the launcher by itself (launch 152; relay 445 to 447, 485 to 494) | read |

**After B, the second and third row give an open chat the light front** (concluded: the relay starts the same command, which then runs B's line 18).
There is no end for idleness, so **memory falls gradually**, as chats are closed or restarted, not at the landing.
Whether every app closes the connection when a chat is only put aside was **not looked at**.

## 2. A chat that is open while it changes

| Question | Answer | Where | Shown by |
|---|---|---|---|
| Does the connection break? | No. The relay holds it across launcher lives | relay 1, 424 to 443 | test `a_crash_mid_call_is_typed_and_the_next_call_waits_for_the_new_backend` |
| Does the chat notice? | At a landing: nothing. If the launcher is replaced: a call made meanwhile waits up to 120 s, with progress if the client asked for it; the tool list comes from the cache; if it differs, a "list changed" notice | relay 44, 327 to 341, 402 to 408, 456 to 480 | tests `the_tool_list_is_served_from_the_snapshot_and_reconciled_when_the_backend_differs`, `an_unstartable_backend_ends_in_a_typed_bilingual_fault_and_recovers_on_its_own` |
| Does it recover by itself? | Yes, the relay retries for as long as the chat is open | relay 451, 180 to 189 | the same, and `repeated_pre_ready_failures_are_paced_and_the_waiting_client_recovers` |
| Can a call under way get lost? | Only if the launcher ends during it. Lists, `resources/read`, `prompts/get` and `ping` are sent again; **a tool call is not**: it fails with "backend lost" and may have taken effect | relay 89 to 91, 430 to 438 | the first test |
| A planned replacement (new `repo`) | waits until no call is open | relay 490 | test `a_changed_generation_restarts_only_an_idle_backend` |

These relay tests exist in the source (`🧪️tests/🔁️session-across-restart/🦀️.rs`); **I did not run them today**. The installed program of 22 December holds texts of the relay (`semio-front-init`, "closed its output and was stopped"), so it has one; that it equals today's source is **not proven**.

**Not known:** state that only the old native server held in memory (a handle, a running job) after a replacement. The relay repeats the handshake and nothing else (relay 292 to 298). This is so today at every crash; B does not change it.

## A chat that STARTS during a landing
- Steps 1 and 2: a launcher that meets a half-written set of modules waits for quiet and starts again, at most 20 free times (`🔄️reexec/🟨️.mjs` 59 to 69, 92; read).
- **Step 3 needs step 1 on the machine even with the switch off:** every new launcher imports the preparer at its start (launcher 3), and the new preparer imports `🧼️environment`. Without step 1 no new `semio` server would start there. The order "each step only when every machine has the one before" is therefore a must.
- After B: a front whose own files are half there is not covered by that restart (the process has replaced itself); the relay starts it again after 5 s or more (concluded).

## Trial on one Mac, before B goes to all
On one calm Mac with the native server, with a client of our own (`mcp-front-trial.py`), never a user's chat:
1. Start `off`, note the launcher's process, take step 3 on: the process must stay the same and calls go on.
2. With a call running, end **only that launcher** (our own process): the call must fail with "backend lost", the next one must be answered.
3. The same with `on`: the second launcher must be the light front. Compare tools and memory.
This closes what is marked concluded, except the behaviour of the apps.

## Added at 19:25: `kept-image` and old launchers
- **The lock code of the front** (`createMcpClaimLedgerV1`, the same text on live and in A) was run by itself with a forced clean-up ten times a second: the lock held for 20 s and was free only after the kill. The red case came from the test's stand-in, which dropped its lock objects.
- **Neither A nor B makes an old launcher smaller or ends it when idle.** It ends with its chat (600 s at most later). After B an open chat gets the light version when its launcher is started anew, for example by the relay after a new `repo` was installed (concluded).

## Launchers whose chat is gone (19:28, published records only): not decidable
Script `launchers-against-chats.py`: launchers from `memory.json`, chats from `agents/directory.json`.

- 48 launchers with 12 737 MB on 11 Macs; 90 chats published by these 11 Macs.
- More launchers than chats on two Macs: g1-m08 (at least 6 for 4 chats, 1558 MB) and g1-m16 (at least 8 for 7, 1712 MB). On the other nine there are at least as many chats as launchers.
- **This proves nothing either way:** the directory leaves out a chat after 30 minutes without activity (`📮️agent-mesh/🧬️schema`, `sessionGoneMs` 1 800 000), but its launcher lives as long as the chat is open. And `memory.json` lists only the largest holders and no parent process.
- `ownerAlive` in `grants.json` speaks of the launcher itself, not of its chat.
- **What would decide it:** one more field per launcher in the warden's record, "its client lives", from the parent chain the warden already walks for its tree sums (not checked whether it keeps it). Not built.

## The trial: machine and conditions (from worker-readiness, 19:28)
- **g1-m22**, second choice g1-m17 (ask remote-exec about both, they carried jobs of theirs). Not g1-m02 (10 GiB of disk), not g1-m14.
- Both only receive and hold unsent work: no restart, reset or resync of the sync, no `repo tools setup`, no clean-up, **nothing written into the checkout**. Look at `waiters.json` right before.
- Whether the native `semio-os-mcp` is there is not visible from outside: the client looks itself and **stops instead of building**.
- `mcp-front-trial.py` as it is does **not** meet this: it takes the arguments of `.mcp.json`, whose `--folder` lies in the checkout, and it does not stop a build. Before the trial it needs: a `--folder` of its own outside the checkout, a look at the published program first, and an end of its own processes as soon as a compiler starts below them.
- Launchers without a chat: worker-readiness' dry run `fleet collect … --what=leaked-processes --dry-run` named no launcher on g1-m15 and m16. Never for real, and never the class `stale-daemon`.

## Shown on the hub, 19:32: rehearsal with an invented server (`light-launcher-trial.py`, live's text, load about 78)
| | Today's launcher | Light front (live's present form, switch on) |
|---|---|---|
| Tools listed (after the start) | 10.7 s | at once, from the relay's cache |
| First answered call (after the start) | 10.7 s | 11.6 s |
| Call open while the launcher was killed | fails after 1.3 s with `backend-lost`, EN and DE | the same after 1.4 s |
| Next call | answered after 15.5 s by a new launcher | answered after 20.6 s by a new light front |
| End | nothing left | nothing left |

- **No longer only concluded, on this hub:** the INSTALLED relay (22 December) keeps the session when the launcher is killed, loses only the open call, and starts a new launcher by itself.
- The light front was started again as light because the switch was set for the whole session. That an OLD chat changes over after B follows from the same restart, but was not run (it needs B's text).
- Not shown: the real native server, its handles and jobs, a replacement after a new `repo`.

### Second rehearsal, four minutes (hub, 19:35 to 19:41, invented server, live's present light front), footprint in MB
| | Today | Light |
|---|---|---|
| Relay / native stand-in | 2 / 6 | 2 / 6 |
| Launcher, or light front | 147 to 150 | 29 to 31 |
| Preparer while it is there | none | 147 to 149 |
| **Sum in the first two minutes** | 156 to 158 | **184 to 188** |
| **Sum after the preparer left** | 155 to 157 | **37 to 38** |
| First answered call | 26.7 s after the session object was made, 18 s after the start | 16.6 s |
| Next call after the launcher was killed | 14.3 s | 26.9 s |

- So about 119 MB less per idle chat, but about 30 MB MORE while the preparer is there: 2 minutes on live, 10 s after its work with stage A.
- A lower bound for real servers of today: the fleet's launchers hold 200 to 260 MB, because they really prepare. The real native server is not in these figures.
- RSS is much higher than footprint (launcher 295, front 78 MB); the fleet's records count footprint.

### Bookings, third rehearsal (hub, 19:42 to 19:47, invented server, live's present light front), MB
| | Booked | Observed by the ledger |
|---|---|---|
| Today: launcher | 251 | 152 to 154 |
| Light: front (with the native stand-in) | 125 | 30 to 37 |
| Light: preparer | 251 | 94 to 152 |
| **Light while the preparer is there** | **376** | about 185 |
| **Light afterwards** | **125** | 36 |

- The preparer HAS a booking of its own; it is gone with the preparer (stayed 123 s, the idle time on live is 120 s; stage A makes it 10 s).
- So a light chat books 125 MB MORE than today at first and 126 MB LESS afterwards.
