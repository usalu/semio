# 2D funded edits: selection reservations, body-64 turns, far drift text

## Selection reservations (law green since em12c-20)

With 200 and 800 extra targets, drag, rotate and scale have exactly three turns that reserve more than the constant of the 2-target run. Each is one contiguous allocation whose size is output or scratch of the selection, and the law now requires all three, each equal to an independently computed value:

| decision phase | what it reserves | size | expected from |
| --- | --- | --- | --- |
| 63 | selection scratch: class byte and two index words per target, per node and region flags and indexes | 3554 (203 targets) and 13754 (803 targets) | layout arithmetic in the law: `all*(1+2*usize)+nodes*(1+2*usize)+regions*(1+usize)` |
| 81 (first turn of the list) | the target list spine of the "not on this board" message, `Vec<String>` | 4800 and 19200 | cold message: `target.len()*size_of::<String>()` |
| 83 (message text) | the text buffer of that message (`N of M target(s) skipped (not on this board): id, id, ...`) | 8848 and 35248 | cold message: `message.len()` |

Rotate has a larger constant (2680) than drag and scale (1608), the three turns are the same. Nothing else may exceed the constant. A list spine and a message text of output size must be reserved at once; chunking them would need a paged spine and is a framework change.

## Body 64: delete-node, delete-node-non-adjacent-edges, remove-node-handle

Fixture base: 3 nodes, 4 edges, 3 handles, 2 regions, 1409 bytes of JSON. The inverse of delete-node is 10 rows (Debug text 2039 bytes, `size_of::<Puzzle2dMutation>()` 536 bytes per row, 5360 bytes in memory).

- No repeated copy of the same data: `moved` (sum of the inner clone's reported copied bytes plus items) is 108 KB at body 4096 for 360 inverse turns and 405 KB at body 64 for 1509 turns, i.e. 268 to 300 bytes per turn at every body. It is a per-turn receipt, not content.
- Attribution per phase and `sub` (em12c-20b, delete-node): the text clones of the edge ids (phase 51 sub 0 and 1, 180 turns) cost the same at body 64 and 4096. The body-dependent turns are two row clones: the single `Puzzle2dEdge` row of edge e2 (phase 51 sub 2: 950 turns and 226,686 moved at body 64 against 29 turns and 23,553 at 4096) and the node row with its handles (phase 20 sub 2: 283 against 55). One edge whose text content is a few bytes needs 950 turns at body 64.
- Turns that move nothing: 86 of the inverse turns (edge scan phase 50, 4 turns, and the close turns of phase 53, 81 turns).
- The extra turns are in phase 51 (the edge row clone): 209 turns at 4096, 226 at 1024, 958 at 256, 1130 at 64, 1158 at 16 (4 edges). `Puzzle2dEdge` fields are `PagedUtf8` pages, so one edge clone takes many body-sized pieces below the page size of about 1024 bytes. That is the framework's text paging, not the engine.
- The cap `512+16*size/body` used the Debug length of mutation and base (3288), which does not contain the 10 rebuilt rows. It now adds `rows*size_of::<Puzzle2dMutation>()` of the cold inverse, a measured quantity of the outcome.
- Law added: `inverse_turns_never_grow_with_the_body_and_always_finish` (bodies 1 to 4096 for five cases; finishes and a bigger body never takes more turns).

## Result em12c-20b (live crate, 8-part drift text)

10 of 12 pass. The remaining failures are only the 8 drift message cases (connect-handles-drift-far and connect-handles-tolerance at bodies 1, 2, 64, 4096) that need the 9th part. No [turn], [diff], [inverse] or [verdict] failure. The three body-64 cases pass with the measured-size cap; the selection reservation law passes with the three named reservations.
