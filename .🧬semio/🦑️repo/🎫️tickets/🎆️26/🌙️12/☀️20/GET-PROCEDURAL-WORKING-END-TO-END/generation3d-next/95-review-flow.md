# 🔎️ 95: review of the Rust under `✏️s/**` outside generation3d

Method: stack of ORDER.txt applied to a scratch copy (all hunks applied); diffs read, callers of changed signatures and shapes searched over `✏️s` and `🧰️framework`. Nothing compiled. `95-review-kernel.patch` did not exist at review time; `95-review-flow.patch` does not depend on it.

## Fixed in `95-review-flow.patch`
- Flow brep `🦀️.rs`: `macro_rules! point_operation` lost its only use (`CenterOfMass` in 90-wire) and would warn as unused. Removed.

## No compile finding
STEP geometry (import contract, reader, retained read and write, session delivery), session core, flow brep operators, retained geometry and mesh jobs, their tests, lowpoly decimate, CAD. No remaining use of `declared_millimetres`, `MULTIPLE_SOLIDS`, `merge_millimetres`, `write_product_structure`, `MeshRefusal` or removed refusal variants. `process`, BIM and CAD need no caller change beyond the patches. No new operator or port, so no catalogue change.

## Still adjusts silently (not fixed)
- CAD `import_step_object` drops the adjustments: a file with several solids, converted units or placements now imports without any message. `CadImportedObject` has no notice field.
- Flow retained jobs report only curve and surface evaluation, split, section and STEP import. Fillet, chamfer, offset, shell, draft, polyline, interpolate, planar face, helix, volume, mass properties and centre of mass report only through `evaluate` (90-wire says so).
- Process3d `🧱️brep-converters` keeps the first imported solid and drops the rest (older than this stack).

## Cargo needs
- STEP geometry `Cargo.toml`: `semio-framework-diagnostic` (already in the patches).
- No other manifest under `✏️s` outside generation3d; regenerate the lock files.

## For the kernel reviewer
- `⚙️engine/🧠️native-registry/⏱️operation-jobs/🦀️.rs` is included by no `mod`; it still matches the removed `StageOutput::Solids`. Harmless while unincluded. The two 26 patches edit it; the included `⚙️engine/⏱️operation-jobs` already lacks those radius checks.
