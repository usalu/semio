# Puzzle browser delivery continuation

## Production Board factory

Vite used the production Puzzle engine catalog's package name and file declarations and the production managed WASM resolver. The resolver accepted the generated package entry and refused an undeclared package subpath. The build bundled the actual Puzzle Board factory, workspace dependencies and the retained build's generated WASM as a separate asset. It used a ticket-local package root and relative public URLs.

The headless application loaded the resulting JavaScript and WASM through those emitted URLs. Its fetch implementation routed the WASM and the seven renderer assets to the declared local files. The four registered 2D and 5D editor and viewer factories each created a distinct Board session and loaded the real Nakagin board projection. One WASM fetch served all four factories. Each session was freed. This exercises the production Board factory and asset wiring in Node. Browser rendering and registered product-store publication remain open. [Delivery probe](probe-puzzle-wasm-delivery.ts) · [Factory probe](probe-puzzle-board-factories.ts)

The actual Storybook CSF indexer indexed 16 authored entries and resolved all nine tested Puzzle story coordinates, including Lasso Select, from the isolated Puzzle story glob. The full canonical preset and registry runs did not finish in the observation window. [Storybook headless audit](storybook-headless-index-2026-12-02.md)

## Binding tool

The reduced-memory Walrus change from the previous turn also compiles with the repository's exact-version wasm-bindgen 0.2.129 CLI sources. Cargo resolved the archived CLI lock with the local Walrus 0.27.2 patch. The production resolver ran its real version probe, accepted the explicit path, and placed its parent first on wasm-pack's PATH. The installed wasm-pack source checks for a PATH executable with the locked version before looking for installation artifacts.

The fixture's default JS and declaration files matched byte for byte. Its Wasm difference was confined to the producer metadata's build revision. With producer metadata disabled, all four fixture files were byte-identical. The rebuilt CLI received SIGTERM before emitting a full package with the normal prototype web flags on the original raw input, then on the debug-stripped input. A separate compact bindgen run on the stripped input also received SIGTERM. The previous ticket-local library-driver package remains the one exercised by the Vite and Board probes. [CLI comparison](check-bindgen-cli.py)

A new compiler attempt reused the retained browser target and the authored prototype arguments. Filtered Cargo metadata and then the locked build each received SIGTERM before Cargo diagnostics. The locked compile attempt had a 4,900 MB admission. It left the retained raw core in place.

## Open checks

The normal browser package producer, managed publication, browser Storybook assertions and live English and German editor lifecycles still require receipts. The prior scoped Storybook client left the fleet census without returning a target result. The direct Storybook test-file route refused the case because it belongs to the registered Playwright suite. [Host and fleet check](host-activation-retry-2026-12-02.md)

The 2D workspace test remains attached to session `19169`. It advanced from 190 to at least 443 compilation starts. The focused construction deadline regression and neutral fixture have been added and rustfmt parsed the test. Its registered native test request stopped in ingress, so the framework recovery lacks a new verdict. [Runtime findings](runtime-followup-2026-12-02.md)

## Full Retained Core With the Staged CLI

The staged wasm-bindgen 0.2.129 CLI completed fixture comparison and then processed the unmodified 170,108,161-byte retained prototype core with the standard web, TypeScript and output-name flags. The run held a 5,700 MB Repo reservation. The core's SHA-256 remained `023b9ddc5dd696cffd303303f865fb28ba5d58a76b1a5712345bb9d6522e012a` across binding. The CLI emitted JavaScript, two TypeScript declaration files and a 157,465,900-byte Wasm binary.

The Node smoke initialized that package, validated the 2D Nakagin board against the strict schema with Ajv, loaded 180 nodes and 179 edges, selected a node and cleared selection. It parsed the actual 3D concrete forest and Nakagin documents and the actual 5D concrete forest, Nakagin and Capsule Dream documents. Capsule Dream decoded into 2,880 parts and 2,864 fasteners. The CLI run and Board smoke both exited successfully. Receipts are `codex-browser-bindgen-staged-retained-dec02.log` and `codex-browser-bindgen-staged-board-dec02.log` under ticket-generated output. This proves normal binding and Node initialization for the retained core. The fresh browser core, product-store publication and rendered browser workflow remain open.

Vite subsequently bundled the actual staged CLI package through the production Puzzle catalog and managed package resolver. The resulting Board entry loaded the emitted Wasm once, delivered all seven registered runtime assets, and opened distinct sessions for all four Board factories. Both Node-based checks exited successfully. The receipts are `codex-staged-board-vite-node-dec02.log` and `codex-staged-board-factories-dec02.log`. Running Vite under Bun had stopped the esbuild service, so these checks used Repo-managed Node. Browser launch availability is recorded in the [producer authority audit](browser-producer-authority-dec02.md).

The production catalog and resolver also built the Board and all three story entries together with this staged CLI package. The Repo tool registry invoked the same binary when selected through `SEMIO_TOOL_WASM_BINDGEN`. All four real fixture files matched the staged executable byte for byte, including its Wasm producer metadata, which differs from the stock executable. This selects the candidate for the existing tool entry. It leaves registered package publication open.
