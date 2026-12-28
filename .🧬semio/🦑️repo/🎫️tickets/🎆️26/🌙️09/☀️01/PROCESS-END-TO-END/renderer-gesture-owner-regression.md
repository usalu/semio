# World3d gesture owner regression

Live workspace checks against the existing one-worker Vitest configs initially failed 26/117 (`20261228T141106289Z-49998-vn6n4l`) and 31/98 (`20261228T141125123Z-50976-2joqx0`). The five mounted multi-touch cases failed because World3dHost rendered `GestureBarV1` without its required owner, causing a WeakMap key exception. The earlier Release snapshot contained the same scene-lanes and pointer active-utility bytes as live when checked. World3dHost now passes the existing stable `core.gestureOwner` from scene-lanes to the gesture bar, matching the Canvas2d pattern.

The other 26 failures were hook test cores missing the newly required owner. Six test cores now supply one; their barrier assertion waits on that same owner instead of the obsolete host ref. Assertions remain intact.

The live workspace passed the exact original matrices after these changes: 117/117 (`20261228T141407979Z-60033-n80kde`) and 98/98 (`20261228T141420093Z-60675-uppr2o`), both with one worker. These are live-source checks, not a Release build or proof of a later snapshot.
