# Puzzle Plugin Build and Test Target Inventory (2026-12-05)

Read-only audit. Sources: the 8 `📋️project.json` files under `✏️s/🔌️plugins/🧩️puzzle` and `🌎️hub/🧩️compositions/🧩️puzzle`, their `📜️script.ts` routers, the vitest config `🧪️tests/🎚️config/🟦️.ts`, and the test folders. `repo show project` timed out (exit 124 after 120 s) for all 8 projects because the host was queued on memory admission, so project-graph data is not included. Cost is classified from the target wiring, not from the graph.

## Projects and targets

| Project (`name`) | Project root | Language / cost | Target | Executor and command | Test coverage |
|---|---|---|---|---|---|
| `@semio-tech/puzzle-js` | `✏️s/🔌️plugins/🧩️puzzle/📦️packages/🟦️typescript` | TS, vitest. Cheap | `test` | `repo:script`, `repo ./📜️script.ts test` (vitest) | `🧪️tests/🧬️mutation-schemas/🟦️.ts`, `🧪️tests/📚️storybook-index/🧪️tests/🟦️.ts`, `🧪️tests/🧪️transform-gesture/🟦️.ts`, `🧪️tests/🚀️renderer-boot-variants/🟦️.ts`, `🗿️artifacts/**/📚️examples/**/🧪️tests/🧩️example/🟦️.ts`, `🧑‍💻dev/🧩️puzzle/🧪️tests/🔺️diff-parsers/🟦️.ts` |
| `@semio-tech/puzzle-js` | same | TS, Bun, Ajv. Cheap | `publication-authority-audit` | `repo:script`, `repo ./📜️script.ts publication-authority-audit` | Fixture `🧪️tests/🧫️fixtures/🔏️publication-authority/🔣️.json` plus source audit (`🔏️publication-authority` oracle) |
| `@semio-tech/hub-puzzle-retained-test` | `🌎️hub/🧩️compositions/🧩️puzzle/🧵️retained` | TS, Bun test. Cheap | `test-ownership` | `repo:script`, `repo 📜️script.ts test-ownership` (`bun test ./🧪️tests/🔮️ownership/🟦️.ts`, 30 s per test) | `🧵️retained/🧪️tests/🔮️ownership/🟦️.ts` |
| `@semio-tech/hub-puzzle-retained-test` | same | TS, runs native and cargo-backed suites (not verified). Expensive | `test-native` | `repo:script`, `repo 📜️script.ts test-native` (`runNativeTestScript`) | Native original artifact cohorts |
| `@semio-tech/puzzle-5d-react` | `🎯️targets/⚛️5d-react/📦️packages/🟦️typescript` | TS, vitest. Cheap to moderate | `test` | `repo:script`, `repo ./📜️script.ts test` (vitest, config `🧪️tests/🎚️config/🟦️.ts`) | Same vitest include set as `@semio-tech/puzzle-js` |
| `@semio-tech/puzzle-5d-react` | same | Browser time-travel. Expensive | `verify-lifecycle` | `repo ./📜️script.ts verify time-travel --activated --scenario …/🧪️tests/🖐️5d-lifecycle/🟦️.ts --renderer react --locales en,de` | `🧪️tests/🖐️5d-lifecycle/🟦️.ts`, `🔣️.json` fixture |
| `@semio-tech/puzzle-plugin` | `🌎️hub/🧩️compositions/🧩️puzzle/📦️packages/🦀️rust` (no `root` field) | Rust/Cargo plus WASM. Expensive | `wasm` | `repo:script`, `repo ./📜️script.ts wasm` (`buildRepositoryWasmWebV1`) | None (build) |
| `@semio-tech/puzzle-plugin` | same | Rust/Cargo (`semio-hub-puzzle`, `--lib`). Expensive | `test` | `repo:script`, `repo ./📜️script.ts test` (`runRepositoryCargoTests`) | Rust unit tests |
| `@semio-tech/puzzle-plugin` | same | TS wrapper over Rust tests, wiring not read. Unknown | `fixtures-lint` | `repo:script`, `repo ./📜️script.ts fixtures lint` (`FixturesScript`) | `🧪️tests/🧫️fixtures/**` |
| `@semio-tech/puzzle-plugin` | same | TS wrapper, wiring not read. Unknown | `canonical-architecture` | `repo:script`, `repo ./📜️script.ts canonical-architecture` (`CanonicalArchitectureScript`) | Architecture checks |
| `@semio-tech/puzzle-plugin` | same | Guest IO, wiring not read. Likely Rust. Expensive | `test-guest-io` | `repo:script`, `repo ./📜️script.ts test-guest-io` (`GuestIoScript`) | `🧪️tests/🧩️guest-io/🟦️.ts`, `🦀️.rs` files, `🧩️guest-io` fixtures |
| `@semio-tech/puzzle-5d-rs` | `🗿️artifacts/🖐️5d/📦️packages/🦀️rust` | Rust/Cargo. Expensive (hours) | `build`, `check`, `test`, `test-oracles`, `test-snapshot-sqlite`, `test-snapshot-sqlite-native`, `test-snapshot-sqlite-source`, `verify-snapshot-sqlite-source`, `graph-generate`, `graph-wire-check`, `preview-generated`, `verify-optional-fields`, `verify-inline-capacity`, `verify-catalog-fields`, `verify-edit-acceptance`, `verify-import-acceptance`, `verify-original-work-construction` | `repo:script`, `repo ./📜️script.ts <target>` (`runArtifactRustPackageMain`) | Rust tests, plus `test-oracles` (Python via `uv run --locked python -I`, see below), plus SQLite snapshot tests `🗿️…/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts`. Ref: `🖐️mutate-puzzle-5d-1`, `🧪️selection-time-travel` |
| `@semio-tech/puzzle-2d-rs` | `🗿️artifacts/◻️2d/📦️packages/🦀️rust` | Rust/Cargo. Expensive | `build`, `check`, `test`, `test-oracles`, `test-snapshot-sqlite*`, `verify-snapshot-sqlite-source`, `graph-generate`, `graph-wire-check`, `preview-generated`, `test-presence-source`, `test-presence-native`, `test-browser-time-travel` | `repo:script` | Rust tests, Python oracles, SQLite snapshot, browser time-travel `🧪️tests/⏪️time-travel/🟦️.ts` (react, en,de) |
| `@semio-tech/puzzle-3d-rs` | `🗿️artifacts/🧊️3d/📦️packages/🦀️rust` | Rust/Cargo. Expensive | `build`, `check`, `test`, `test-oracles`, `test-snapshot-sqlite*`, `verify-*`, `preview-generated`, `graph-*`, `verify-runtime-lifecycle`, `test-browser-lifecycle`, `test-browser-wgpu-clipboard` | `repo:script` | Rust tests, Python oracles, `🧊️3d-lifecycle/🟦️.ts`, `🧊️3d-wgpu-clipboard/🟦️.ts` (browser) |
| `@semio-tech/puzzle-3d-rs-compute-ownership` | `🗿️artifacts/🧊️3d/🏛️ownership/🧮️compute` | TS wrapper (`test` runs a script, which presumably runs cargo or bun, not verified). Unknown to moderate | `test` | `repo:script`, `repo ./📜️script.ts test` | `🧪️tests/` in the compute folder |

## Python oracles (language-agnostic, run by each `test-oracles` target)

Run with `uv run --locked --no-sync python -I <oracle>`. Cheap, but each Rust project's `test-oracles` goes through its Rust package router, which may compile first (not verified).

- `🗿️artifacts/◻️2d/…/✏️editor/🧪️tests/🧪️board-tools/🐍️.py`
- `🗿️artifacts/◻️2d/…/✏️editor/🧪️tests/🧪️history-edit-runtime/🐍️.py`
- `🗿️artifacts/◻️2d/…/✏️editor/🧪️tests/🧪️select-tool-history/🐍️.py`
- `🗿️artifacts/◻️2d/…/✏️editor/🧪️tests/🔬️unit/📤️original-emission/🐍️oracle.py`
- `🗿️artifacts/◻️2d/…/🧪️tests/◻️mutate-puzzle-2d-1/🐍️.py` (+ `🥒️.feature`)
- `🗿️artifacts/◻️2d/…/🧪️tests/🕸️third-party-puzzle-2d-1/🐍️.py` (+ `🥒️.feature`)
- `🗿️artifacts/🧊️3d/…/🧪️tests/🧊️mutate-puzzle-3d-1/🐍️.py` (+ `🥒️.feature`)
- `🗿️artifacts/🧊️3d/…/🧪️tests/🧪️selection-time-travel/🐍️.py`
- `🗿️artifacts/🖐️5d/…/🧪️tests/🖐️mutate-puzzle-5d-1/🐍️.py` (+ `🥒️.feature`)
- `🗿️artifacts/🖐️5d/…/🧪️tests/🧪️selection-time-travel/🐍️.py`

Note: `🧪️tests/🐍️oracles/🟦️.ts` is the runner, not an oracle.

## Test files under `✏️s/🔌️plugins/🧩️puzzle/🧪️tests` (TS, browser scenarios, and data)

- TS scenarios (run by browser `time-travel` verify targets, not vitest): `🧪️tests/⏪️time-travel/🟦️.ts` and subfolders `🌿️alternatives`, `🔂️reload-check`, `🛣️lanes`, `🕹️interaction`, `💾️persistence-journey`, `🎲️board`, `🌍️copy`, `🌄️drag-journey`, `🧮️gaps`; `🧊️3d-lifecycle/🟦️.ts`; `🖐️5d-lifecycle/🟦️.ts` (and `🧪️tests/🟦️.ts`); `🎚️config/🟦️.ts` (vitest config).
- Vitest-included TS tests: `🧬️mutation-schemas/🟦️.ts`, `📚️storybook-index/🧪️tests/🟦️.ts`, `🧪️transform-gesture/🟦️.ts`, `🚀️renderer-boot-variants/🟦️.ts`.
- Other TS: `🧪️compose5d-preparetopologymodel/🟦️.tsx`, `🔬️typescript-package-commands/🟦️.ts` (runner), `🐍️oracles/🟦️.ts` (runner), `🔬️interactivity-puzzle-fill-*`, `🔬️tool-job-puzzle-reserved-routes/🟦️.ts`, `🔬️typescript-package-commands`.
- Standalone `*.test.ts`: `🗿️artifacts/◻️2d/…/✏️editor/🧪️tests/🔬️clipboard/selection-ids.test.ts` (not in the vitest include set; may not run).
- Fixtures (`🔣️.json`): `⌨️story-keyboard`, `📚️storybook-index`, `🔏️publication-authority`, `🔺️diff-records`, `🛠️transform-gesture`, `🚀️renderer-boot-variants`, `🌐️world-session`, `📸️board-session`, `🗄️retained-jobs`, `📏️inline-import`, `🧊️3d-wgpu-clipboard`, `🧊️3d-lifecycle`, `🖐️5d-lifecycle`.
- Rust tests are excluded from this list (`🦀️.rs`).

## Cheapest commands (TS, Bun, Python; no Cargo)

1. `repo run @semio-tech/puzzle-js:test` (vitest, cheap)
2. `repo run @semio-tech/puzzle-js:publication-authority-audit` (fixture and source audit, cheap)
3. `repo run @semio-tech/hub-puzzle-retained-test:test-ownership` (Bun test, cheap)
4. `repo run @semio-tech/puzzle-5d-react:test` (vitest, cheap to moderate)

Not verified: `repo test-file <path>` as a generic form. None of these targets were executed, and no build tool was started.

## Open items

- `repo show project` timed out for all 8 projects (capacity queue), so graph-derived dependencies and cache state are missing.
- Hub `@semio-tech/puzzle-plugin` target wiring for `fixtures-lint`, `canonical-architecture`, `test-guest-io` and the `3d-rs-compute-ownership` `test` script was not read.
