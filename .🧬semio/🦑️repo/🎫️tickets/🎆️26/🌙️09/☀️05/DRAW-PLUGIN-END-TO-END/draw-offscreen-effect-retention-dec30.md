# Draw offscreen effect cache budget

Previously, panning across an effect-heavy drawing could retain a separate full-size bitmap for every visited scope. Draw now limits the offscreen portion of each canvas effect cache to 16,777,216 pixels. When the budget is exceeded, it releases the least recently used offscreen backing stores first. Visible scopes and the descendant effects needed by a visible scope remain eligible for reuse and refinement.

The neutral regression pans a 4000 × 3000 viewport over three distinct effect scopes. An independent SQLite calculation confirms that one offscreen bitmap fits and two exceed the budget. The sequence proves that revisiting recently retained work avoids filtering, while revisiting an evicted scope rebuilds it. It also checks that evicted backing stores reset to zero dimensions. Before the fix the first evicted scope incorrectly remained cached in `20261230T162851990Z-92407-z9wa82`.

All 12 effect tests passed in `20261230T163007484Z-14053-thrlv6`. The current Canvas2d suite passed 75 tests and 390 assertions in `20261230T163007484Z-14054-czmknl`.

At 16:30 UTC the canonical Draw producers and the native scene test were still waiting for machine memory. Staging and browser verification remain pending, and the local Pages manifest still identifies the existing preview.
