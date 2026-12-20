# XLSX integration recovery, 2026-12-20

## Implementation

- The development contribution pairs each XLSX variant with its exact editor, binds the component package ID to the plugin, and binds the output filename to the alternate Cargo package. Release and component-scoped requests preserve their existing selections.
- The prepared playground build, held proof, model, component stages, and lean prototype profile now carry the exact alternate package. Registry source admission reuses the owning Cargo workspace to locate both packages and checks that the original owner and alternate describe the same runtime source contract. The alternate stays outside ordinary component discovery.
- The browser completion checks the prototype model, receipt, source cut and app roster before lending the catalog entry. The prepared session uses that entry and advertises the XLSX playground rows for that component.
- Array authoring faults share their English and German notices with the shell catalog. Headless edits carry a stable fault code without picking a UI language. Cargo now registers the window-model laws for all three XLSX dialects and both app roles.
- The fallback journey harness selects the XLSX prototype, prepares the session and support files, and propagates a failed journey through its exit code. The debug publication helper has synthetic receipt fields, so evidence from that path needs independent build provenance.

## Verified during this run

- The XLSX package and sheet tests, openpyxl replay, TypeScript generator replay and calculation oracle passed. [TS and oracle receipts](ts-replay-2026-12-20.md)
- The variant selection, route, boot, prototype completion, ordinary/retained completion, and factory completion suites passed together (11 tests). The prototype source/target, contribution and scoped model suites passed together (8 tests). Profile, driver and prepared exact-replay coverage passed (22 tests). [Driver details](prototype-driver-findings.md) [Model details](prototype-model-stage.md)
- The generated playground catalog was read directly. Base, Strict, and Transitional select the authored XLSX prototype Wasm in prototype mode and do not select it in release mode. The hub production preparation suite passed all five cases. The restored scoped S request passed fresh and pinned parsing, resume, and prepared orchestration checks.
- Cargo metadata in the XLSX workspace recognizes `window_model_laws` and `editor_laws`. The updated Rust files passed a rustfmt parse check. These checks do not run the Rust tests.
- Browser prerequisites restored locally include the generated catalog and session, the browser shims, and an independently byte-verified font bundle. [Browser evidence](browser-rerun-2026-12-20.md)

- Locked, offline hub Cargo metadata identifies both the Stdio and XLSX prototype packages as component cdylibs. German CLI help matches the language-agnostic entrypoint fixture, and English help also lists the scoped route.

## Open verification

- The native XLSX tests and hub editor catalogs did not reach Cargo on the admitted route. Direct fleet attempts encountered a non-ready worker, an unavailable store, or insufficient scheduler headroom. The local single-job component build was admitted to a shared lane but cancelled after more than six minutes waiting for memory; the fallback with the host governor disabled was rejected before Cargo started because exact native capacity custody is required.
- The browser needs fresh published Stdio and XLSX prototype components and the renderer Wasm packages. Previous English and German journey passes in `live-journey.md` are historical evidence. The latest browser journey has no current pass. The normal `repo ./📜️script.ts dev playground stdio-xlsx react prototype --source-cut` launch was still queued for the 1,792 MiB generated-source grant after nearly eight minutes. The renderer targets timed out at 300 seconds without delivering any Wasm.
- The repository TypeScript check waited on graph capacity. The direct TypeScript compiler fallback hit the bounded 896 MiB heap before a verdict on the framework files. Fleet workers g1-m08 and g1-m22 declined split component builds for a held lease and a replica still catching up, respectively.
- Fleet degradation and hub retry friction were logged as `g1-m11-299` and `g1-m11-300`. The cache reclamation dry run found less than 10 MiB eligible at the requested reclamation size, so there was no safe disk cleanup that could free a build lane.

[Hub retry evidence](rust-catalog-retry.md) · [Fleet audit](current-audit.md)

## Prepared activation owner correction

The live native publisher produced both exact descriptors and exposed a failure resolving the alternate XLSX facet as a canonical component facet. Prepared production activation now retains the authenticated source projection alongside the alternate session projection. It binds the plug-in, package, deployment directory, and exact declared production and alternate manifests using the held prototype proof, checks that the alternate stays inside the authored component owner's tree, and hashes that owner's source root. The independent SQLite regression admits the exact substitution and rejects forged identities, mismatched manifests, and an alternate outside the owner tree. The broader prepared activation and orchestration replay passed all 18 tests with 632 assertions in run `20261220T082502565Z-46746-b16xi0`, including CAD and the XLSX scopes.
