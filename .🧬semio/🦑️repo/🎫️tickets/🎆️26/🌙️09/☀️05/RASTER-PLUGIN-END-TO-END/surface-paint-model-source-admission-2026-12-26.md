# Surface paint model source admission

Surface release preflight reported unresolved held_previews. Paint model had three declarations pointing inside its own folder, but held-previews, resend and compaction live under the sibling gesture folder. Their paths now point to those existing files. Their crate-private declarations were promoted to public because gesture imports them from the separate paint-model crate. Resend now imports STROKE_POINT_CAP from the already-declared pixel-keys crate.

The five explicit model paths and both nested path attributes resolve to existing files. Model declares the pixel-keys and pixels-adjust dependencies, and module super references match its definitions. This is static path/import inspection, not compiler or source-admission verification. No competing build was started. The coordinator's independent lock traversal found Raster and NodeGraph do not depend on surface-paint-model in their current snapshots.

The language-neutral `surface-paint-module-paths.json` fixture and `surface-paint-module-paths.mjs` check passed: each declaration resolves to its designated owner and representative cross-crate symbols are public. This independent filesystem check does not replace compiler admission.

The later canonical Surface compile exposed the patch gradient helper still using the old hierarchy. It now calls `crate::gradient_color`; the ticket fixture checks that reference and its public model-root definition, and passed. Remaining `super` references in the moved modules were inspected against their model roots. Compiler retry remains necessary.
