# Raster render progress and cancellation

Paint2d now parses and publishes a render-progress payload only when that session reports different bytes. Frame demand, redraw and cancellation still run for each request. The cached string resets after a frame error so a subsequent healthy frame can restore visible progress even if its payload matches the last healthy frame.

The mounted witness held progress steady through three separately requested repaints. All three native render calls still ran, and a new progress count was reflected in the live progress element. Before the change the duplicate frames caused three redundant parses (`20261228T163755550Z-4511-3ium9k`). The broader live suite then reproduced a separate pointer issue. The current feedback panel lacked the owning surface-control marker, so the canvas intercepted its Cancel press during a tool transition. The feedback panel now declares that ownership before bubbling.

Final mounted runs passed 33 shared-repo cases (`20261228T163928717Z-6850-qe6lqh`) and 22 isolated-successor cases (`20261228T163824887Z-5167-18rqcg`). The isolated successor already marked its older feedback panel. These are native-session-port tests. They count parse operations without estimating full browser speed.
