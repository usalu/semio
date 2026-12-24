# Hashing per edit (patch `edit-hash-1223.patch`, against `~/.frz/bim-1223e`, not applied to live, not compiled)

## Cause

Since 1223e the background job stops at the checks, so the graph's run never finishes while drawings, sheets or tables are not shown. An unfinished
first run keeps no record of what its diffs touched (`open: None`), so after any edit no link can be carried: every node that is walked has its input
built and hashed again, for the rest of the session. The earlier rehash fix only covered further slices over the same input.

## Node counts (from the plan code, estimates, not measured)

- House (30 walls, 35 openings): several hundred nodes.
- 50,000 elements (the model of `edit_cost`, 100 storeys of 478 walls and 22 openings): about 2,000 nodes per storey, about 200,000 in all.
- Before the patch: the checks job rehashes all of them after every edit; a plan render rehashes its demanded closure.
- Bytes per node cannot be told from the code. `edit_cost` reports milliseconds only, neither nodes nor bytes.

## Fix (framework inference module)

A field keeps the changes of its input since its last whole run (the run that saw them, the touched paths, the keys that moved), at most 8. A link is
carried unless a change after it reaches it. Older links than the kept changes are hashed again. Two expected counts of the `diff-update` fixture go
from confirmed to carried.

Tests: a never-finished field hashes only what each edit reaches (engine); a moved wall on the house hashes the same on a never-finished session as on
a finished one (BIM).

## pending-kept-1223.patch (apply after edit-hash-1223.patch)

The recorded diff stays pending until the first step of a run creates its engine update; a gated run drops it only if it touches nothing read; a cold run first marks the session stale when the engine holds no values (run dropped or still walking). Not compiled, tests not run. The double collection of visible solids comes from the unmerged gestures-typed-line-1223.patch (play-app frames with it, framed_scene collects again); not a one-line fix, left out.
