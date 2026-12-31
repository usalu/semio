# Draw bounds for corrected SVG arcs

SVG endpoint arcs can require a larger ellipse than their authored radii to reach both endpoints. The prior effect and pattern-preview bounds only extended two authored radii from the endpoint. A valid large arc could therefore extend beyond its estimated effect surface or be missed when deciding which visible pattern to load.

Canvas effect and pattern bounds now use the same signed-sweep extrema calculation as Zoom to Fit, with the layer transform applied and the existing conservative stroke padding. The shared arc conversion also remains in use by the 2D flattener.

A neutral shear-and-scale fixture uses an authored radius of one for endpoints 400 units apart. Three.js independently sampled the corrected arc and agreed with the expected world bounds. The old measurement returned a left edge of -180 instead of -230 in `20261230T161608578Z-72371-yxd2yl`. All 66 Canvas2d tests and 352 assertions passed in `20261230T161644318Z-83196-glor89`, all 17 mounted startup and image tests passed in `20261230T161644454Z-83195-6qc1y4`, and the five funded path tests passed in `20261230T161709774Z-90408-cqcr3g`. The updated code paths remain covered by the production source witness policy.

The production producers and native scene compiler still await host memory. The cleanup command's ignored-file scan remains live and had reported no completed cleanup at the last observation.
