# SEMIO_obj_source extension schema

The optional GLB extension payload is defined by `ShellHelpers/🧊️model-file/🧪️tests/🧫️fixtures/obj-source-extension.schema.json`, with neutral examples in `obj-source-extension.cases.json`. It carries version 1 and one OBJ, one MTL and up to 62 PNG/JPEG texture records; each names its literal selected path, role, byte length, SHA-256 and GLB bufferView index. Texture media type is required and is forbidden for OBJ/MTL. Shared role, path, length, digest and media restrictions reference the existing companion schema rather than duplicating their definitions. The extension itself is optional at the containing GLB level; the schema describes its value when present.

The structural schema cannot establish unique paths or buffer views, valid bufferView indices and ranges, absence of overlap, aggregate input/output bounds, or equality of actual bytes, lengths and digests. A future emitter and reader must enforce the relevant exact ownership, semantic checks and budgets before treating the carrier as valid. Retaining source bytes enables a later exact source export but does not implement that export or promise a format conversion. No emitter, reader or export glue was added.

Ajv strict validation passed 15 accepted/refused cases in `20261231T184403038Z-77021-h3vg13`.
