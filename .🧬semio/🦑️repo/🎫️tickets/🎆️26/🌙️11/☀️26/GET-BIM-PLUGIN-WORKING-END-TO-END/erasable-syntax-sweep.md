# Erasable syntax sweep

Goal: every module loads under Node 24 strip-only TypeScript (no parameter properties, `enum`, runtime `namespace`, `import x = require()`).

## Scan
`erasable-scan.mjs` (TypeScript AST, all `.ts`/`.tsx` under all source roots, skipping `.cache`, `node_modules`, `🗑️generated`) found 2149 occurrences in 965 files: 2141 parameter properties, 7 enums, 1 runtime namespace, plus 6 enums in `.storybook/preview.tsx`. No `import = require` or `export =`.

## Rewrite
- Parameter properties (about 960 files): `erasable-param-props.mjs` (AST-driven text edits, per-file style kept: minified stays on one line, multi-line stays multi-line). It declares the field before the constructor with the original modifiers and type, strips the modifier from the parameter, and assigns `this.x=x` after `super(...)` (or at body start). It refuses classes whose eager field initializers read `this` or a parameter, and parameters whose type cannot be read. Hand fixes: `BufferBuilder` (glb buffer), `History` (stock-edit test), `FontReader`, `UnicodeNormalizationJob`. A first run missed `;` after an unterminated `super()` in 5 files; fixed and re-verified.
- Enums became `const X={...} as const` plus `type X=(typeof X)[keyof typeof X]`: `SectionSpecificity`, `TreeItemCollapsibleState`, three `Phase` enums (dense, inverse, enclosure exchange), pdf content `O`, six storybook enums.
- `namespace kernelGeometry` (`🧊️3d/🟦️.ts`) kept as a type-only namespace (erasable); its single runtime function `solidRef` became `export const kernelGeometry={solidRef}` beside it (no callers found).
- Not touched on purpose: `units/sealed/**` (hash-sealed tool snapshot; one file was edited by mistake and restored byte for byte by reversing the edit), and two fixtures that deliberately contain the syntax: `🧫️fixtures/🧩️native-config/parameter.ts` (tests the runner transform; now excluded in root tsconfig) and `🧫️fixtures/📁️some/**` (already excluded).

## Guard
- Root `tsconfig.json` (extended by every package tsconfig): `erasableSyntaxOnly: true`, plus exclude `**/🧫️fixtures/🧩️native-config/**`.
- Test `🧰️framework/🔨️modules/🏃️process/🧪️testing/🔰️erasable-syntax/🧪️tests/🟦️.ts` with language-agnostic fixture `🧫️fixtures/🔣️.json`: 10 snippets (parameter properties, enum, const enum, namespace, import-require must give TS1294 from the TypeScript compiler; erasable forms must give none), and asserts the root tsconfig keeps the option.

## Verification
- Final scan: only the two intentional fixtures remain.
- `module.stripTypeScriptTypes(mode strip)` over all ~963 changed files: 0 failures. `node --experimental-strip-types` import of 8 touched modules: all ok (dense, inverse, font, glb buffer, tool-run version, framing, admission, 3d).
- `test_file`: erasable-syntax test, dense, inverse, font (12), tool-run entities: 5 files passed. `affected: true` selected nothing for the touched files.
- `typecheck` via MCP did not finish: two runs failed after about 47 minutes in graph/source phases (exit 2, no diagnostics visible). Type correctness of the rewrites (enum narrowing, `kernelGeometry` merge) is therefore not machine-checked; run `typecheck` again when the graph is healthy.

## Note
`🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts` was rewritten by someone else during the run (last-writer-wins) and its parameter properties came back; it was converted again and the final scan was clean except for the two intentional fixtures. Re-run `node erasable-scan.mjs <roots>` before closing to catch similar regressions. Only the own scratch folder `🗑️generated/erasable/` was removed.
