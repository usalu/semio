# Boxed Placement Fixture Codec Audit

The live `PlacementHover` and `transient_root!` agree on `fixtures: Option<Box<PlacementFixtures>>`. Both structures derive the same value codecs; their retirement declarations cover all 7 root and 34 nested fields exactly. The framework implements controlled and ordinary Option/Box encoding and decoding and a Box retirement cursor. The nested schema property names match the Rust fields, and its external replace-step-measure schema ID corresponds to the local schema containing the CNC, wall-saw and palletizer branches. The arm and pointer paths publish a window-scoped boxed snapshot; signature-based accessors continue to require the selected member and current cursor evidence.

This is a static consistency audit, not a compiled end-to-end mounted diff or retirement execution test. No concrete missing field, unsupported Box codec or retirement omission was found. The fresh browser run remains pending until port 6024 returns HTTP 200.
