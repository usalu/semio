# ✊️ Nest: live edits of a running tool run

## Status (23 Dec, 22:45)

**The framework and puzzle crates do not compile yet, and no Rust test has run.** The locked check stops in `semio-ui-scene-plane`, before any crate of this change: `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🔤️text-overlay/📏️lines/🦀️.rs` is declared but absent on this Mac (another team's file, not in git).

Review findings, all fixed in the sources and not yet compiled:

1. Three builder signatures and the export had been overwritten at 21:22 by another writer; reapplied.
2. `ToolRunRebase` is gone, so nothing to export.
3. Accept hands a resident job an empty `hold` first and waits for its restatement.
4. New `fn restating(&self) -> bool`: accept waits for a restatement of any number of ticks.
5. The tick writer always records `retract_to(0)` (fixture row added).

Also: every accept wait is bounded (parked or completed while restating, or 16384 turns, refuses with `acceptStalledStep`); hold delivery is keyed on the ledgers' source revisions, so a fast drag cannot starve it; the presentation error path no longer drops an alias.

**Puzzle not compiled, waits for the terrain originals** (`surface-terrain`, pulled through `semio-os-infinite`). Both implementers (3d fill, 5d planner) were checked by reading only.

Local stand-in written for a missing original: `🖱️ui/🎬️scene/🔤️text-overlay/📏️lines/🦀️.rs` (from its law, fixtures and TypeScript twin).

## Implemented

| Change | Where (under `🧰️framework`) |
| --- | --- |
| `ToolRunRetargetableJob<C, S, M>`: `rebind(identity, base) -> ToolRunRebase`, `hold(&[&M])` | `…/🔌️plugin/📜️declaration/⏯️tool-run`, the five builder signatures |
| Driver delivers `hold` when the provisional generation moves (stream, commit, abort), no generation bump, wakes the job | `…/⏯️tool-run/🧵️instance/👀️generation-watch-and-turn-driver` |
| Release by commit waits for the publication, so `rebind` comes first | same, plus `ToolOperations::document_publication_in_flight` |
| Resident job rebound only between ticks | same (before, `retargetable()` answered `None` with a tick in flight and the job was closed and rebuilt) |
| Accept waits for a pending edit and, for `Restate` jobs, for the restating tick | `…/🧵️instance/🎟️job-admission-and-finalize-turn` |
| Last complete payload lent across generations, also while a ranged one assembles | `🔨️modules/⏯️tool-run/📊️progress/🪟️presentation`, `📨️payload/🌊️stream` |
| A tick emitted by a job that waits in the same step is still received | `…/⏯️tool-run/🔁️refold-finalize-and-entry` (`has_pending_work`) |
| Puzzle 3d fill and 5d planner updated (`Keep`, `hold` ignored); 5d holds the concrete 3d job | `✏️s/🔌️plugins/🧩️puzzle` (`…/🪣️fill`, `…/🧠️precompute`, modes `Cargo.toml`) |

## Differences from the research recommendation

- `restating()` on the job: the driver cannot know from a tick whether a restatement is complete.
- `hold` passes `&[&M]` and includes continuous-control presses and typing runs, not only gestures.

## Tests written, not run

- `🔌️plugin/🧪️tests/🧪️gesture/✊️tool-run-live-edits` (in `semio-plugin-tests-07-3`), corpus `liveEdits` in `🧫️fixtures/⏯️tool-run`: rebind keeps the payload and hands the base; hold on stream and abort, parked job wakes, generation unchanged; release follows the commit's rebind; accept right after a move (complete run, dispatched and already committed), one edit, one undo; a restatement over several ticks; accept right after an aborted drag; a job that never catches up is refused by name. The laws for findings 3 to 5 have not been run against the old code either.
- Presentation law `a_later_generation_keeps_the_last_payload_until_a_complete_one_replaces_it` with `🧫️fixtures/🪢️lent-payload`.
- No third-party oracle was added for these laws.

## To run when the queue opens

```
/usr/bin/lockf -k "<remodel build.lock>" repo cargo --store=shared --configuration=prototype -- test --no-run \
  -p semio-framework-tool-run-presentation -p semio-plugin-tests-07-3 -p semio-plugin-tests-06 -p semio-plugin-tests-09 -p semio-plugin-tests-13 -p semio-plugin-tests-07
```

then the tests without the lock; then `cargo check` of the puzzle 3d modes, 3d editor, 5d editor natively and for `wasm32-wasip2`.

## Evidence so far

| Command | Result |
| --- | --- |
| `rustc -Z parse-crate-root-only` on the edited sources | parses |
| `repo fleet run --on=any cargo check` | refused: `Fleet observation exceeded 8000 ms waiting for readiness reader` |
| `repo test-file …/⏯️tool-run/🧪️tests/🧪️conformance/🟦️.ts` | 28 pass, 0 fail |
| locked check, `live-edits-locked-cargo.sh` | exit 101: missing `text-overlay/📏️lines/🦀️.rs` |
| local `repo cargo … test --no-run` (before the new rules) | waited for capacity about 9 min, stopped (exit 130), compiled nothing |

## Not measured

Preview rate and delay from an edit to the next live frame: needs a build.
