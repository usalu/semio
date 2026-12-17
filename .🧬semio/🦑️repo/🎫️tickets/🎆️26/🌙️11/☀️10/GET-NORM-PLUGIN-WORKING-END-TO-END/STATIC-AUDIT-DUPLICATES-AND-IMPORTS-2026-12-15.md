# Static Audit: Duplicate Declarations and Broken Relative Imports

Date: 2026-12-15. Read-only audit of `/Users/ueli/Documents/semio/🧰️framework/`. No source file was modified, no git command was run, no build or repo run was started.

## Scope and method

- Files: all `.ts`, `.tsx`, `.mjs` under `🧰️framework/`, excluding `node_modules`, `.cache` and `🗑️generated`. 17,133 files scanned.
- A custom masker (Python 3, UTF-8) blanks comments, template-literal text and PowerShell/shell text embedded in template strings, keeping `${...}` substitutions as code. Brace depth is tracked on the masked text.
- Duplicates: column-0 `function`, `async function`, `const`, `let`, `var`, `class`, `enum` names. Overload signatures (ending in `;` before any body) and `declare` lines are skipped.
- Imports: `from`, `import(...)`, `require(...)`, bare `import "..."` with a `./` or `../` specifier, on code only (string and template content excluded). `\u{...}` and `\uXXXX` escapes are unescaped before resolution. Resolution tries the exact path, `.ts/.tsx/.mjs/.js/.json`, `.js` to `.ts` mapping, and `index.*`. Query suffixes (`?url`, `?inline`) are stripped.
- The masker is heuristic. One false positive from a masking desync was found and is listed below, so treat the results as strong but not exhaustive.
- Synthetic fixture check: the scanner correctly reports a real top-level duplicate and ignores overloads and template-embedded copies.

## Summary

| Check | Result |
|---|---|
| Top-level (brace depth 0) duplicate declarations | 0 |
| Same-name column-0 declarations nested in a block (shadowing, not a SyntaxError) | 2 real cases |
| Relative import specifiers checked (code only) | 69,466 |
| Unresolved after escape handling and extension mapping | 12 |
| Unresolved and broken in source (should be fixed) | 4 |
| Unresolved, gitignored generated output (expected absent in a static tree) | 7 |
| Unresolved, scanner false positive | 1 |

## Priority: `🛍️products/🦑️repo` and `🔨️modules/🏃️process`

### Duplicate declarations

- None at top level in either area.
- Shadowing (not a SyntaxError), both in `🛍️products/🦑️repo`:
  - `/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/📋️data/📥️load/🟨️.mjs` line 17 is a nested `function requireCurrentSourceInventoryV1` inside `loadSourceInventoryImplementationV1`. Line 23 is the top-level `export function requireCurrentSourceInventoryV1`. The top-level one is the exported API. The nested column-0 declaration is confusing and should be renamed or indented to its block.
- `🔨️modules/🏃️process`: no duplicates and no broken imports. The earlier hits there (`host`, `control`, `request` in `🚪️gate`, and `helper.ts` in `🔁️current-decision`) are fixture text inside template literals and are not code.

### Broken relative imports

1. **Broken require with wrong depth**
   - File: `/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🎯️scopes/🧪️tests/🟦️.ts` line 9.
   - Specifier: `require("../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts")`, which has 8 `../`.
   - Resolved to `🛍️products/🔨️modules/...`, which does not exist.
   - The target exists at `/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts`, so 9 `../` is required.
   - The require sits in a `try` block, so the failure may be swallowed and skip the Python-path test silently. Check that block.

No other broken imports in `🦑️repo` or `🏃️process` except the generated-output cases below.

## Other broken imports (source, outside the priority areas)

2. `/Users/ueli/Documents/semio/🧰️framework/🔨️modules/📁️filesystem/🧾️observation/📜️changes/projection-cache.ts` line 4: `import schema from "./🧬️schema/coverage.json" with {type:"json"}`. The `🧬️schema/` folder contains only `🔣️.json`.
3. `/Users/ueli/Documents/semio/🧰️framework/🔨️modules/📁️filesystem/🧾️observation/📜️changes/🧪️tests/coverage.ts` line 5: `import schema from "../🧬️schema/coverage.json"`. Same missing file as item 2.
4. Same file, line 6: `import vectors from "./coverage.json"`. The `🧪️tests/` folder contains `projection.json` only.

Items 2 to 4 look like a peer rename (`coverage.json` to `🔣️.json`) that did not update the importers. Fix the importers or restore the file.

## Unresolved, generated and gitignored (expected absent in a static tree)

`.gitignore` ignores `**/🤖️generated/` and `**/🕸️bindings/**`. These targets are produced by codegen or wasm builds. They are not moved directories, but they will fail under `tsc` or Bun until generated.

- `/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🐚️shell/🟦️.ts` lines 18 and 19: `./🤖️generated/🟦️.js`.
- `/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🕸️graph/🧪️tests/🧩️suite/🟦️.ts` line 256: dynamic `import("../../🤖️generated/🟦️.ts")`.
- `/Users/ueli/Documents/semio/🧰️framework/🔨️modules/⏳️async/🟦️.ts` line 2: `./🤖️generated/⏳️async/🟦️.ts`. The `🤖️generated/⏳️async/` folder exists but is empty.
- `/Users/ueli/Documents/semio/🧰️framework/📦️packages/🟦️typescript/🐚️shell/🪞️generated/🟦️.ts` line 5: `../../../../🔨️modules/🐚️shell/🤖️generated/🟦️.ts`.
- `/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🧪️tests/📚️storybook-plugins/🟦️.ts` line 10: `../../🤖️generated/🧩️plugins/🟦️.ts`.
- `/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🎁️browser-package/📦️packages/🦀️rust/🟦️.ts` line 1: `../../🕸️bindings/flow_core.js`. The `🕸️bindings/` folder contains only `package.json`.

## False positive (scanner)

- `/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🧪️tests/🔭️named-exports/🟦️.ts` line 47 (`./lib.ts`). This is a string fixture, not code. The masker desynchronised on that line. It is listed only so nobody chases it.

## Duplicate-name pairs reviewed and judged legitimate

- `🔨️modules/🚪️io/🪶️sqlite-snapshot/🧪️tests/🔬️rust-package-commands/🟦️.ts` (`source`, `mode`), `🔨️modules/🎒️pack/🔤️json/🧪️tests/🔬️rust-package-commands/🟦️.ts` (`source`), `🔨️modules/🧵️job/🧪️tests/🔬️rust-package-commands/🟦️.ts` (`mode`, `remaining`). Each name is declared inside a separate exported function body, so these are not duplicates.
- `🔨️modules/🎭️actor/🎟️retained-turn/📤️receipt/🟦️.ts`: the nested `function decodeActorReceiptWithEscrow` at line 8 is inside `actorReceiptDecoderFactory`, and the top-level `export const decodeActorReceiptWithEscrow` is at line 18. This is shadowing, not a SyntaxError. Rename the nested function or move it out.

## Limitations

- Only column-0 and brace-depth-0 checks are performed, as requested. Same-name declarations inside one block at deeper indentation are not analysed.
- The masker does not model regex literals fully. A desync like the `named-exports` case can hide or invent findings in files with unusual regex or quote usage.
