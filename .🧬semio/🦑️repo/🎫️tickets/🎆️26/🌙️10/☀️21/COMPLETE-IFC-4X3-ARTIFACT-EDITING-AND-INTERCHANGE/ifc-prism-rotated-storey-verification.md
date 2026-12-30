# Rotated storey prism acceptance

The neutral IFC4X3_ADD2 fixture contains one metre-based storey translated to (10, 20, 5) and rotated 90 degrees about Z. A 4 × 2 × 3 metre column inserted at storey-local (2, 3) must have world bounds (6, 20, 5) to (8, 24, 8), and volume 24 cubic metres. The browser test checks selected occurrence, undo/redo and reopen. A second-storey variation disables authoring and exports unchanged; this confirms conservative rejection, not multi-storey authoring support. An invalid-axis variation verifies preview failure leaves the source bytes unchanged.

Final staged-site browser receipt 20261228T014748794Z-2229-gvqzup passed one test and nine assertions. Pure authoring and native geometry extraction receipt 20261228T014759551Z-2507-k0eo0k found both product meshes and zero diagnostics. Independent WebIFC receipt 20261228T014759546Z-2506-a1yuhr checked the browser export's class, containment, relative placement, transformed triangle bounds and signed mesh volume.

An earlier fixture mistakenly provided RefDirection without Axis, violating AxisAndRefDirProvision. Receipt 20261228T014657191Z-956-qvnwew identified that exact placement error for both products. The fixture was corrected to provide both directions; no production defect is asserted.

To reproduce, run the browser test with IFC_POC_TEST_DIR pointing to the staged site via repo tools exec --light bun, then invoke the WebIFC oracle via repo tools exec --light node with a path to the package containing web-ifc. The native reproduction uses repo tools exec --light bun.
