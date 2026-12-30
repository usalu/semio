# Standalone IFC Pages R208

Staged and independently byte-verified on December 29 at 16:27 UTC. Eight files total 6,499,485 bytes, inventory `35d41783d77de95c37452a7fd4557a22c50a5e40c916454b518a05ae36544cae`. The user retains commit and push.

The IFC4.3 property editor now rejects a normalized ratio whose typed decimal is above one, even when binary rounding would produce exactly one. The range endpoints remain valid. German comma decimals and scientific notation use the same check. The error appears before an edit enters history.

- Decimal.js independently checked ten language-neutral boundary values. The previous code accepted an out-of-range value `20261229T162401512Z-97177-aix4kr`. The current ratio, angle and flow suite passed 5 checks and 74 assertions `20261229T162623569Z-4025-morac4`.
- Exact R208 Chromium showed the localized error without creating Undo history and exported the valid endpoint in one native STEP slot. Ratio, angle and exact scalar export also passed, 4 checks and 14 assertions `20261229T162716877Z-8025-2rk6vf`. The earlier browser accepted that invalid input without the expected validation `20261229T162527169Z-1240-6pkn3j`.
- Two ordinary builds `20261229T162630895Z-4505-6t23nm` and `20261229T162630895Z-4504-u9hnjp`; strict TypeScript `20261229T162630895Z-4506-rcyl73`; authentication `20261229T162716875Z-8026-pcfv7v`; stage `20261229T162740907Z-8795-9vvdtu`; independent installed comparison `20261229T162741022Z-8800-u1701o`.
- Exact R204 passed 101 managed Chromium checks and 927 assertions across 84 files. The expanded R208 suite includes recent T, terrain and ratio boundary workflows and passed 105 checks and 958 assertions across 88 files under `20261229T162752164Z-9052-mildl7`. [R204 evidence](ifc-r204-release.md)

Managed native compilation and authenticated shared IFC editing remain open.

Independent verification `20261229T163020832Z-16023-tniikp` binds all four managed slices to case fingerprint `fc8ad7f87b35a4937eb733da09355976a3f6e19437980e0e46cba052985c5b18`.

Stock Firefox 162.0.1 used an isolated verified profile against the exact package. It edited opening #33 and exported only the expected STEP records #26 and #29. The resulting IFC SHA-256 was `46d670e307aa67ba9e23328577dbb5a67da9aae9684fc5aa7155babfe024ceae`. Firefox also completed the 805 × 540 native PNG download. pngjs compared its RGBA pixel for pixel to the visible canvas. PNG SHA-256 `95785e2c29553d6a363d190729425f2a7c50f5f8b86086a24ab68b2acc4b3aa2`, receipt `20261229T163133875Z-18106-sssqqc`.
