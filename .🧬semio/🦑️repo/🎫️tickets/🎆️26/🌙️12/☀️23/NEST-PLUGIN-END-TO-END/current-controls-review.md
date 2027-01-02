# Current Nest control review

Read-only inspection of current Curve/Sheet and Spatial editor Rules/Inspection, action registration, dispatch, and session paths. No new concrete product gap was established. No browser or compiler was run.

2D Inspection exposes sheet search seed, work limit, lanes and curve tolerance, plus Curve target points, gap and ordering; its mode-specific sheet hint is covered by the inspection fixture. 3D Inspection exposes target volume, search lanes, stall rounds, work limit and seed, plus geometry/rule controls. 3D artifact Tree provides add part/container and Inspection provides selected delete actions; command registration and dispatch include corresponding operations. Spatial active session retunes work and stall or prepares replacement, and 2D session applies budget or prepares replacement. These source facts do not prove mounted action delivery or that every interaction succeeds while running.

Existing 3D unit fixture names explicitly cover running stock/target quantity with pins, active inventory deletion, target geometry, solver-only copy drag/pin and selected stock/target controls. Mounted physical selection, actual active edits across Curve/Sheet/Spatial, and release remain evidence gaps already tracked in the ticket.
