# Browser Canvas Lean Profiles

The Surface final in full release `wWAPGM2` was blocked by the 6,144 MiB cold thin-LTO estimate and the unchanged physical margin. No exact final measurements were found for Surface, Editor or NodeGraph. These three managed browser-canvas builds now select the existing release no-LTO profile only when the actual issued Cargo build selects their captured single-library component manifest:

- `🧰️framework/🔨️modules/🗺️surface/🧩️component/📦️packages/🦀️rust/Cargo.toml`
- `🧰️framework/🔨️modules/✍️editor/🧩️component/📦️packages/🦀️rust/Cargo.toml`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🧩️component/📦️packages/🦀️rust/Cargo.toml`

The first two resolve to repository owner `🧰️framework/Cargo.toml`; NodeGraph resolves to `Cargo.toml`. Their producer scripts all request `browser-canvas`. The ingress remains unchanged: it derives a single manifest from actual Cargo arguments and requires it among captured workspace input documents. Browser-module and browser-canvas allowlists are separate; an unrelated canvas, wrong producer, ambiguous package/workspace selection, isolated workspace or non-build operation retains its prior profile. The profile does not weaken physical-room admission, and its generic cold no-LTO forecast is an estimate, not a measured package peak.

The focused profile and history suites passed 49 tests and 2,754 assertions. Follow-up focused cases pass the production WASM argument generator, actual repository owner and expected emitted LTO selector for all three manifests; a SQLite oracle checks exact role isolation. `repo limits` reported no near-limit files. No competing build was started; actual Surface, Editor and NodeGraph package outputs, peak memory and runtime behavior remain to be verified by the release.

Captured lane n has exact role-bound staged overlays under `🗑️generated/browser-canvas-overlay-0.json` (schema SHA-256 `d6d24eae2fa0b7c939d1364ce5ca2784228233571f3046656e1fb97abbc2c053`) and `🗑️generated/browser-canvas-overlay-1.ts` (profile SHA-256 `8205e56c001bb77800e2c0a663a20162e7fbae4b7a1574042150db87977bc9bb`). The staged schema intentionally excludes unrelated newer live stdio-bim and GIS codegen entries.
