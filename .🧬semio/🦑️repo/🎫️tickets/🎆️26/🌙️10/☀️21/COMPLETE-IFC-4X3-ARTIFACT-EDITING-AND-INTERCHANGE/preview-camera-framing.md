# IFC preview camera framing

The shared IFC Rust and TypeScript projectors formerly clamped all bounds to one source unit, making sub-unit models unnecessarily small. Both now frame the actual maximum span down to 0.1 units, retaining the existing unit fallback for empty bounds. The lower bound keeps the nearest point of a centered bounding box in front of the WorldCanvas default 0.1 near plane; smaller models still cannot be framed at full scale until the renderer adapts clipping to scene scale.

The shared JSON cases cover sub-unit, ordinary and empty bounds. The Rust test checks those cases, and the IFC TypeScript test compares the same nondegenerate cases against decimal.js and their expected values. `preview-camera-oracle.py` independently checked all cases with Python decimal arithmetic and passed. The IFC 4x3 editor calls the shared IFC 4 render path; the TypeScript projector had the same calculation and was updated for parity.

Validation: `repo test-rust` remained pending without output and was cancelled. An isolated `repo cargo test` and `repo test-file` were requested and remained pending without output at handoff. `repo show projects` also reported the local sealed graph missing its Rust partition. Blocker `g1-m18-1058` records the test scheduling friction. No rendered UI verification was performed.
