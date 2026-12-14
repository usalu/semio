# Semio MCP GIS Exercise Audit

The separate agent MCP connection failed initialization with a duplicate InitializeResult, so no context or capability call completed. The root agent's already working connection is needed for live discovery. No document was read or modified.

The available tool schema offers context_resolve({locale:"en"}) to identify the bound session. Confirm that workspace is disposable before artifact_create({artifactId:<unique>,kind:<catalog kind>}); creation is in the bound workspace and the schema does not itself specify a disposable workspace. Use capabilities_describe on the exact GIS capability to obtain its canonical schema, then action_prepare with the fresh artifact target, locale and terminology, and invoke its preparedActionHandle. Use returned revision and undoToken to check action and history, and snapshot or validate only the new artifact. Exact artifact kind, target binding, and argument schema remain unverified. Destructive operations are approval-gated.

A successful gateway exercise demonstrates only its bound context and actual plugin action route. It does not establish signed browser broker, rendered canvas, UI input, file chooser, or archive round-trip behavior.
