# Scored choice authoring

Bulk editing options could remove a scored answer without removing its key, making the question impossible to answer correctly. TypeScript individual choice edits also failed to rename or clear keys, unlike Rust. Both editors now retain surviving keys, update renamed keys, clear deleted single keys, and clear a nonempty multi key when its last member is removed. An intentionally empty multi key remains empty.

The shared question patch and choice fixtures cover bulk removal, individual renaming, partial and final multi-key removal, and intentionally empty keys. The existing independent JSON patch oracle checks the resulting vectors. The Rust suite consumes the same fixture but was not run because native build capacity is unavailable. Matrix object-valued answer-key edits remain outside this change.

- Red bulk-removal run: 20261226T174120747Z-87706-7ew4hq.
- Red final-multi-key run: 20261226T174244601Z-96649-6s7w01.
- Green authoring suite: 20261226T174306005Z-98582-ufs7z6 (5 tests).
- Green focused TypeScript check: 20261226T174306005Z-98583-ckmbql.
