# Puzzle TypeScript, schemas and language-agnostic tests (2026-12-10)

## Results

| Check | Result |
| --- | --- |
| `repo test-file` on 19 candidate files | 5/5 routed files passed (mutation-schemas 4, transform-gesture 5, renderer-boot-variants 1, puzzle-board-session-factory 8, puzzle-brush-mesh-upload 11). The other 14 are not test files: no runner rule owns them (helpers, storybook, lifecycle drivers). |
| `@semio-tech/puzzle-js:test` equivalent, via `repo tools exec --light bun -- x vitest run --config 🧪️tests/🎚️config/🟦️.ts` | 15 files, 58 tests passed. It includes the dev `🔺️diff-parsers` Ajv cross-validation for 2D, 3D and 5D. |
| `repo run @semio-tech/puzzle-js:test` | Not finished: the graph slice waited more than 12 minutes for host capacity. Not a test failure. |
| `repo typecheck` (48 files) | Not finished: it stalled on lane cloning and on the generated-output owners of other projects (assets, framework-rs, ui-rs and others) under host memory pressure. |
| `publication-authority-audit` | Not run: the script needs a parent process envelope that only `repo run` issues. |

## Coordinator hint: retained fixtures

- `🧬️schema/🔺️diff/🧪️tests/🧬️retained/🧫️fixtures/{📋️lists.json,🔣️.json}` for 2D, 3D and 5D are consumed only by the sibling Rust test (`🦀️.rs`, through `fixture_text!`).
- The TS diff modules (`🧬️schema/🔺️diff/🟦️.ts`) only parse the delta wire shape (`removed`, `inserted`, `moved`, `modified`), validated against `🔣️.json` in `🧬️schema/🔺️diff`. They do not read the retained fixtures.
- The delta wire schemas did not change. The TS diff-parsers test passes.
- No TS drift, so no change was needed. The fixture changes are Rust-side (retained patch semantics).

## Fixes and touched files

None. No source files were edited. Logs are in `🗑️generated/ts-run/ts-*`.

## Blockers

- Host memory pressure and the graph and lane-clone waits block `repo run` and `repo typecheck`. Re-run both when the host is idle.

## Rerun

| Check | Result |
| --- | --- |
| `repo typecheck --no-importers` on `📦️packages/🟦️typescript` (7 files, `repo typecheck` local run) | Passed: 0 errors, 0 drift, exit 0. Its run needed about 6450 s of host capacity waits. |
| `repo run @semio-tech/puzzle-js:test` (x2, one in the first rerun, one retry) | Refused by the graph admission budget, exit 75: the target reaches 1271 projects, over the 1000 budget (heaviest admitter `@semio-tech/puzzle-plugin` 1184). Same refusal both times; the log says retrying does not help. Not a test failure. |
| `repo run @semio-tech/puzzle-js:publication-authority-audit` | Refused by the same graph admission budget (1271 > 1000), exit 75. Not an audit failure. |
| Equivalent vitest run: `repo tools exec --light bun -- x vitest run --config 🧪️tests/🎚️config/🟦️.ts` | Passed: 15 files, 58 tests, exit 0. |

Fixes: none. No type error or audit failure appeared in Puzzle code.

Open item outside the Puzzle type/audit scope: the budget refusal needs either narrowing the `test` and `publication-authority-audit` inputs/dependencies in `📦️packages/🟦️typescript/📋️project.json` (the `@semio-tech/puzzle-plugin` closure pulls 1184 projects) or a measured budget row in the repo admission budget schema. Not changed here.

Logs: `🗑️generated/tsr-run.test.log`, `tsr-run.audit.log`, `tsr-run.status`, `tsr-retry-test.log`, `tsr-vitest.log`. Typecheck logs live under `/home/deck/semio/.cache/f/runs/20261210T150509417Z-2266334-gqztgu` (first attempt, exit 2 from capacity) and `/home/deck/semio/.cache/f/runs/20261210T151722703Z-2293075-t9fswo` (passed).
