# Installed extension generations

## Browser package publication

The store keeps installed packages under `📦️packages/<directoryName>/<packageHash>`. The package hash is the lowercase SHA-256 of the entire SXT. The owner directory has a stable identity and a current install record. Each generation keeps an immutable install record, descriptor, component files, and its own Preview2 support. Source-built extension directories remain independently owned by development activation.

The store publishes a new owner or generation with a rename, then selects the completed generation by replacing its pointer. A failed or cancelled materialization leaves the previous pointer in place. Reinstalling a known archive reuses its generation. Uninstall withdraws discovery and keeps already-issued URLs valid. Reclaiming retained generations requires a runtime ownership policy and remains open.

The browser package producer carries the exact JSON and Pack descriptors and compiler receipt from its verified component model. Admission compares both descriptor forms and binds the compiler receipt to the package identity, host, semantic descriptor and Wasm bytes. Browser materialization uses the receipt's compiler profile and the existing asynchronous transpiler. A disconnected HTTP client can cancel download or materialization before publication.

React activation separates the package namespace from source publication. The shared store middleware refuses unknown, malformed or incomplete package routes ahead of the generic Browser WGPU static mount. An admitted package file must resolve inside its exact generation without passing through a symlink.

## Verification

- The generation regression failed against the previous store because the installed package and the source build shared an owner directory. It now covers initial publication, failed and cancelled candidates, same-version replacement, same-digest reinstall, withdrawal and selecting a retained generation again against a SQLite oracle.
- The focused authored installation, route and generation suites passed 20 tests and 148 assertions. Ajv validated the JSON record fixture. The package ZIP tests also reused the independent fflate fixture. The standard Vitest launcher could not evaluate the captured-inventory `blob:` import, so the authored assertions ran through the ticket Bun adapter.
- The production `webMaterialize` proof used the repository-owned native transpiler on a minimal Wasm component, installed a second package at the same manifest version, and exercised `fetchPackageDescriptor` with the production receipt reader against both publication states. The fixture models compiler evidence for the test. The actual pack producer uses retained build evidence. The proof does not open a real plugin actor.
- The direct React route proof passed canonical and physical URL admission, malformed and absent rejection, retained bytes after withdrawal, and source directory isolation. The Browser WGPU four-entry source closure passed on the first shared-tree sample. A subsequent sample stopped on the newly introduced service worker import `../👷️capability/🟦️.ts`, which was absent when the probe ran.
- The native store and its tests passed a Rust syntax parse with Tree-sitter. The native integration test attempt did not finish in the MCP tool window. Managed Wasm, published descriptors and full Play, including the live Hub smoke, remain open. The stdio descriptor publisher entered project-graph preparation and was waiting for a 4,597 MB inventory admission at the latest check.
- Live install discovery remains separate from immutable storage. The existing debounced marker can coalesce away intermediate owners, and reconnect does not reconcile all removed owners into the host. A source subscription audit is in progress.
