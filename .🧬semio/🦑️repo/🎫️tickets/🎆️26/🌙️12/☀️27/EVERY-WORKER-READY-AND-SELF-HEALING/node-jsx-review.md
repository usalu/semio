# 🧐️ Review: g1-m07's Node JSX set

Read only, no live edit, nothing run. Paths below `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`; `C` = `🏗️build/📥️source/🔏️closure`, `A` = `⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers`. Live at 07:43.

## What it is

Two sets: 07:33 (8 files) and a second one at 07:36:44 (12 files: authorizers, memo, workspace, read session, schema, promotion, proofs).

- The Node loader and the strict Node parse compile `.tsx`/`.jsx` with the workspace's `node_modules/typescript`.
- The capture reads the imports of such a file from that compiler's output and marks it in its import map (`semio:compiler/typescript` → `installed:typescript@<version>+<hash>`).
- Strict-parse proofs are keyed by the compiler identity; the promotion re-parses every JSX file each time.

## Is it right

The Node side hangs together. **The set as a whole is not right: it contradicts the Bun side.**

| Step | JSX becomes |
|---|---|
| capture rows of a command closure, Node loader, strict parse (`C/🟢️node/🟨️jsx.mjs`, `JsxEmit.ReactJSX`) | `react/jsx-runtime` |
| Bun loader, authorizer bundle step, native bundle, `closureLiteralSitesV1` | `react/jsx-dev-runtime` |

So a `.tsx` in a sealed closure is captured with `react/jsx-runtime` only, and the Bun loader then refuses it, because it transpiles to `react/jsx-dev-runtime` and that edge is not admitted (`C/🍞️bun/🟦️.ts`, the `endsWith('/jsx-dev-runtime')` check of my TSX stage). Found by reading, not run. **No sealed entry holds a `.tsx` or `.jsx` today** (all ten current manifests checked), so nothing fails yet.

`closureSourceLoaderV1` is not duplicated: it still chooses the Bun loader. The new code has its own endings test (`jsxSourceV1`, `/\.[cm]?[jt]sx$/`).

## The questions

- **`strictParseRowsV1`:** name and result unchanged; two optional options (`compilerRoot`, `compilerMarker`). `compilerRoot` defaults to `process.cwd()`: called from elsewhere with JSX files it answers a `(strict-parse)` failure.
- **`🟨️.d.mts`:** no longer true. `sourceClosureNodeModuleTextV1` now takes `jsx` and `compiler`. `🟨️jsx.mjs` has no declaration file.
- **Loaded into the snapshot:** no compiler image. The compiler is read from `node_modules` at capture, at promotion and at load, only when the closure holds JSX. The snapshot gains the marker string, `🟨️jsx.mjs` and its schema import. The capture digest includes the marker when a compiler was used.
- **Workers without `node_modules` (g1-m14, g1-m17):** no effect today. With one `.tsx` in a closure their capture and load would fail on the missing compiler.

## Faults and risks

1. The JSX rule, above.
2. `C/🍞️bun/🧪️tests/captured-owned-import.test.ts` expects `Admitted-JSX-compiler-identity-required` from the captured Bun loader. No live file holds that text: the case is red, and the Bun half of the set was never published.
3. `C/🟢️node/🟨️.d.mts`: stale signature.
4. `A/🟦️.ts` `scannedImportRowsV1`: the site-row key has no compiler identity, and `siteImplementationV1` hashes the policy and `🟨️jsx.mjs`, not the compiler: stale rows after a TypeScript upgrade.
5. `C/🟢️node/🟨️.mjs`: every `.tsx` row must carry the marker, also one with no imports at all (a data file).
6. `~/.local/share/semio/closure-jsx-stage` stages `🟨️jsx.mjs` as a new file; live has it. Withdraw it.

## Proposed small stage (not built): one JSX rule

- `C/🟢️node/🟨️jsx.mjs`: `JsxEmit.ReactJSX` → `JsxEmit.ReactJSXDev`, so every step names `react/jsx-dev-runtime`.
- `captured-owned-import.test.ts` and the strict-parse cases: expect the development runtime; drop the Bun marker case, or g1-m07 publishes the Bun half.
- `C/🟢️node/🟨️.d.mts`: the two parameters, and a declaration for `🟨️jsx.mjs`.
- One case: capture a `.tsx` and load it with both loaders.

The other direction (production everywhere) would also change the Bun loader, the bundle steps and the runtime option.

## `sealed-faults-stage`, re-based

Three-way onto live: `A/🟦️.ts` (10 conflicts), `🏗️build/🏛️sealed/📤️promotion/🟦️.ts` (1), `A/🧬️schema` (clean). Resolution: live's compiler handling kept; `closureInputsV1` gets the compiled text where live reads it; counted files are left out of the new JSX proof; `C/🟢️node/🟨️.mjs` is added to the stage with one filter, so that a counted `.tsx` (no imports) does not demand a compiler marker. That filter has no case. Until the rule is one, `closureInputsV1(source)` and the builder differ for `.tsx` (change-sets).

| File | sha256 |
|---|---|
| `A/🟦️.ts` | `4cf100a9f27d10339183ace92a52ac4e170bf4b621e07c4eb0e2729eb1aedde8` |
| `A/🧬️schema/🔣️.json` | `7e0398f11d0878ba9f5b41838feda38f3929af6e3db8a50cb143e99e9f5ec35a` |
| `🏗️build/🏛️sealed/📤️promotion/🟦️.ts` | `4e19958cab20c8a1d83c95afb7a10294633378fc87acbfc04292c307c98d0d9f` |
| `C/🟢️node/🟨️.mjs` (new in the stage) | `5aa1e6e2e0e47aca41857bce8470f04c36c5e955bda70cc48303da4c6f02da19` |

Transpile of the staged `.ts`/`.mjs`: 13 files, 0 bad. Composition builds (445 paths). Test command unchanged.

## Built: `jsx-one-runtime-stage` (07:46, not landed, nothing run)

Bases are live at 07:46 (g1-m07 changed `captured-owned-import.test.ts` and `🟨️.mjs` again at 07:42). Nothing outside tests named `react/jsx-runtime`: no policy, schema, proof identity or marker. The proof identity and the site-row store hash `🟨️jsx.mjs` or its function text, so both renew themselves.

| File (below `C`) | sha256 |
|---|---|
| `🟢️node/🟨️jsx.mjs` | `7a655144e758f327fc59c653a3d3e766223e8cc0e6dee4a6f6155f70a30c24f4` |
| `🟢️node/🟨️.d.mts` | `35691e751fa91046856179648deeeb74c1001ff2706c9aca2717083e4421d1be` |
| `🟢️node/🔬️strict-parse/🧪️tests/🟦️.ts` | `d11bbdaedb6919a113415e92c0653e58055a96dba52c13840ce5c02890c10535` |
| `🍞️bun/🧪️tests/captured-owned-import.test.ts` | `8ffeb06cdcc69c4d2013a493bcb0564598a745be3c35d831b5c5b7e602aeba55` |
| `🍞️bun/🧪️tests/captured-jsx.jsx` (new) | `8a65ce94d591eb6632bac50bc6a8303092434c836880a366046b5baebdf58a3f` |
| `🍞️bun/🧪️tests/captured-tsx.tsx` (new) | `0990d5d00233465c1ffe2d5b9407bb5f81c6e25bc14b6e628e57feafc8d56ad1` |
| `🍞️bun/🧪️tests/captured-jsx.json` (new) | `1a83b52c9acbf3545c133dbe4fa2bf008eeccfdf4d85f2f5e29f6a405562de0e` |

The red cases had a second cause: the fixtures `captured-jsx.jsx` and `captured-tsx.tsx` are in no journal and not in git. They are written now.

The marker expectation: the present Bun behaviour is right. Bun runs no TypeScript compiler, so the marker says nothing to it; what binds it is the admitted runtime edge. Both marker assertions moved to the Node loader, which has the check, and Bun got its own refusal case for an unadmitted edge.

Order: no file in common with `sealed-faults-stage`, so no `after`. This one first.

`sealed-faults-stage` got the case for its filter in `🏗️build/🏛️sealed/🧯️faults/🧪️tests/🟦️.ts` (`5f5b68e594a64591ff3ea7c00455706a679dc4db10ef224b3188635f8c988fba`).

Script: `jsx-one-runtime-tests.sh`.
