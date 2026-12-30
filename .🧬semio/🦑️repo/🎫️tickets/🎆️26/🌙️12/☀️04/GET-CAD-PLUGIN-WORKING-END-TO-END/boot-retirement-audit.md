# WGPU host retirement diagnostic

The neutral cases in `boot-retirement-cases.json` specify the required DOM outcome for a fault, successful cleanup and replacement ownership. `boot-retirement-dom.mjs` extracts the authored renderFault function and retirement callback and executes them in JSDOM with synthetic fault text. It checks the resulting DOM independently of source spelling.

Run `SEMIO_LANGUAGE=en repo tools exec --light bun -- <ticket>/boot-retirement-dom.mjs` from the repository root. The source extraction expects the retirement assignment to use an arrow callback. Update the extraction if the implementation changes shape.

The pre-fix run exited 1. The alert disappeared after retirement, successful cleanup passed, and the replacement was erased. The updated diagnostic passes after the ownership fix for fault, success, cancellation, cancelled fault and replacement cases. The log is in `🗑️generated/boot-retirement-dom.log`. The diagnostic supplies the fault and abort state, uses synthetic fault text, and does not execute the worker transport or full browser mounting.

## Pages source resolution

The packer invokes `publish-site.vite.mts` using the live repository root. A read-only Bun package resolution of `@semio-tech/framework-renderer-wgpu` returned the authored `🧑‍🎨engine/🎯️targets/🧊️wgpu/📦️packages/🟦️typescript/📚️library/🟦️.ts` under the OS renderer module. That file reexports `../../../🎬️renderer-boot/🟦️.ts`, which imports `../🌐️browser-host/🟦️.ts` and calls `mountWgpuBrowserHost`. The inspected chain names TypeScript source directly. No generated browser asset is referenced by these exports.

The Pages Vite config retains the base resolve aliases and can overlay explicitly listed source files through `SITE_SOURCE_OVERLAY` and `SITE_OVERLAY_ROOT`. If an overlay includes the browser-host file, verify its bytes against the fixed live file before packaging. The overlay plugin rejects declared files that were not loaded. This inspection did not run Vite, so final Vite resolution and bundled bytes remain to be checked on the actual build.
