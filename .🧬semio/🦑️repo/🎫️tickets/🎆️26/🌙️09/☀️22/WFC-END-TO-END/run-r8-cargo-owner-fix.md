# Cargo Test File Ownership

The installed `repo test-file --dry-run --json` refused both Grid3D and WFC3D fill unit files. Direct indexing of their genuine mirror manifests proved both modules are unconditionally included, but the normal search stopped after the fill and editor domains; the mirrors are under a sibling schema domain.

The source resolver now checks the nearest Cargo package’s explicitly declared, non-root component workspace only if the two existing bounded domains found no candidate. The workspace must exist as a declared workspace and contain the requested file. Existing ambiguous and conditional matches still refuse. The repository root and unrelated workspaces are not searched by this fallback.

Changed files under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧭️runner/`:

- `🟦️.ts`
- `🧪️tests/🟦️.ts`
- `🧪️tests/🧫️fixtures/cargo-workspace-fallback.json`

The portable fixture failed before the fix (run `20261220T044943533Z-30483-oo9u0x`), then passed together with the existing bounded-domain/uncertain-owner test (run `20261220T045024481Z-33896-pg3d5k`: 2 passed). The retained `owner-diagnose.ts` script invokes the live TypeScript router and selects `semio-s-artifact-wfc-grid3d-tests --lib` and `semio-s-artifact-wfc-3d-tests --lib` for the real paths (run `20261220T045018602Z-33277-9jfrg1`). This checks routing only.

The installed executable still contains its previous resolver until it is rebuilt; no executable rebuild or Cargo build was started.

## Native Rust parity

`🧭️runner/🗂️workspace/🦀️.rs` now uses a second candidate pass over the already bounded, admitted members of the nearest package’s explicit non-root workspace only when the initial two domains produced no certain or uncertain match. It retains scope admission, evidence and traversal budgets, and existing ambiguity/conditional refusal. `🧭️runner/🗂️workspace/🧪️tests/🦀️.rs` reads the same portable JSON fixture as TypeScript and additionally covers implicit-workspace refusal, conditional ownership and ambiguous fallback owners.

Registered Bun run `20261220T045306403Z-51121-0nunb4` still passed both relevant TypeScript tests with the expanded shared fixture. Native Rust tests have not run because active acceptance jobs retain the available build capacity. The installed CLI’s direct dry-run uses the native resolver, so this source change must be compiled and promoted before the installed dry-run can demonstrate the repair.

## Deferred admission correction

The native resolver now calls `scope.admits` for far-workspace candidates only inside the fallback pass. A close-domain result skips that pass; without an eligible explicit non-root workspace, far candidates are not admitted at all. The Rust fixture now asserts a close editor owner is returned without reading the remote mirror source. TypeScript was inspected: it only invokes the workspace-domain search when the direct, included and uncertain close results are all empty.

Light Bun run `20261220T045545823Z-58496-zivtbw` passed both relevant TypeScript tests. The Rust fixture still awaits the native build.
