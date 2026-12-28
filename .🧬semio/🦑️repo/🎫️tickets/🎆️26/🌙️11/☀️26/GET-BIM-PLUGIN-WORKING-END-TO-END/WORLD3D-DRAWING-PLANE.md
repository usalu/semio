# World3d drawing-plane source

The missing drawing-plane utility now reads the authored wire data, validates finite axes and rectangles, rejects collinear axes, projects the four corners, and unions world bounds. The utility uses the neutral Canvas2d layer record type; the renderer owns the narrowing to its canvas type. Overflowing projection returns null before geometry creation.

Neutral wire vectors pass Ajv and Three.js vector and Box3 checks, including projection overflow (receipt 20261226T181134625Z-44273-7h7ph0). The renderer module bundled successfully (20261226T181147621Z-45584-wft4t6). Its integration fixture arrived concurrently and was reused unchanged. Targeted typecheck and renderer test were cancelled while queued to leave release capacity available; they remain unverified.

- The renderer integration test passed with managed Vitest in `20261226T183253775Z-29063-ew78rt`. It mounts a plane, exposes keyboard-focusable selection, exercises shift-click and canvas text drawing, compares world bounds to Three.js, and confirms the selection and bounds are released after removal.
