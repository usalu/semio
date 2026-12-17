# CNC Router Slot Presentation Stage

`stage-cnc-router-slot-presentation.mjs` stages five static editor paths using dynamic `cncRouterSlotPrefix` before-images: English/German CNC slot terminology, tree kind and CPU icon, dimensional preview, catalogue setup guidance, and inspector fields for slot size, datum, authored bed and three cup coordinates, and human-readable vacuum confirmation. It does not stage commands, pointer modes, ghost rendering or semantic archive changes. The tree mapping expects the independent replay stage to register `TreeMeasureKind::CncRouterSlotRoute`.

`verify-cnc-slot-presentation-prefix.mjs` composed the candidate over the actual staged Screw Gun projection before-images and checked both variants remain in all five shared files. The staged Rust files pass pinned rustfmt; this is not a native typecheck or UI interaction test. No production files were modified.
