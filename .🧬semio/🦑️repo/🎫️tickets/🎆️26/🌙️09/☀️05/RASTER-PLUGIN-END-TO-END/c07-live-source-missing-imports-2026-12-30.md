# Restoring the Raster frontend import graph

At 05:15 UTC the live entry linker reported two unresolved imports (20261230T051523280Z-8842-4jiy7e). The file port had lost its abort-aware wait export, and the shared icon renderer referenced an authored solid-cut package absent from this replica.

The exact production solid-cut files existed on g1-server and g1-m14. Both authorized mesh reads returned byte-identical copies (20261230T051718947Z-14717-ouxen0 and 20261230T051718946Z-14718-dimjfh). The file identities are:

- `🔌️host-ports/🔪️solid-cut/🟦️.ts`: SHA-256 `3371fa834c9be71048fa39eea2d79286725a612ee86f155dd2827c6d8565746e`.
- `🔌️host-ports/🔪️solid-cut/🧩️placed/🟦️.ts`: SHA-256 `3a916a92f5471434d017ddd7a338de50cd4f37d5ee86628567ca4bb6321e8fa7`.

Each missing production path was created only after both source digests and decoded bytes matched. An exclusive file install guards a concurrent arrival, which is accepted only if byte-identical. No extant file was overwritten and the authored geometry code was preserved verbatim (20261230T051755915Z-16578-ik5xdq). The additional solid-cut tests on g1-m21 were still authored on that peer and absent from the hub at this observation. This recovery does not claim their execution.

The recovered file picker port exports `waitForBrowserFileV1` and forwards cancellation through native chooser, fallback chooser and byte reads. Eight focused tests passed (20261230T051703518Z-13844-muzyia), and isolated strict TypeScript passed (20261230T051710660Z-14286-e0fzhb). See the [Browser Store custody note](./browser-copy-identity-reservation-2026-12-29.md) for the mounted workflow validation.

The live Raster React frontend linked 2,531 modules with an empty error list (20261230T051804251Z-16928-3b6h73). This is an import-graph check, separate from the official Vite build and packed release.

A focused local restore check used independent Three.js box geometry and signed tetrahedron volumes: subtracting two side-two cubes with unit overlap gave source volume 8 and result volume 7 (20261230T052607624Z-41175-w5t7at). This checks the recovered subtraction module at one known geometry and does not stand in for the peer's full geometry suite. The reopened mounted file selection and import cancellation checks passed 4/4 (20261230T051827374Z-18106-7sq3lf), and the combined Document Library suite passed 74/74 (20261230T051804232Z-16959-5rx1l1).


## Model cache closure at 06:22 UTC

A subsequent live link found two missing shared model-cache modules (20261230T062129128Z-2862-us86j0). The hub and g1-m14 had matching authored cache, estimate, fixture, fixture schema and suite bytes. Authorized peer reads and the exclusive restore validated all five paths without replacing existing source (20261230T062252784Z-6590-q4cbb4). The peer g1-m21 showed a different in-progress cache shape, which was left alone. All six restored cache laws passed (20261230T062259008Z-6963-yjcsup). The live Raster React entry resolved 2,538 modules with zero problems (20261230T062259011Z-6962-j5b1uu).


## Solid Exchange module linkage at 06:46 UTC

The static linker reported a missing named export from the authored CommonJS topology reader (20261230T064417351Z-68356-xc0zeo). A tiny Vite build of the actual named import linked and executed successfully (20261230T064521813Z-71252-ntxqz0). The report was due to static preflight interop. The shared frontend reader now imports the CommonJS module object and calls its typed property, matching the author's `module.exports` declaration. The module's implementation is unchanged.

A Vite build of the actual frontend owner decoded all 12 edges of the common unit-cube fixture (20261230T064642530Z-75129-sl89nl). Focused strict TypeScript passed (20261230T064650591Z-75549-3pv33c), as did the three cylinder geometry laws (20261230T064650591Z-75550-n7jmgy). The full live module linkage resolved 2,541 modules and reported no errors (20261230T064642533Z-75128-oxmzx2). This lightweight Vite proof does not stand in for the official Raster distribution.

### 07:37 UTC, December 30

The [mounted Shell recovery test](shell-browser-recovery-creation-2026-12-30.md) originally had a live Vite import-analysis failure at `World3dHost/🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts`: its authored sibling `World3dHost/🎞️rig/🦴️pose/🦵️influences/🟦️.ts` was missing. The red receipt was `20261230T073524041Z-25300-fmo8iw`. Authorized read receipts from g1-server `20261230T073608027Z-29387-nvd4l3` and g1-m14 `20261230T073613298Z-29964-9e2i8q` matched both the raw 4,172 bytes and SHA-256 `b9c7291aa0be7ba1d86e7d8bcf458656aa4ac812adaa69636fc7166df372b415`. The exclusive restore from exactly those bytes is `20261230T073712512Z-35444-pi8wie`; no local author file was overwritten. The mounted test subsequently completed, with 24/24 checks passing.
