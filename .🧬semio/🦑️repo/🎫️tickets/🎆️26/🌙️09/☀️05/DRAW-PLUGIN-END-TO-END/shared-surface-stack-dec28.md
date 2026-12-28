# Surface controls in the Draw distribution graph

Draw linking discovered a live World3d import for SurfaceControlStack without its shared renderer implementation. The stack gives status and terrain overlays their own positioned row and lets an optional rig toolbar consume its natural height in a separate row, capped at half of the viewing area. The empty overlay stays pointer-transparent and existing control handlers own their gestures. The scene keeps its direct overlay when no toolbar is configured.

The fixture failed against the missing module. With the shared owner present, React rendering and independent JSDOM assertions passed for both optional-toolbar cases. The gesture propagation test also passed. All three tests made 13 assertions. The subsequent official linker found 2,439 modules and zero unresolved dependencies.
