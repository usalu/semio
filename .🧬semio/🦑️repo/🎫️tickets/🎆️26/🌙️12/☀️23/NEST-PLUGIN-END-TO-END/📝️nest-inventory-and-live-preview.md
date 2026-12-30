# Inventory controls and live preview consistency

The linear document tree and selection topology include copies that do not fit. The inspector reports placement and pin state, exposes pin and unpin actions for placed copies, and supports named groups with quantity and endpoint controls. Group edits use the conditional linear mutation. The 3D catalogue exposes material for parts and targets along with the target loading side. Those controls use the existing localized commands and solver inputs.

The planar canvas picks stock only where the pointer reaches actual material. It excludes holes and empty space outside irregular stock. Stock clicks apply the same selection modifiers as part clicks. Nearest-sheet behavior still supports placement drops. The solver overlay rejects proposals for inventory removed since publication, preserves the authored pose of locally held copies, and uses indexed copy identities to merge valid proposals. Invalid copies no longer create extra candidate sheets or part outlines.

The planar job now abandons an undelivered solver preview and discards its pending chunks and operations when an in-flight gesture changes. The next preview reflects the new held items. Delivered output stays owned by the existing close path. The textual mutation grammar also includes the 3D conditional resize operation.

## Verification

- The actual linear group command branches and engine passed a focused Rust fixture checked independently in SQLite. The inventory panel renderer and full command history remain unverified in a native build.
- The stock pick and overlay helpers passed their shared Rust fixture. Three.js independently reproduced material picking for a triangular sheet with a hole. The independent overlay also confirmed stale proposal filtering and held-copy preservation.
- The planar publication invalidation helper passed its focused Rust harness and SQLite transition check, including preserving delivered output. The declared 3D text grammar now matches all fourteen registered mutation kinds.
- AJV validated the 3D catalogue fixture. Eighteen targeted Rust sources passed parser-only validation. Full native and browser tests remain unverified.
- The 3D native compiler request was confirmed live in the host memory queue. The workspace had 11.61 GiB free, below the previously observed release admission floor. No new release was staged into the Pages checkout.

## Supporting evidence

- [Linear inventory](linear-inventory.md)
- [Linear inventory fixture check](linear-inventory-check.py)
- [3D catalogue inspector](3d-catalogue-inspector.md)
- [Stock hit and overlay fixture check](planar-stock-hit-check.py)
- [Three.js stock hit oracle](planar-stock-hit-oracle.mjs)
- [Publication fixture and grammar check](planar-publication-hold-check.py)
- [Compiler contract audit](compiler-contract-audit-1228.md)
