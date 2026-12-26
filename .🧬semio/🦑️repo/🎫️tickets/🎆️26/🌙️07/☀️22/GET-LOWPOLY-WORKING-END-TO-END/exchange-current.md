# Export visibility and project entry points

The retained export route passed the complete snapshot while the headless route used the visible snapshot. Both now share one implementation: geometry and image exports omit locally hidden objects; JSON and TXT use the complete document, subject to the existing selection and scale options. The export action description states this distinction in English and German.

The mounted regression adds a plane, hides the original object, then dispatches OBJ and JSON exports through the public action. It checks the visible geometry, the full JSON object count using serde_json, and that exports do not change the document or edit history. The schema and language-neutral fixture specify the expected counts. The ticket's Three.js/Ajv oracle now checks that fixture and its plane geometry expectation independently.

Verification attempted: `repo test-file` for the mounted suite waited over two minutes at the capacity gate behind graph-plan, projects and graph-service, and was cancelled without running. The `repo tools exec bun` oracle likewise waited behind capacity reservations and was cancelled without running. The new Rust test and oracle therefore remain unverified in this environment.

No Lowpoly-specific `newProject`, `saveProject`, `new_project` or `save_project` entry point was found under the Lowpoly plugin. The shared shell project lifecycle needs a separate end-to-end check; this source audit does not establish that New or Save works.

The coordinator reran `export-oracle.mjs` through the repository's Bun tool after capacity was freed. The independent Ajv and Three.js run passed, including the hidden-object fixture and the plane geometry. The mounted Rust test remains pending.
