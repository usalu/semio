# IFC4.3 reference-axis carrier inspection

The R261 axis overlay asks the IFC catalog whether every entity is an IfcProduct before checking its representation slot. A source row without that slot cannot contribute a reference axis. The candidate checks for a reference to an actual IfcProductDefinitionShape first, then keeps the same catalog admission, original representation processing, units, project context, budgets and cancellation.

On the original authenticated grid-placement file, the two runs had identical result digest `15ad31d3c9e27d0177a6f0877d9a43259b57b24072a4dd4735b9c1df79ee7ba4`, all ten authored lines, tags and world endpoints, and no rejected overlay. Catalog subtype calls fell from 525 to 36. A separately labeled derivative with 10,000 additional unreferenced points changed the calls from 10,525 to 36, with the same result digest. The paired wall-clock samples were noisy and do not establish an elapsed speedup.

Baseline `20261229T223621476Z-81408-9rmrnp`. Candidate `20261229T223621487Z-81412-fes16g`. Independent source coordinates and tags `20261229T215416941Z-61509-3c2o4s`, `20261229T223114768Z-19142-p2p1a6`.
