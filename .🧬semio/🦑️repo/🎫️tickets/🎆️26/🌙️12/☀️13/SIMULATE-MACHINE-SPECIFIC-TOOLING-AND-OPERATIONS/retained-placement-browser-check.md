# Retained Placement Browser Check

On the running local Process3D editor at port 6022, the Workshop panel contains the authored demo machines. Escape dismisses the Workshop panel before scene interaction. The Three.js canvas is deliberately inside a pointer-events-none container; its enclosing focusable 3D interaction surface receives pointer events. The ticket browser test now targets that actual surface and opens the Scene Menu normally.

The corrected headless Chrome run selected Screw Gun → Screw from the context menu, observed the armed placement status, and dismissed it with Escape; no page errors were reported. This verifies the retained server currently running at 6022, not the newly rebuilding component at 6024. No production files were changed.
