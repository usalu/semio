# 🖱️ Input beside an unsettled commit (a063, 27 Dec 13:50, by reading only; nothing built or run)

## The path of one shape
1. Press and drag step the one gesture session (`🖐️gesture-owners`, `dispatch_gesture`); release emits the layer and abandons the session; the job completes and its operation publishes.
2. A move with the tool at rest is a hover: for every tool but the pen it starts a hit test (`point_query`) and the job yields until the scene of the revision it was admitted with is Ready.
3. Each step of that job calls `prepare_query(its identity)` and only then `with_query(its identity)`.

## Found by reading (proven)
- `prepare_source` overwrites the instance's scene identity with whatever it is given. A hit test admitted before a commit therefore takes the scene back to its old revision at every step, and `with_query` can never answer it `Stale`. The render's `reconcile` starts a job only when the slot's identity equals the rendered one, so after such a step it starts none. The job stays in `Worker` and its completion never comes.
- A job whose revision differs from the session's abandons a session that holds a hit test (`moved && !carries_over`) and makes its own. Two live gesture jobs of different revisions can do this to each other in turn.
- A tool change between two jobs abandons the session (`!same_utility`): a drag in flight is dropped silently, with no freeze.
- A release that meets another command's pending hit test is refused with `drawing.gesture.query-owner` (needs a hover between press and release while the tool reads as at rest).

- The older core has the same code: `🧵️mounted/🦀️.rs` and `🖐️gesture-owners/🦀️.rs` of `/Users/ueli/semio-draw-backup-2026-12-23/cut-27dbb94da19c` are byte-identical to the live tree (compared by the coordinator). No list of ours touched these lines.

## Guesses (not proven)
- That this is what a305ce9a8e1c88253 measured on e9 and e10. It fits: no pencil, plain shapes, a hover after each commit, more often under load, host answer `completion-unconfirmed`.
- Whether a host that holds its UI refresh until the move completes can deadlock even without the stale identity (hit test waits for a render, render waits for the operation).

## The same code and the two native hangs
`a_hover_move_admitted_while_the_commit_settles` never renders, so a hover hit test there may wait for a scene nobody builds; its hang may be partly the law's. Not proven either way.

## Cure (lists, not applied; the coordinator decides when)
- `input-beside-commit-law` and `input-beside-commit-owner-law`, with `input-beside-commit` (4 edits). The owner law names the new method, so it compiles only with the cure; the scene-claim law is red without it.
  1. an older hit test (lower store generation, same instance) no longer takes the scene, so it reads `Stale`;
  2. `hover_is_superseded`: a pointer move of an older revision while the session is at rest completes without effect. A move while the session owns a press is untouched, so a drag loses no point;
  3. a hover whose hit test reads `Stale` or `Unavailable` ends quietly; a failed scene and every other fault stay visible.
- Borrows of 3, by reading: `query` borrows the field `session.point_query`, `session.window_transient` is another field, and both borrows end with the tuple before `abandon`.
- Left open: a press hit test still pending when a newer hover arrives is abandoned as before (`moved && !carries_over`).
- No law yet sends a second gesture at every stage of the first commit through a host that renders; the shard law does that and is red for another, unread reason.

## The order hover, press, drag, release (14:50, same code in the sealed cut)
**Proven by reading**
- Draw declares no latest-wins target, so every pointer command is ordinary: the framework starts one only when no ordinary operation is in `Worker` or `Publishing` (`ordinary_typed_operation_unsettled`). Press, moves and release queue behind the hover. Gesture jobs therefore never overlap: **the "two live jobs abandon each other" finding above is wrong.**
- The press cannot clear the hover's query, because it has not started. The hover job alone owns the session and stays in `Worker` for as long as `with_query` answers `Pending`. Nothing bounds that wait, and the revision need not change.
- A scene job is started only by `reconcile`, which only a render calls. A hit test can claim the scene slot but cannot start the job.
**Guess**
- That in the browser failure the scene was still `Pending` 1.85 s after the commit, for want of a render or of the job's result (late or superseded scene job). I have not found which. A tool reset to Select and back changes the view, not the store revision; history and window state do not enter `SceneIdentity` (instance, base revision, generation, content revision).
- Whether a queued command keeps the revision of its admission.
**Cure**
- Edits 1.1 to 1.4 do not close this path (the revision is current). Edits 1.5 to 1.8 do, whatever the cause of the `Pending`: a hover waits at most 250 ms (4096 steps where no clock answers), then completes without an answer. A gesture job cannot see the framework's queue (`latest_wins_commands`), so it cannot end as soon as something is behind it. Presses that need a hit test still wait.
- Cost: a hover highlight can be missed while the scene is being prepared.
- Law `hover-never-holds-the-queue-law`: exactly this order; natively nothing renders, so the hover is never answered. It should also turn the hanging `a_hover_move_admitted_while_the_commit_settles` green (not proven).

## Why the scene could stay `Pending` (14:55, sealed cut)
**Proven by reading**
- Not slot exhaustion: there are 256 shell slots for one or two per revision, and `prepare_source` returns before storing the new identity when none is free, so that reads `Stale`, a fault, not `Pending`.
- `Pending` for ever needs: the slot holds the hover's identity, with `pending` or `candidate` set, and no visual of it.
- `pending` becomes a job only in `reconcile`, reached from `pending_effects`. The reactor polls that for armed instances only, and it returns early without reconciling while: a document load blocks, the turn should yield, the window roster is not ready, a mounted UI refresh is pending, preparation still progresses, or there is no snapshot-read headroom.
- `candidate` stays until the scene job's own steps complete it; a late `CancelJob` only keeps a superseded slot retiring.
**Guesses, in the order I would test them**
1. The host delivers the scene job (spawn or result) behind the command that holds its lane: the hover waits for a job that waits for the hover.
2. No snapshot-read headroom: reads not yet returned after several shapes keep `pending_effects` from reconciling (would fit a count of shapes that varies, 3 to 8).
3. The instance was no longer armed when the hover claimed the slot for a revision the last render had not prepared.

## Press wait and asking again (applied 27 Dec)
One wait for every hit test: hover 250 ms, press 10 s then `drawing.gesture.press-unanswered`. A press whose scene moved on is sent again, at most three times; it falls away if a press, Escape or another gesture command came first, or tool or selection changed.

## Remaining
- A drag begun on the old picture is not resumed; the press sent again only selects.
- The test harness cannot send effects back; the law sends the asked-again press by hand.
