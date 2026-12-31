# World3d browser types and image ownership

The browser scene lane creates one image texture scope per viewport. The mesh visual hook now forwards that scope to both normal and barrier candidate visual construction, allowing viewport GPU retirement to affect its own textures. A render-level test uses the existing JSON image fixture and Three.js texture identities and dispose events to check separate viewport textures share a decoded source and retire independently.

The shared instance record now declares its existing opacity input, and the newly allocated skin texture array is explicitly ArrayBuffer-backed for the browser texture API.

Focused repo MCP typecheck and test-file calls were still pending without output after more than one minute; reported as blocker g1-m21-779. The coordinating worker is running the expanded browser check.
