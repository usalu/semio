# The 21 texts of 22 December: what they did, and whether live still has it (begun 1 January 2027, 14:48)

Asked by fast-landings. State: FIRST LOOK ONLY. Names that the missing lines define were searched in live's `🏃️process`, `📁️filesystem/🧾️observation` and the build tools. A name that is gone says nothing yet about the function; each file still has to be read. Table of names: made by a scratch program from `lines-still-missing.py <list> "22.12. 0"`.

## Read so far
| File | Verdict | Why |
|---|---|---|
| `🌡️host-capacity/🎫️gate/🟦️.ts` (28 lines) with `🛡️warden/🟦️.ts` (14) | **missing, and wanted** (by reading, not tried) | see below |

### The gate does not ask the memory warden when a directory is named
- The lost text asked the warden's state whenever the directory is the machine's own, named or not (`wardenReader`).
- Live asks it only when NO directory is named (`🎫️gate/🟦️.ts:479-481`), or when the caller brings its own `warden`.
- The build's ordinary admissions always name one (`🏗️build/🌡️host-capacity/🟦️.ts`: `run`/`test` 528, `cargo` 485, root commands 188, build farm 166, growth 310, graph plan 393; `capacity run` in `⌨️command/🟦️.ts` 148) and bring none; only the preparation at line 630 does, and the lease of the remote agent.
- So while the warden says "hold, take nothing large in", an ordinary build command is, by reading, not held by that word. The gate's own look at free memory still applies, and the warden still pauses and ends.
- Also lost: the rule for a machine under memory pressure with NO fresh enforcing warden (`formatHostWardenUncoveredV1`). Its two message texts are still in the warden's schema, without anybody who uses them.
- This is the open point fast-landings named at 13:31, and the same thought as g1-m12's `ensuresHostWardenV1`.

## Names gone on live, still to read
`🎫️gate/🚪️selection` (program and tests: the native waiter's heartbeat and writer observation), `🛡️warden/🔁️loop`, `🛡️warden/🤝️handover`, `🛡️warden/📖️process`, `📜️run-record` (with `🪦️warden-note` and a test), `📡️sampling` and its two Linux files, `🪓️termination/capture-text.rs`, `🎟️admission` (with `🔁️tempfail`), `🔖️identity`, `🧑‍💻dev/♻️activation/🌐️serve`.

## No name gone
`🙋️asks`, `🪓️termination/🎟️admitted/🧪️tests`, `🚦️ready/🩺️workers`.

## Plan of the stage that gives the warden back its word (not begun; after the landing of waiting small)
Allowed by the coordinating session at 15:00: trial first, then the stage, and before it lands the figures of `hold-watch.py` (runs until 2 January, midday).

**Evidence already on live:** `🎫️gate/🚪️selection/🧪️tests/warden-admission.test.ts` imports `hostWardenUncoveredPressureV1`, which no program of live has any more, so that file cannot load. `🧪️tests/🛡️warden-hold/🟦️.ts` still has the cases of both rules ("configured machine admission refuses uncovered warning…", "uncovered warning publishes a localized cancellable wait…"). To be run over live's text as the first step.

**Part A, the hold counts for a named directory too.** The gate asks the warden when the directory is the machine's own, named or not; an isolated folder keeps its own rules. Only the gate changes.

**Part B, can be left out: pressure without a fresh enforcing warden.** New heavy work waits then. Without a warden starting by itself nobody would end that wait, so it needs an answer to "who starts the warden".

**To settle before it is laid:**
1. Order of arrival: the gate is loaded live before every command. No fixed import of a name that live's warden module does not have; otherwise a Mac with the new gate and the old warden starts no command.
2. Growth of running work (`cargo-growth`, 512 MB and more) would be held too. The running build keeps its memory and waits, while the warden waits for memory to come free. A case must show that this ends, or growth is left out of the rule.
3. Starting the warden from a named directory (g1-m12's `ensuresHostWardenV1`): tests name folders of their own and must not start one.
4. Waiting outside carries the question along already (`warden: true` in the ticket).
