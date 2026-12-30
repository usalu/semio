# Interactive fleet topology

The console shows reported machines, power devices and outlets in one force-directed view. Power lines distinguish declared and inferred assignments. Mesh lines distinguish successful and failed probes from the observing machine. Stationary layout positions and the camera survive an inventory refresh. Reset refits the layout and clears manual positions.

The inspector updates when a node is hovered or focused. Selecting a node keeps its inspection visible as the pointer leaves the graph. The keyboard can select and reposition a node, pan the graph and zoom. The legend and controls follow the console locale. Reduced-motion mode settles the layout without interim animation.

A Chromium fixture checked the full console template with six nodes and six connections, hover and keyboard inspection, drag, refresh persistence, zoom, reset, German labels and a 390-pixel viewport. The fixture and scenarios are in `force-check.mjs` and `force-topology.feature`.
