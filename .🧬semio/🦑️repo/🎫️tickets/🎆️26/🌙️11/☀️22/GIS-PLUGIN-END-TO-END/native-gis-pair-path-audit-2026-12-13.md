# Native GIS Pair Path Audit

The current native source does not establish a further blocker to the planned two-kind smoke. The earlier stale-executable descriptor incompatibility remains a runtime publication issue, not evidence that the present descriptor fails to decode.

The artifact create handler selects the installed kind. `HeadlessWorkspace::create_plugin_artifact` activates its declared plugin and app, reads the guest's pack and Spr, resolves the Spr schema against installed owners, checks the plugin and app, and persists the pair. The canonical owner may use a requested kind alias; the persisted schema comes from the Spr.

For validation, `validate_artifact` reads the pair, resolves its schema, and invokes the registered or guest owner codec. Its result uses `untrusted_artifact_provenance` over `[pack, spr]`. The artifact resource uses the same ordered pair for its provenance and returns both Base64 payloads. The snapshot handler delegates to that resource; it accepts an omitted revision when no revision stamp exists. These observations are source inspection, not proof of actual component activation or of a matching runtime executable.

The remaining decisive check is the existing disposable native smoke after publication of a current descriptor-compatible executable: initialize, discover both exact kind IDs, create and reopen each kind, independently hash pack followed by Spr, and compare validation and resource provenance. No production source or smoke scripts were changed in this audit, and no build was started.
