# Blend preview gate investigation

The c07 focused run timed out at the Inspection pressed-state locator before attempting to edit blend mode. It did not establish a compositor, history, or shell defect. The locator applied `.first()` before intersecting the pressed selector, so a first visible unpressed control could mask another pressed control. The prior blend browser and other raster probes use the accessible button state directly; the opacity release gate waits for the selected layer input.

The gate now locates a visible pressed Inspection button by accessible state before `.first()` and waits for the blend input as the opening witness, and its disappearance on closing. Selected-layer, full exported pixels, preview pixels, and undo/redo checks remain. A focused browser rerun is required to establish whether this fixes c07; browser execution was deferred to the coordinator.
