# Graph progress generation retirement

Incident 2026-12-14 18:52: the graph image (3 GiB) held 2.0 GiB in `inference/progress/<scope>/xx.pack` (owner checkpoint packs); a dead generation (1.6 GiB, last write 18:27) was never retired.

## Cause

Whole-selection retirement (`retireBuildGraphSelectionsLruV1`, reached from `retireSelectionsHeadroomV1` and `repo cache gc` phase `selections`) already includes `inference/progress/<identity>` but referenced every unit by the pin rule "written since the oldest live generation builder began (`sinceMs`)". The run that needed headroom was itself such a builder and began before the dead generation's last write, so the dead generation counted as pinned. Nothing consulted the `holder.json` ownership proof that the checkpoint writes into each scope.

## Change

- `owner-checkpoint`: new `scopeHolderStateV1(directory)` returning `live`, `dead` (at least one well-formed holder, none alive) or `unknown` (missing, unreadable, empty, malformed). `scopeHeldV1` is `state === live`.
- Closure schema: new reference `holder` (SelectionUnit enum, `retirementSelection.references`, max 6) and member role `holder` (`holder.json`, removed last so a cut never leaves a dead scope without proof).
- `retireBuildGraphSelectionsLruV1`: a live holder adds reference `holder` (never retired, rechecked under the writer); a proven-dead holder removes its own scope's files from the `sinceMs` pin; unknown keeps the old conservative pin. Idle protection (10 min) and plan/pin/lease are unchanged.
- Doctor rule `storage.image-below-floor`: fix command is now the real `repo cache gc --area={partition}` (was `--dry-run`, which frees nothing); note names dead per-process publications and graph-inference progress generations as the dominant consumers. Oracle fixture rendered texts updated to match.

## Item 2 (receiver not ready)

Not a reproducible failure: `gc.graph.optional.unready` is a deliberate skip notice (law in `cache-gc/tests/unready`): the collector never runs the scoped optional recovery. The wording is alarming but accurate; the dead-progress retirement does not depend on it (it runs in `selected` headroom and the `selections` phase). Left unchanged.

## Tests

- `.../tests/♻️selections/🟦️.ts`: 9 pass, 105 expects (2 new: 9-vector fixture `🧫️progress-cases.json` validated with Ajv against `🧬️schema/🔣️.json` and compared with the Python oracle `🐍️.py progress`; holder reference/role/planner test).
- `owner-checkpoint/tests/🟦️.ts`: 24 pass, 140 expects (holder vectors extended to 9 with `state`, Python oracle returns the state).
- Not run: Rust doctor test (`🩺️doctor/🧪️tests/🦀️.rs`) against the edited oracle, because of the cargo rule.

## Leftovers

- Doctor does not yet compute the dominant consumer from the image (needs a Rust probe fact plus oracle regeneration; the probe area was being edited by others). The note is static.
- Scopes without a readable `holder.json` stay pinned while any live builder is older than their last write.
