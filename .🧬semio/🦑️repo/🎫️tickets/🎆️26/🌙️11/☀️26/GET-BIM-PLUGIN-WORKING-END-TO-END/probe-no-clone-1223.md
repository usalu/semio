# 🔎️ Area and annotate tools: no model clone per probe

Patch: `probe-no-clone-1223.patch` (live), `probe-no-clone-1223-frz.patch` (`~/.frz/bim-1223e`, whose `spaces` file has the `Regions` change). Not applied, not compiled, not run; `rustfmt` parse and `patch --dry-run` only.

## Finding
Pointer moves did not clone. The clones ran per press of *slab from walls* / *ceiling from space* (`🧩️area`) and per annotation commit (`📏️annotate`, even when no style had to be created).

## Change
- `spaces::enclosure_at` reads the room around a seed from the borrowed snapshot; `rooms_from` shares its arrangement. `🧩️area` feeds it the wall layouts of `ctx.inference`. `instance::probe_rooms` is removed (its one test calls `probe` directly).
- `annotating::*_fault_beside` accepts the style written earlier in the same row. `📏️annotate` uses `Step::write` when a style exists, else checks both records on the borrowed snapshot.
- Difference: with a faulted inference, `🧩️area` now probes the last complete wall layouts instead of computing fresh ones on the probe session.

## Tests
- Law `a_probe_for_the_room_under_the_pointer_derives_nothing_from_a_copy_of_the_model` (existing `take_hashed` census): 8 refused presses per tool hash exactly what a pointer move hashes. Expected to fail without the change (the probe session hashes its nodes); not run.
- No clone counter exists for `ModelSnapshot` and none was added, so the annotate clone removal has no failing law; it relies on the existing annotate tests.

## Other clones seen, not gestures, not changed
- `record_mutations` clones once for a row of two or more mutations (first annotation: style + record).
- `📋️clipboard` (`Arc::new(snapshot.clone())` on copy), `create-view`, `🌱️starter`.
