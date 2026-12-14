# First Slab Continuation

Exact house-bcf-first-slab-after-beam-placement inventory 6692e2aacf6188ca59ca9320b9cd11d06f03352abee72cfa2a0c635a1188a874 was reviewed without a build. Warm horizontal slab writes loop_curve(ccw(boundary)), holes in clockwise order, closed profile, default-origin/up extrusion, body and definition, then slab and material usage. IFC4 usage is (layer set, AXIS3, NEGATIVE, sum of authored layer thickness, unset).

House attic sl-a boundary is counterclockwise (0,0), (10,0), (10,8), (0,8), with no arcs or holes. Its historical polyline #1876 reuses #468/#497/#498/#524 then #468. Type st-timber-30 layers .024, .16, .116 total .3; historical layer set #312 is an actual writer receipt, not a constant to assume. The original slab preparation, source-bound ring cursor, point-once, closed-polyline, polyline-profile, slab extrusion, shape, definition, product and material-usage primitives are candidates; raw receivers require same-read and same-writer frontier wrappers.

After attic material usage #1882, sorted sl-b begins with point #1883 (0,0,-.49), axis #1884 and basement-local placement #1885. Its boundary has a bulged arc and needs the composite and trimmed-curve path, not the four-point straight ring. Both historical captures agree.
