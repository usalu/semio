# RC10 Plane fold obstruction with Search open

Exact native browser run `20261227T031810822Z-68288-tcgw3l` used release `9bd4062ddf58`. The stage's index SHA-256 was `cb1bd847ef16e846e69f3bc4521ebe362fed66114b451e38fc5847d8d8cd5ac7`, manifest SHA-256 `17fc520e79c51fdc93d235461230c9ed2f55740fedaec1d551a34aec961db640` and CAD core SHA-256 `c7de124281239226de4febb9ae0bb90f5de628f3225ee058888cd72ceff166c5`.

The exact Material and Layer cases passed. The Plane case created P1 and completed all three viewport picks. When requesting its export with Artifact open, a visible folded Actions button at x300–374.63, y57.76–81.76 stayed covered. Artifact occupied x0–300, so the former safe-area fix did apply its 300 px reserve. The open centered Search pane occupied x200–500, y57.76–107.33 and intercepted every sampled button point, including x319, x337 and x356. Playwright reported Search interception repeatedly. This is a geometry collision between controls users can intentionally keep open. The browser test did not require a timing workaround.

The frozen and pre-fix live safe-area source matched at `773d51bb6a20e222418d0a8117dbef54002684c2d3725b18e2597f41c0654373`. The Window caller passed a priority obstacle only while Search was folded. Window now always keeps Search in the Actions obstacle set. The shared measurement reads the actual button bounds when Search is folded and the occupied pane rectangle when it is open. It observes the fold attribute as well as geometry changes. The UI component test toggles folded, open, and folded Search under the measured Artifact dock and verifies that the action stays inside the Shape host and clear of both obstacles using independent Three.js box intersections.

- Window source SHA-256 `67c8aa5a2fefd32644d8891f596e7196ae96e44cc8a6ceb51786636ceb88eddd`.
- Chrome safe-area source SHA-256 `eb31525627fcd32ce4506b9393df99e30f40c47e5fc8ec9c7f3b81592663ca99`.
- The mounted regression failed on the exact measured 300 px reserve before the fix in `20261227T032638328Z-87939-piv0kk`, then passed with the expected 500 px reserve. The focused run `20261227T032703419Z-89067-x29q3r` passed 47 tests across 3 files.

The strict Material/Plane/Layer driver stays unchanged and can use the next exact release's pins. Browser verification of the revised renderer is pending.
