# Flow static packaging and first-open preflight

The live Flow site declaration passed the shared validator against its actual `icon.svg` and `flow.svg`. It declares the Flow root editor and the `flow`, `surface`, `editor` and `graph` engines. The selected Flow release Vite configuration imported successfully. The distribution source sets both static-site and local-site flags for its named local-site build, and the storage owner maps that pair to the browser store at `/@browser`.

Bounded Bun tests passed on the live source:

- Site declaration, receipt-pinned candidate descriptor admission and candidate browser-harness refusal checks: 6 tests, 47 assertions, run `20261229T145555306Z-99324-8mu47n`.
- Site shell-environment and browser-storage policy: 6 tests, 22 assertions, run `20261229T145642288Z-1053-e68tck`.
- Prepared Flow artifact selection and Vite allowlist against a synthetic publication: 5 tests, 56 assertions, run `20261229T145715587Z-2179-wyj4cb`.
- Variant contribution resolution, Flow root publication against a stand-in build and the build-site covering-distribution target: 3 tests, run `20261229T145757282Z-3583-s9fkgx`.

No additional concrete packaging blocker was established in these selected paths. The tests use fixtures and, where needed, temporary local HTTP servers; they do not prove that the real component descriptors were emitted, that the release bundle was produced, or that first open works in a browser. No browser or native compiler was launched by this preflight. The real candidate and receipt-bound first-open acceptance remain necessary.
