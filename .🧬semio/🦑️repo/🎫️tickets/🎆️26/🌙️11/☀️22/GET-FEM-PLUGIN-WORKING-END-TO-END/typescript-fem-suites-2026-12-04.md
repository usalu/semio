# FEM TypeScript Suites, 2026-12-04

Run natively (bun 1.4.2, vitest 4.1.12, tsc from `C:/semio/node_modules/.bin`) because `repo run` stalls in snapshot capture. Raw logs: `🗑️generated/ts-2026-12-04/`.

| Suite | Result | Log |
| --- | --- | --- |
| FEM JS package vitest (`🧪️tests/🎚️config/🟦️.ts`) | first run 1 failed / 61 passed / 2 skipped; after fix 13 files, 62 tests passed, 2 skipped (matches 12-01 baseline) | `fem-js-vitest.log`, `fem-js-vitest-2.log` |
| 2D and 3D package bundle + declarations (`fem-typescript-package-check.ts`) | pass, 19 exports each (73 and 81 declaration files) | `package-check.log` |
| SQLite snapshot suites 2D + 3D (`bun test`) | 45 pass, 0 fail, 791 assertions | `sqlite-snapshot.log` |
| Window-config contracts 2D + 3D (`🧪️composition-window-contract.ts`, Ajv and fast-json-patch oracles) | pass | `window-contract.log` |
| FEM-owned bun tests (variant-tag, receiving cold/work) | 5 pass, 120 assertions | n/a |
| Strict `tsc --noEmit` (`fem-strict-tsconfig.json`: plugin FEM, dev FEM variant, dev FEM) | first run 6 FEM errors; after fix 0 FEM errors, 11 errors in framework files outside FEM | `tsc-strict.log`, `tsc-strict-2.log` |

## Real bugs fixed

1. Shared result-projection schema out of sync (vitest failure `shared FEM result modes project eigenvectors...`). The fixture `result-projection/🔣️.json` and the Rust `supported_mode_index` gained `supportedIndices` (concurrent edit at 18:37), but the strict JSON schema still had `additionalProperties: false` without it and TypeScript had no counterpart. Schema-first fix: declared and required `supportedIndices` in the schema, added `supportedResultModeIndex` to the TypeScript result-mode module (mirrors the Rust law), and extended the shared-authority test to check every fixture row plus an independent oracle.
2. Strict tsc: six `db.run(sql, a, b, ...)` calls in bun:sqlite tests did not match bun-types' bindings signature. Switched to the array-bindings form (runtime identical; tests still pass).

## Not FEM, left alone (strict tsc residue, 11 errors)

- `🧰️framework/.../♾️infinite/🌍️world/🎨️r3f/🧱️collision/🟦️.ts` (5): two `@types/three` copies in the content-addressed cache.
- `🧰️framework/.../🧑‍💻dev/🪝️host-ports/🕸️wasm-bindings/🟦️.ts` (4): generated wasm packages (`@semio-tech/framework-surface-rs`, `flow-core`, `framework-editor-rs`) absent natively.
- `🧰️framework/.../🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts` (1): missing `recoverRepositoryRustPassStorageV1` export, framework owner.
- `🧰️framework/.../📚️library/🎛️commands/🛠️dev/📸️cut/🟦️.ts` (1): callback type mismatch, framework owner.

## Changed source

- `✏️s/🔌️plugins/🏗️fem/⚙️engine/🖥️app-surface/🧬️schema/👁️result-projection/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/⚙️engine/🖥️app-surface/🧬️schema/👁️result-mode/🟦️.ts`
- `✏️s/🔌️plugins/🏗️fem/🧪️tests/🧪️shared-authority/🟦️.ts`
- `✏️s/🔌️plugins/🏗️fem/🧪️tests/🏷️variant-tag/🟦️.test.ts`
- `✏️s/🔌️plugins/🏗️fem/🧪️tests/🛬️receiving/❄️cold/🟦️.test.ts`
- `✏️s/🔌️plugins/🏗️fem/🧪️tests/🛬️receiving/🪙️work/🟦️.test.ts`

Ticket helper: `fem-strict-tsconfig.json`.
