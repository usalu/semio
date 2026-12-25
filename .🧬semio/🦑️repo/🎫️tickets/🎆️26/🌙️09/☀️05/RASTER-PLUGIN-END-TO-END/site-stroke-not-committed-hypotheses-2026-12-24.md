# 🖌️ Site: strokes show, undo does nothing, "Nothing to commit" (raster-colour, by reading `/private/tmp/p6/app`, 2026-12-24)

Nothing here was run. raster-site's observation file did not exist yet when this was written.

## Read, and therefore known
- The canvas preview is local: `Paint2dHost/✍️editing/🟦️.tsx` draws the held stroke and then calls `dispatch("paintStroke", …)` (`dispatchEdit`, ~line 727; stream ticks ~line 443). Seeing strokes says nothing about the guest.
- A rejected or refused dispatch is shown (`setError`, refused/superseded texts). Silence means the promise is still open, or it resolved and nothing was published.
- `static-site-shell-on-l2.patch` changes the sync tab, a command lock and auto check-in. None of its hunks gates a canvas dispatch, and I found no writability test on the way in `Paint2dHost`. Suspicion b is **not supported** by what I read; the shell's dispatch layer was not read in full.
- `worker-turn-budget` changes what a command's worker turn is lent and what its receipt states: `🧵️instance/👷️jobs/📥️staging/🧾️typed-operations/🦀️.rs:62–68`: the receipt grant is `policy.worker_turn() ∩ turn remainder` (items ×64, copy ×16; capacity, release, depth as before) instead of `preparation ∩ remainder`. Each single step is still cut to `preparation`.

## Hypotheses (unproven), most likely first
**H1. The receipt is refused because its grant is now too large for what is left of the turn.**
`⚛️reactor/🔄️turn/🩹️reconcile-drive-and-publication-receipts/🦀️.rs:178–180` refuses a receipt whose `grant` exceeds the caller's **remaining** grant, unless it was posted inside a window (then the window's start grant counts, ops `typed-operations` 135/154). The drive also runs from paths outside such a window (maintenance, projection capture, `plugin-app-impl:201`); such a receipt is checked in a later turn after others have consumed. When the browser's turn offers more than `preparation` (1024 items, 1 MiB) but less than `worker_turn` (65,536 items, 16 MiB), the receipt grant is the *whole* remainder, and any earlier consumption refuses it. Before the patch the grant was the small `preparation` and passed. Result: the turn faults, the refused publication is retired, the command never publishes.
Sign: console `original publication receipt exceeds its producer or remaining caller authority` (or `… lacks its unique family …`, `… smaller than its already received effects`).
Weak point: with the self-issued grant (`🎭️actor/🎟️retained-turn/🟦️.ts:98`: 1 Mi items, 64 MiB) the sizes fit and H1 does not happen; which grant the site's poll really lends I could not establish.

**H2. The command stays "more work" and no fault is raised.**
`typed-operations:82–86`: an unfunded drive only counts toward `producer-unfunded` when `policy_offered`, i.e. the turn offered at least `preparation` on every axis. A browser turn that offers less on one axis (capacity: Raster asks 64 MiB) is never counted: silent, forever. Old code behaved the same, so this needs a second change that made the offer smaller.

**H3. Something before it in the serial queue never ends** (Demo load: `notes-demo-hydrate-stall-2026-12-24.md`, the receiver can stand silently). Ordinary commands are serial, so a stroke waits behind it; undo of nothing does nothing and History has nothing to commit. Fits the picture as well as H1. Sign: the guest logs the command as admitted and an earlier operation never reaches a terminal state.

## Decisive experiment (one constant, for raster-build)
`🏇️mounted-owner/🦀️.rs`: `WORKER_TURN_STEPS = 1` and `WORKER_TURN_COPY_STEPS = 1` give exactly the old grants. Strokes commit → H1 (or the budget in another way). They do not → the budget is out, look at H3.

## After the coordinator's browser observations (`site-stroke-not-committed-2026-12-24.md`)

**The caller is not identified.** `HoldRetirement::relay` is right only if a pending poll is re-entered in `Recover` mode. That mode comes from a resident producer action (`🏭️producer-engine` `callback_mode`). Found, but not tied to this retirement: `close_original_effect_step_at` (`🧵️job/♻️retirement/🎟️context/🦀️.rs:60`) turns `Pending` into plain progress, so a cursor driven through it would be re-entered fresh. The holds are tool-run owners (progress presentation, entity maps, provenance), so a tool run is being retired when the plugin dies.

**Worker loop.** It stops on empty progress, exhausted items, yield or the wall, **not** when the step it just took parked the operation on an outstanding reply (`original_read_parked`); the selection outside the loop does skip parked operations. The longer budget gives more room for that second step. Fixed in the patch.

**Stroke 1 waiting.** The worker pool is pumped once, after the loop, so an outcome is consumed a turn later at the earliest; that needs `has_runnable_tool_operation` to report more work, which it does not for a parked operation. A parked operation whose reply is lost or taken by another owner is woken by nothing: this matches observations 1, 3 and 4. Not proven.

**Patch `site-host-crossing-on-p6.patch`** (uncompiled, parses): (1) the loop leaves a parked operation; (2) an `unwind` error that leaves nothing outstanding clears the retirement's route, so the first error is not replaced by "lost its retained reply"; (3) the two conditions have their own messages: "entered anew while its reply is pending" or "recovered a reply it was not waiting for". **No law with a pending crossing:** I could not identify the caller, and a test written blind would not show the defect.
