# World3d picture wiring recovery

The live World3dHost imported a nonexistent useWorldPictureRequest hook. Signed m11/m14/m20 instead agree on the existing WorldPictureRequest component mounted within the canvas, with status, cancellation and error UI. The live caller was repaired only at those wiring sites, preserving unrelated current changes (20261227T143005789Z-57322-fqu03x). No new hook or no-op was introduced.

The exact Forms React link now resolves 2326 modules with zero problems (20261227T143015003Z-57701-s4ln6x). The managed picture helper suite passed five tests and 18 assertions for parsing, sizing, frame state restoration, flattening and page color (20261227T143055840Z-59416-2vn1oj). This pass did not run the separate React bridge Vitest suite or a browser build.
