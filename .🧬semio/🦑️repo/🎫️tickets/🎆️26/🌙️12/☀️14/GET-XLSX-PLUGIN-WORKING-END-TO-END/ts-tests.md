# xlsx TypeScript / language-agnostic tests

Repo tooling (`repo run`, `repo typecheck`) is blocked by someone else's in-flight work: `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛬️materialise/🟦️.ts` imports `🔩️native/🚮️unlink/🟦️.ts`, which does not exist (exit 75 "Import refused"). Not touched by this slice. Everything was run with native bun 1.4.2 (`bun test`, repo root cwd, `./` prefix) and `tsc` (repo tsconfig, listed files).

## Results (all green after fixes)
| Target | Pass / Fail |
|---|---|
| xlsx `base/🧪️tests/🟦️.ts` | 2 / 0 |
| `base/📚️examples/🎬️demo/🧪️tests/🔬️unit/🟦️.ts` | 2 / 0 |
| `base/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts` | 11 / 0 |
| `base/🧬️schema/🧪️tests/🔬️unit/🧪️projection-rows` | 1 / 0 |
| `base/🧬️schema/🧪️tests/🔬️unit/🧪️duplicate-sheet-name` | 1 / 0 |
| `base/✏️editor/.../🏭️generic-tool-proof/law.test.ts` | 1 / 0 |
| hub io-matrix `🧪️xlsx-sheet.test.ts` | 1 / 0 |
| hub io-matrix `🧪️xlsx-package.test.ts` | 3 / 0 |
| hub io-matrix `🧪️route.test.ts` | 2 / 0 |
| home `🔀️xlsx-dependency/🟦️.ts` | 2 / 0 (was 1 / 1) |
| variant `📕️stdio-xlsx` boot-catalog / route / component-selection | 1 / 1 / 5, 0 fail |
| framework tests mentioning xlsx (10 files) | 36 / 0 (was 35 / 1) |
| `dev/📸️cut/🧪️tests/xlsx-lock-scope.test.ts` | 1 / 0 |
| oracles: `🐍️.py verify` (openpyxl 3.1.5, .venv), `🟦️.ts verify`, `🔁️calculation.ts verify` | all replay / re-derive OK |
| tsc over all 68 xlsx .ts files + hub xlsx tests | 0 xlsx errors (was 2) |

Not run: Rust oracle tests (`🦀️.rs`, need cargo), `xlsx-prototype` and `apps/📊️xlsx` (Rust only, no TS tests).

## Defects
1. `xlsx-dependency` "XLSX lock rows match remaining consumers": fixture `🔣️.json` `retainedXlsxByLock` listed 11 hub / 2 fixture-sweep xlsx crates; the locks now hold 43 / 9 (new split crates plus `worksheet-pin`). Root cause: stale expectation. Fix: regenerated the rows from the lock files.
2. `🧪️xlsx-package.test.ts` type error TS2345: inferred JSON union of `left`/`right` parts was not a `Record<string,string>`. Fix: `zip` takes `Record<string, string | undefined>` and skips undefined parts.
3. `retained-cut.test.ts` "XLSX accepts a pinned emitter...": `--source-cut=<64 hex>` with `--published-emitter` on react/prototype is accepted by the request parser (retained digest cuts, same law as the raster test) but the test and its SQLite oracle expected rejection. Fix: oracle models the digest form, row now `accepted:true`, test renamed.

Unrelated tsc errors seen in repo tool code (`host-capacity`, `replica`, `tiers`, `materialise`) belong to the parallel fleet work and were left alone.

## Changed files
- `✏️s/🔌️plugins/🪐️space/🗿️artifacts/🏠️home/🧪️tests/🔀️xlsx-dependency/🔣️.json`
- `🌎️hub/🧪️tests/🚪️io-matrix/🧪️xlsx-package.test.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧪️tests/retained-cut.test.ts`
