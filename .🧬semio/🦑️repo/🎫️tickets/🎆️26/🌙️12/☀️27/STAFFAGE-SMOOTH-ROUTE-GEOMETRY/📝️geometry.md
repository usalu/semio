# Smooth route geometry

Movement uses coordinate-wise monotone cubic interpolation through waypoints, with 64 samples per segment and cumulative chord lengths shared by playback, display and 3D timeline keys. Each coordinate stays within its adjacent waypoint coordinates, so authored ground bounds are preserved. At a ground corner a smooth curve constrained through the corner has a zero tangent, and the heading may turn sharply there. Automatic timing uses curve length and speed, defaulting to 1.4 metres per second when speed is absent.

The language-agnostic feature specifies the boundary case. The tests reproduce the former overshoot and compare a curved example and its arc length with Three.js cubic Bézier curves. The route table is cached by route identity and binary-searched per frame; the plan view now preserves that identity except during waypoint drag.

`repo test-file` was blocked before execution by `Tool registry invalid: /labels is required` (blocker g1-m03-430). The project Vitest config was used directly as a fallback; all eight movement cases passed. `repo typecheck` was blocked by a missing host-capacity module (blocker g1-m03-432); direct project typecheck reported framework UI errors and no Staffage errors.
