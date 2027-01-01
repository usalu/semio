# Native planar IFC shells with a reentrant boundary

R390 refused an authored L-prism because some vertices lie outside another face's support plane. The valid neutral fixture has one closed shell and 11 individually convex planar faces. The initial regression reproduced the refusal in `20270101T074955930Z-20596-1lgtw1` while still rejecting the reversed-face fixture.

R391 preserves the exact face-boundary and orientation checks, requires one connected shell and positive exact signed volume, and runs the bounded solid validator for reentrant geometry. The test verifies 14 authored vertices, 24 triangles, and volume 36. It also checks cancellation and refusal of a reversed face. WebIFC 0.0.81 independently verified the authored faces and volume. The 13-case native regression passed 31 assertions in `20270101T075611955Z-8011-mzs90a`. Strict TypeScript passed the two-file overlay in `20270101T075051486Z-37911-0mzob0`.

Two builds emitted the same ten assets totaling 7,071,356 bytes. Manifest `2950ba188f3af347a5dcd83eb2af6c954bcd07ae70ce28e0ded02a785361191b`, build `20270101T075155827Z-56548-m74a81`, authentication `20270101T075642415Z-10079-lbs23p`. Plan `7ac1b17f68d9d2533bfb860f31322fd52e7c97275f9b41599ba4ca889f8d1a2d`. Native and cross-engine browser qualification is queued in `20270101T075652756Z-11230-4ehptu`. The first optional IfcOpenShell run was refused before execution by the host disk watermark in `20270101T075107451Z-41769-ywnxfx`.

[R390 local release](ifc-r390-exact-input.md)

Native and browser qualification finished with 20 cases and 83 assertions across native, Chromium and WebKit slices. Both Chromium and WebKit confirmed the notch in both previews and preserved the original STEP export. Receipt `20270101T075652756Z-11230-4ehptu`. The installed ordinary source reproduced the candidate. The same pinned package was staged and physically verified in Chromium with two cases and 14 assertions in `20270101T080520245Z-57309-tipisf`. Source receipt `8858361e63dff5d3100127a403ab9861df4b78259cc7a435f5314e37d46019bd`, Pages receipt `f41e3c279b10bb3bb793ad164418cab3178d7b048b44482d6dea4294a2370bde`.
