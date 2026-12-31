# Navigator keyboard focus

When the Draw Navigator had keyboard focus, pressing Space armed the canvas's pan gesture. If the editor was waiting for a delayed text field to arrive, a printable key at the Navigator could return focus to the pending text buffer. The mounted test reproduced both with the actual Navigator, camera input listener and text buffer in one host. The Navigator now participates in the shared editor-control selector, so those listeners leave its focus alone. ArrowRight on the map still moves the camera by one tenth of the visible width, as checked against an independent SQLite calculation. The required Pages source list now includes the shared input module.

The separate D3 navigator tests could not import removed rotation and map helpers, and expected a superseded fixture shape. They now use the current neutral fixture and compare the real map projection and pointer hits to D3's linear scale and polygon containment. The existing gl-matrix rotation tests and shared keyboard geometry tests also ran.

| Check | Result | Run |
| --- | --- | --- |
| Mounted Navigator before the change | Reproduced both keyboard conflicts | `20261230T194510165Z-84716-s29puq` |
| Mounted keyboard cursor, drawing surface and delayed text | 104 passed | `20261230T194528269Z-5502-wla8lv` |
| Existing editor ownership, D3 and gl-matrix Navigator suites | 19 passed | `20261230T194649238Z-92690-ktdkq7` |
| Mounted canvas input contract, context pick and kept-view | 74 passed | `20261230T194717841Z-23143-lxtnxw` |
| Independent Pages source policy | 3 passed, including absent and stale input-module evidence | `20261230T194551024Z-22490-ngwb8z` |

This verifies the browser-facing source and mounted fixture. At `20261230T194726395Z-33369-onhgmg` the exact producers and watchers were live, the candidate was absent, and the Pages checkout still held the preview. A separate native parity check is in progress.
