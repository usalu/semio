# IFC Leader Source Proofs

Warm leader layout places its tip at the resolved authored anchor, text at tip plus offset, and a leader line between. A nonzero offset receives a tick, dot, or arrow according to the authored style; a zero offset receives no mark. Text follows the same style-height width rule as other annotations. An unresolved anchor draws no items, though its rooted annotation still carries authored text.

House uses a joined WallFace anchor. Its plan tip cannot be authenticated from the wall axis alone: it needs the joined wall-layout proof. The generic geometry owner deliberately delegates this proof and ships an unjoined resolver that rejects WallFace. It separates anchor resolution from mark calculation across turns.

Private staged donors, all rustfmt-parsed and not compiled or run:

- `🗑️generated/ifc-original-leader-geometry.rs`: `b9ebaf231cd8013899c19c81741f57bcf2ac0f06d9e51bcf445e52e4e56a6a8e`.
- `🗑️generated/ifc-original-leader-text.rs`: `f207e977f513a9356477092d7ddacb6f184767c7d34062deb90e7fba7fd71c21`.
- `🗑️generated/ifc-original-leader-text-adapter.rs`: `f245310e4878d9f7ce05a704857af699071ded2ca8852c8384e747cb66074d62`.
- `🗑️generated/ifc-original-leader-line-adapter.rs`: `0889a90d6f42bf800e253e5712181d9b5fe1680b5f782c269a03f28f2b001cf0`.

The line adapter supports straight leader and Tick, and explicitly rejects Arrow and Dot until a three-point polyline or circle receiver is provided. IfcOpenShell run `20261213T053853790Z-24532-nqzeny` checked the captured House leader offset, tick and text. It uses the captured tip as input and therefore does not validate the joined anchor or execute the Rust donors.
