# Matrix quiz key editing

Matrix correct answers are objects mapping row IDs to choice IDs. Bulk choice and row edits left removed IDs in those objects, and individual choice renaming left old values, producing keys no valid response could match. Both editors now update renamed choices and drop deleted row/value associations. When an edit removes the last association the key becomes null; an intentionally empty object remains empty. A required matrix needs all rows answered, so a nonempty key made incomplete by an edit is cleared. Optional matrices retain their surviving associations.

Shared JSON vectors cover choice removal, required and optional matrices, row deletion and addition, choice rename, and intentional empty keys. The Rust suite consumes the same vectors but was not run because native build capacity is unavailable.

- Red: 20261226T175159405Z-70484-iofmq0.
- Green authoring suite: 20261226T175301343Z-78885-nkrwgo (5 tests).
- Green focused TypeScript check: 20261226T175301350Z-78886-b32vpe.
