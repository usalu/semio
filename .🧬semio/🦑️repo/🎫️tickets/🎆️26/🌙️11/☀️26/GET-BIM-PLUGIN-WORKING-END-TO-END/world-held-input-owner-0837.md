# World 3D held-input owner

The live World3d host imported a missing held-input hook. The exact authored leaf was recovered create-only from g1-m20, SHA-256 `1b1eeaf3f795c3470cdf49ec6655026aac99e650fc9359c0be170c160744dbc7`. The donor's World3d host matches the live caller byte for byte, SHA-256 `1e4149fb451d8da7b5526e9ed492c37725e94071c7aa3f98cd6f5b27f2a0ae28`; all three direct imports of the recovered hook exist live. The hook preserves queued viewport events and the camera of each event while the input barrier is held.

The live BIM entry linker in `20261228T083726907Z-17668-w2q5l6` traversed 2,428 modules and reported no held-input issue. It still refused the separately assigned Ink viewport owner, so this is not a clean whole-entry link or browser acceptance result.
