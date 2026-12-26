# Read-only energy preview notice

The read-only 3D viewer previously discarded the count returned by the shared scene budget, silently showing an incomplete building when the scene exceeded its transport limit. The viewer now displays the count in English or German above the scene. The message does not suggest hiding zones, since the read-only viewer has no such control. Normal-sized scenes retain their existing surface-only layout.

The JSON fixture describes both localized messages and a model large enough to exceed the budget. The Rust test uses serde_json to count the original and retained scene instances independently and checks the displayed difference in both languages. Targeted `repo test-rust` was cancelled after the fleet capacity gate waited for memory (blocker g1-m15-521); it has not passed. Python's JSON parser independently confirmed the fixture and both message substitutions, but does not validate the Rust render.
