# Hidden layers and canvas navigation

Draw emits path nodes even when their inherited visibility is false; the Canvas2d painter skips them, but the shared content bounds included them. A faraway hidden node therefore distorted Zoom to fit and the navigator. Bounds now exclude `visible:false`, matching painting and local hit-testing; an all-hidden selection has no bounds.

The language-neutral `hidden-fit.json` reproduces a 10×10 visible path with a faraway hidden path. A Three.js `Box2` independently calculates the visible expectation, and the real session's fit camera is checked. The pre-change run `20261230T092006313Z-54910-5jbi4e` failed the bounds assertion; the final focused suite passed 14/14 and 40 assertions in `20261230T092026731Z-99752-z1wv6p`. During test development an initial camera zoom expectation of 8 was corrected to the actual clamp of 32. No browser or native compilation was run.
