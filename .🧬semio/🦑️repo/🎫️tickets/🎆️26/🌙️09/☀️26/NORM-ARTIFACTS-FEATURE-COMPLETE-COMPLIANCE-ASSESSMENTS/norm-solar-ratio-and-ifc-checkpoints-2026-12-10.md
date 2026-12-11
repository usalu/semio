# Norms solar area ratio and IFC serialization

## DIN 18599 authored ratio

The envelope editor lets users record the transparent area divided by the gross component area. It distinguishes an unset value from zero and supports editing or clearing the value. The typed mutation applies a sparse row patch, preserves zero and supports undo. The snapshot, operation and diff schemas represent unset, set and cleared values explicitly. The five existing example assets leave the value unset because their source geometry does not establish a ratio. [Editor note](din18599-transparent-ratio-ui.md) [Event and fixture note](din18599-transparent-ratio-fixtures-2026-12-10.md)

The zone balance and whole-building monthly solar calculation use one production calculation. A recorded ratio in the range from zero to one scales the gross area. Where the ratio is missing or invalid, the gross-area estimate remains visible and the associated heating, installed cooling and primary-energy checks report an unverified basis. The reference envelope retains the recorded geometry ratio when other reference characteristics are changed. This implements authored evidence on the 2018 basis. The 2025 defaults and their applicability remain open. [2018 source and edition notes](din18599-solar-frame-factor-evidence-2026-12-10.md)

Six shared cases passed the extracted production Rust gain function and basis predicate, independent decimal.js calculations, and TypeScript and Ajv wire checks. The TypeScript snapshot codec projected, exported, reopened and restored absent, zero, 0.7 and one. Node SQLite independently confirmed the exact stored values and bit companions. The archive test also preserved negative zero and NaN payload bits and rejected malformed companions. The independent Python event witness checked set, clear, both inverse cases and no-op, and rejected a missing target. The new native operation round-trip and editor tests are present and still need integrated execution. [SQLite verification](din18599-transparent-area-sqlite-2026-12-10.md)

## IFC and project footing checks

The IFC export now exposes record boundaries as serialization checkpoints. An independent witness reassembled output at every pause boundary, compared the bytes with the canonical Part 21 writer and validated the result in IfcOpenShell. Projection and individual records still need bounded work and retained job integration before Play can offer a cancellation-aware download. [IFC checkpoint verification](ifc-serialization-checkpoints.md)

The EN 1997 project report gained an integration regression covering separate footing load cases, equality at the threshold and a negative eccentricity exceeding the threshold. Typed project evidence authoring and persistence remain open. [Project evidence map](en1997-project-evidence-map-2026-12-10.md)

## Live validation

All 15 standards passed the overview and trace checks. The DIN 18599 element mutation manifest passed the repository limits check after restoring traversal permissions to the same three framework package directories. They had reverted to mode 0666 together at 18:37 UTC with unchanged inodes. The writer remains unidentified.

The host warden reported negative memory headroom and an in-progress hard-priority Rust cache compaction. No duplicate compiler or cache collection was started. No configured local Play test origin responded, and the hosted publication still has unverified provenance. [Readiness audit](READINESS-AUDIT-2026-12-10.md)
