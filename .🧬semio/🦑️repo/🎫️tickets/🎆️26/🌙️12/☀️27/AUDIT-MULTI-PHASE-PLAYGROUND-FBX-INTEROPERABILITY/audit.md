# Multi-phase Playground FBX interoperability

The exact package at `http://127.0.0.1:18794` (entry `/assets/🌐️-BbADiBka.js`) was exercised in Chromium and WebKit at 390 px. The reusable `probe.cjs <origin> [chromium|webkit]` adds City Car, a 12 m waypoint and a second non-looping `park-and-open-hatch` clip phase. It samples the plan, exports animated JSON, GLB and FBX through the actual advanced controls, and evaluates the GLB and FBX with independent Three.js loaders and animation mixers.

The plan remains at x=2.45 m at 0.4 s, reaches x=3.17 m at 1.4 s and ends at x=14.45 m. The independently decoded FBX and GLB match the JSON's root position and hatch rotation at 0, 0.4, 1.4, 1.866, 2.799 and 3.731 seconds. Both decoded clips last 3.7320509 s, consistent with the JSON's 3.7320508 s. The largest sampled position discrepancy was 2.64 × 10⁻⁷ m; the largest quaternion angle discrepancy was 2.99 × 10⁻⁸ radians. The hatch rotates approximately 100° by the end. Both engines produced the same results without page errors.

This verifies the tested mixed-phase route, representation and sample times; it does not prove every FBX construct or all assets. No substantive FBX loss or wrong transform was observed in this case, and no runtime files were changed.
