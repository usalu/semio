# CAD owned operand loading

Loading an owned B-rep operand built every authored wire, face and shell in the pane before loading the object. Boolean Union advances operand loading one object per step, so an imported object caused this work for every operand. Export also built those handles even when every chosen object already had exact owned topology.

The path now defers authored-handle import until an object needs an authored primitive. Each call then builds that handle table at most once. Owned topology is authoritative even when no presentation mesh is available, and the marker for a bound but absent B-rep still prevents an implicit fallback solid.

The neutral fixture specifies an exact 2 m cube, with a different fallback extent deliberately supplied by the Rust test. The regression checks exact volume, then adds a separate authored wire and verifies that the operand adds no extra live kernel handles. OpenCASCADE measured 7.999999999999998 m³ for the same fixture in `20261228T052916257Z-22158-po008r`. Rust parsed the five edited modules and tests in `20261228T052901040Z-21548-lwnqrx`. Full-crate and fresh browser checks remain pending.

This change removes unnecessary work during operand loading. The older pinned guest's separate refusal of the two-object STEP union remains unqualified on a fresh native build.
