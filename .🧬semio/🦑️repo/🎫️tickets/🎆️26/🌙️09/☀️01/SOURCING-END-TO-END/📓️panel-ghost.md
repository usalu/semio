# Panel ghost drag ownership

Canvas template-drag referenced a removed global panelGhostSessionBridge. Tree already owns native and pointer palette drag begin/end via its enclosing GhostProvider, so the duplicate global bridge calls were removed.

A focused mounted Vitest case uses a real template pointer drag and two GhostProviders; only the origin ghosts and it clears on release. Result: 1 passed, 96 skipped.
