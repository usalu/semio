# Window shade preview

The shared scene uses the unlifted authored or placed aperture and engine projection geometry to render the window overhang and two fins. Borrowed model rows retain all four projection dimensions. The panels use the shading swatch and unpickable unique instances; camera bounds and fit revision include them.

The scene regression uses a neutral JSON fixture, and the retained snapshot regression exercises the real borrowed model adapter. Native validation is pending: the repository test-file dry run did not return after more than two minutes and was cancelled. Blocker g1-m15-709 records this routing delay.

The render pass now places each aperture once, shares its original polygon with glazing and shades, and avoids projection and allocation when both depths are zero. Bounds skips unshaded placement while retaining all bay ranks. Projection uses the host plane anchor. Scene regressions cover the empty shade allocation, off-plane rejection, and bounds for a shaded window following an unshaded sibling.
