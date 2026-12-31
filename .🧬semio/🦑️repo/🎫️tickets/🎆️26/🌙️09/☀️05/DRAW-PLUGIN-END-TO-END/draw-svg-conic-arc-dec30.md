# Draw SVG conic paint on radius-corrected arcs

An SVG arc can expand undersized radii by a common scale to connect its endpoints. The conic paint tile was measured from the authored radii and could repeat inside the actual shape. Sharp rendered a blue pixel where the geometrically equivalent, explicit-radius arc rendered opaque red in run 20261230T165130203Z-19282-wm21nw.

Both SVG writers now use the same subpath cursor as effect measurement to track the current point and subpath start. For arcs they bound radial reach from the actual local-space arc extents. The existing per-segment advancement and stroke margin remain in effect. The shared regression fixture checks an 802 × 802 paint tile. Its independent Sharp comparison matches all 64 pixels against the equivalent SVG arc with explicit corrected radii.

The TypeScript owned SVG and borrowed scene suite completed with 14 passing tests and 365,278 assertions in 20261230T165212070Z-33960-drx82e. The exact native writer test was admitted to the queue in 20261230T165235950Z-41503-at26om. Production staging and browser acceptance still require the pinned producer outputs. The Pages directory contains a preview.
