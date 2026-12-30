# Round trip Staffage Playground compositions exactly

The previous share encoder rounded travel speed to three decimals, coordinates to two decimals and other scene values to as few as one decimal. The actual shared Cyclist fixture changed 4.272566008882119 m/s to 4.273 m/s, while local reload retained the original value. The focused case additionally demonstrated that waypoints at 8.001 m and 8.004 m collapse to the same X coordinate. An empty default scene generated the same URL as ordinary local Playground navigation.

The share encoder now writes the shortest number representation that round-trips through the URL and the existing parser. It preserves precise scene dimensions, track timing, motion speed and geometry. An explicit `scene=1` identifies an intentionally empty composition. An ordinary URL without a scene query still opens local work. A background-only scene query is recognized as a composition.

Two Gherkin-backed cases reproduced these failures on the old encoder. The address, phase, dwell and composition suites now pass 56 tests. The precision case compares the decoded content after a platform URL round trip.

Independent Chromium and WebKit prototype checks passed a real Copy link workflow. A fresh reader saw the exact Cyclist waypoint X=8.123456 and Z=−0.123456, speed 4.272566008882119 m/s, two distinct phases and a 2.3456789-second dwell. A separate reader with a Walking Commuter scene accepted the intentionally empty link and saw an empty scene. The browser probe accepts an origin to repeat both flows against a packaged release.

The same independent Playwright checks passed on the sealed Pages entry `🌐️-B9rokRYp.js` in Chromium and WebKit. It kept the 0.004 m separation and exact X/Z, speed, phases and dwell through the receiving reader's actual link acceptance. Both engines also preserved the distinct intentionally empty link action.
