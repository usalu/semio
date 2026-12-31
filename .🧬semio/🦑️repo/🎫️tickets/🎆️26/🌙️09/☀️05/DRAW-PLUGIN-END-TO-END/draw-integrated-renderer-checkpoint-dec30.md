# Integrated Draw renderer verification

The shared section dispatcher now loads the current cylinder, sphere and cone APIs. The cylinder, sphere and torus fixtures passed 24 cases in `20261230T154318776Z-53283-855ms6`; the expanded cylinder and dispatch suite passed 14 cases in `20261230T154348818Z-59365-50iekr`. See [shared section details](cylinder-section.md).

The loader fix uncovered a rotation fixture that relied on the prior conservative visibility approximation. That rectangle was entirely outside the viewport after applying its existing transform. The corrected fixture actually intersects after rotation and remains outside when unrotated. All 54 Canvas2d tests passed in `20261230T154419009Z-65685-x7l4l7`, including original-image painting, bounds, view input, retained raster lanes, and the layer contract. The three mounted keyboard suites passed all 98 tests using their jsdom environment in `20261230T154413399Z-64408-t61nm4`. The three focused viewport decode cases, including retained pattern prefetch, passed in `20261230T154214607Z-40552-3z4drg`.

The managed native and frontend producers remain live and await machine capacity. No fresh candidate manifest is present and the Pages checkout still contains the prior preview. The installed browser acceptance remains pending.
