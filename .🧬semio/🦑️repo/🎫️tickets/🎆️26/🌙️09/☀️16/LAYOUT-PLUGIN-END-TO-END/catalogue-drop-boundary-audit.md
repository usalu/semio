# Catalogue Drop Boundary Audit

The repository-wide source search for canvasDrop found Layout and the Drawing viewer as plugin consumers. Drawing viewer treats canvasDrop as an inert host-only command and ignores its arguments; adding outer worldX/worldY fields does not change its behavior. No other plugin canvasDrop handler was found in the searched Rust, TypeScript, and TSX source.

Layout folds outer argument keys to snake case before decoding CanvasDrop. Its strict catalogue payload parser independently parses dragData and rejects unrecognized keys there. Therefore worldX/worldY belong in the outer action arguments, never inside dragData; the CanvasDrop command and transport schema must admit world_x/world_y. Keep canvasDragOver unchanged unless its own command also admits those fields.

This audit is static; no cross-plugin execution was performed.
