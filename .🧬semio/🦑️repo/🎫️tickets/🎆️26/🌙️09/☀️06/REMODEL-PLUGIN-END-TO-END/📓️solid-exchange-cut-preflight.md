# Solid-exchange source admission

Run 301's retained cut `ec94d5a99764` and the observed live topology source both declare `#[path = "📦️solid-exchange/🦀️.rs"] pub mod solid_exchange;` at lines 32–33. The exact leaf was absent in both trees at inspection and not present in the live Git index. The cut's `.snapshot.json` declares 210,665 files and `omitGeneratedOutputs:false`; `.snapshot.rows` contains the topology source (SHA-256 `f04c4f1007f79a8d63021553d5d1ce35ce984af1df87eb3180aabe2778ca5683`) but no row for the exact target. This confirms it was not admitted into the cut, not why it was absent at capture. The earlier cut `1ef167c0101b` was absent at the checked cut-root path and could not be independently inspected.

The supported narrow read-only command `repo limits --json '🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🦀️.rs'` returned a `module/path-missing` finding for the same target at line 32. It reads the live checkout, not an already retained cut, and a single scoped call does not enumerate every unit in the exact component graph. The exact-frozen-closure limitation remains documented in `📓️frozen-component-limits-preflight.md`.

No build or source edit was performed by this audit.
