# Renderer-aware distribution linkage

The BIM browser contribution dynamically imports the active renderer. The former preflight treated every virtual module as external and reached only about 270 modules, missing renderer errors. It now resolves exactly `virtual:semio-active-renderer` through the same `activeRendererPathV1` helper and selected Dev root and renderer used by Vite. Other virtual modules remain external. A missing selected adapter is reported as a problem.

The neutral schema and fixture exercise a missing export under the chosen adapter, exclusion of the other adapter, another renderer selection, missing adapter handling, and unrelated virtual modules. The independent esbuild oracle agrees on the missing selected export. Red before the change: run 20261226T202046065Z-80029-n25i30. Green: 4 tests, 14 assertions, run 20261226T202253452Z-92503-ppl6bc.

The real BIM entry first reached 2,004 modules and reported four renderer surface exports in run 20261226T202200667Z-87447-mzwejq. After the parallel renderer owner reconciled those exports, the same linkage completed with 2,004 modules and no problems in run 20261226T202343101Z-98255-bbjoc7. The reproducible light runner is `link-bim-renderer.ts` in this ticket. The workspace scan found only the production script, its tests and that runner as callers, and each now supplies the renderer fields.

## CommonJS defaults

The production distribution script and the managed component command reach CommonJS fixtures and subprocess helpers. The scanner previously inferred their export surface as ESM and treated valid default imports as missing. It now asks esbuild to use its JS loader for .cjs, preserving its CommonJS interop. The schema-backed test checks both an ESM named import and a module.exports object. An independent esbuild build imports the actual default and evaluates it. The focused run failed before the change (20261227T002248941Z-68541-gq8egr) and passed with five tests and 17 assertions (20261227T002311532Z-74648-pief16). The actual production command entry linked 3,952 modules and the actual component command linked 3,832 modules, each with zero errors (20261227T002311532Z-74656-okrvuo and 20261227T002311656Z-74657-9r9p7r).

A separate BIM runtime probe (20261227T002553407Z-18402-0njo8d) found a published TypeScript wire-contracts entry forwarding a name absent from the source module. A workspace symbol search found no TypeScript consumer or implementation (20261227T002646720Z-31361-ou55xz). Its Rust namesake remains enforced in the native owned-document store codec. The stale TypeScript forwarding entry was removed and the aggregate archive limit remains exported.

The live BIM React browser entry passed again with all 2,015 modules linked and zero problems (20261227T002855117Z-65928-7h5gbu). Archive admission tests independently passed all three neutral cases and 38 assertions (20261227T002840021Z-61558-nfc2sw). The producer owner rerun linked 295 modules with zero problems (20261227T002827940Z-58307-pw75hd).

## Production script binding

The release script's native linker pass found imports but could not report a free local identifier. A separate TypeScript semantic regression reproduced the unbound `renderer` shorthand on the production linker call (20261227T004005915Z-95509-ou41p3). The production build now uses the renderer from validated release selection for linkage, the Vite artifact identity and the Vite environment. The neutral selection fixture includes BIM release mode and compares the full result with SQLite-verified admission. The semantic and fixture tests passed 2/2 with 15 assertions (20261227T004028478Z-96259-ni75jz).
