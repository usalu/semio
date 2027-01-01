# Surface normals and bounded outline progress

December 31, 2026 at 17:00 UTC.

The Energy geometry owner now derives its planar area and area normal from the same origin-relative vector. This avoids directional cancellation from cross terms involving large world coordinates. An oblique fixture reproduced a roughly 0.0024 change in unit-normal direction with the prior summation at the translated origin. The regression checks both windings near the origin and at that translated origin. Three.js independently reproduced the expected normals. The combined normal, aperture bay, window, surface and retirement suite passed six tests and 147 assertions in `20261231T165904481Z-53029-khda11`. The bounded outline validation progress count now saturates; its independent pair cursors can finish even when the progress count reaches the platform's integer limit. The Rust counter regression parses in `20261231T170022352Z-56152-k9lm2y`; its execution still needs Cargo capacity.

The channel 29 source and publisher check passed in `20261231T165904470Z-53030-8164ro`. The selected solar, geometry, precompute, engine and model session source closures passed in `20261231T165904488Z-53031-hw6hou`. The official Energy and Stdio build remains queued for native memory after more than 52 minutes. A separate fleet Cargo check received no compatible worker in `20261231T165655493Z-47785-wglr2q`. Candidate export, strict browser acceptance and the two-tab upgrade have yet to run. The Pages entry, worker and release receipt still matched the installed predecessor in `20261231T165928017Z-54048-jka3kq`, and the candidate path was absent.

[Current release status](production-readiness-current.md)
