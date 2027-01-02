# World3d linkage repair

Restored the World3d suggestions long-press export by re-exporting the existing shared editor gesture constants. Restored surface-raycast material clipping with world-space plane half-space tests and union/intersection semantics. The neutral `clipping-cases.json` fixture is checked against Three.js plane distances in `clipping.test.ts`.

Focused Bun test passed: `20270101T191523923Z-23579-y7choz`. The full authored Draw linkage run `20270101T191518529Z-23255-77pvqf` traversed 2,388 modules and no longer reported either World3d defect. It remains red for unrelated missing `MediaExportTerminalFault` and `🛡️intents/published.ts`. No full build or TypeScript typecheck was run.
