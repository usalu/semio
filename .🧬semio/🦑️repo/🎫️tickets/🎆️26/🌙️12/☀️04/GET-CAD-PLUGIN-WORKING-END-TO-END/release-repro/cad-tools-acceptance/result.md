# CAD tools acceptance

Started 2026-12-26T15:32:37.869Z against http://127.0.0.1:18743 with chrome 158.0.8127.89.

passed 8, too slow 0, failed 4, not run 0. Causes: editor 4, unclear 0, script 0.

Cause: `editor` the app showed something else than specified, read through a verified channel; `script` this harness could not drive or read it; `unclear` either is possible.

| phase | name | locale | status | cause | evidence |
|---|---|---|---|---|---|
| load | editor | en | passed |  |  |
| control | focus, camera and projection | en | passed |  |  |
| tool | solid.sphere | en | passed |  |  |
| tool | curve.line | en | passed |  |  |
| run | line | en | failed | editor | steps [editor]: state end_of_line expects "Click the end point or type length and angle (Shift: 90°)", shows "Step: Click or drag from the start point" / state end_of_line expects "Click the end point or type length and angle (Shift: 90°)", shows "Step: Click or drag from the start point"; result [editor]: bounding box {"min":[null,null,null],"max":[null,null,null]} differs from the simulator's {"min":[0,-2,0],"max":[4.330127018922194,0.49999999999999956,0]} (screenshot en-run-line.png) |
| run | sphere | en | failed | editor | steps [editor]: state radius expects "Click a point on the sphere or type the radius", shows "Step: Click or drag from the center of the sphere. Alt: no snap" / state center_of_sphere expects "Click or drag from the center of the sphere. Alt: no snap", shows "Step: Click a point on the sphere or type the radius" / state radius expects "Click a point on the sphere or type the radius", shows "Step: Click or drag from the center of the sphere. Alt: no snap" / state radius expects "Click a point on the sphere or type the radius", shows "Step: Click or drag from the center of the sphere. Alt: no sn |
| load | editor | de | passed |  |  |
| control | focus, camera and projection | de | passed |  |  |
| tool | solid.sphere | de | passed |  |  |
| tool | curve.line | de | passed |  |  |
| run | line | de | failed | editor | steps [editor]: state end_of_line expects "Endpunkt anklicken oder Länge und Winkel eingeben (Umschalt: 90°)", shows "Schritt: Ab dem Startpunkt klicken oder ziehen" / state end_of_line expects "Endpunkt anklicken oder Länge und Winkel eingeben (Umschalt: 90°)", shows "Schritt: Ab dem Startpunkt klicken oder ziehen"; result [editor]: bounding box {"min":[null,null,null],"max":[null,null,null]} differs from the simulator's {"min":[0,-2,0],"max":[4.330127018922194,0.49999999999999956,0]} (screenshot de-run-line.png) |
| run | sphere | de | failed | editor | steps [editor]: state radius expects "Punkt auf der Kugel anklicken oder Radius eingeben", shows "Schritt: Mittelpunkt der Kugel anklicken oder von dort ziehen. Alt: ohne Fang" / state center_of_sphere expects "Mittelpunkt der Kugel anklicken oder von dort ziehen. Alt: ohne Fang", shows "Schritt: Punkt auf der Kugel anklicken oder Radius eingeben" / state radius expects "Punkt auf der Kugel anklicken oder Radius eingeben", shows "Schritt: Mittelpunkt der Kugel anklicken oder von dort ziehen. Alt: ohne Fang" / state radius expects "Punkt auf der Kugel anklicken oder Radius eingeben", shows "Sch |

## Speed (ms, p50 / p95 / max)

Passed: p95 update at most 33 ms and p95 frame at most 17 ms; too slow up to 100 ms; failed above, or when the display does not update.

| tool | scene | objects | status | cause | pointer move to display | frame time | input handling | plugin | transfer and waiting | rendering | answered | evidence |
|---|---|---|---|---|---|---|---|---|---|---|---|---|

## Findings

- solid.sphere (en): the asset declares no live value in the first state
- solid.sphere (en): needed 2 Escape presses
- curve.line (en): the asset declares no live value in the first state
- solid.sphere (de): the asset declares no live value in the first state
- solid.sphere (de): needed 2 Escape presses
- curve.line (de): the asset declares no live value in the first state

## Errors

0 console errors, page errors and failed requests (result.json).

