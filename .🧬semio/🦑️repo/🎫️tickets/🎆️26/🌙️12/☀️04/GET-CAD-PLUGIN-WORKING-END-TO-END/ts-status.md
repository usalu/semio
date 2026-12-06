# CAD TypeScript status (2026-12-04)

## Commands
The fleet path was unavailable (`repo test-file --remote-only`: no-idle-machine; `repo typecheck` and `repo run` starved by memory capacity), so native fallbacks were used. Runner configs live in this folder.
- Typecheck: `NODE_OPTIONS=--max-old-space-size=3072 node_modules/.bin/tsc -p <ticket>/tsconfig.cad.json` (all `.ts/.tsx` of the CAD plugin and `spatial-kernel`).
- vitest files: `node_modules/.bin/vitest run --config <ticket>/vitest.cad.config.ts <files>` (`includeSource` covers the in-source `import.meta.vitest` registries).
- bun:test files (13): `bun test ./<files>` (bun binary under `.cache/b/t/m/bun/*/bun`).
- Extension suites: `vitest run --config <ext>/🧪️tests/🎚️config/🟦️.ts` (4).

## Before
- tsc: 14 errors in CAD/spatial-kernel (15 total, 1 unrelated in a framework file).
- Tests: 2 failing in the core-interactions registries suite, 1 failing bun test (sqlite snapshot).

## After
- tsc: 0 errors in CAD/spatial-kernel. The only remaining line is a framework file (`🏗️build/📸️snapshot/🧊️frozen/📋️used/🟦️.ts`, TS2307 into `🤝️shared-worktree/🔁️replica/🚒️edit-health`), pulled in transitively, not CAD.
- vitest: 10 in-source suites (506 tests), 4 plain files (25 tests), 4 extension suites (7 tests), linked-editing bun test (9): all pass.
- bun:test: 13 files, 95 tests pass.

## Fixes
- `spatial-kernel/⚙️engine/📐️geometry/🔗️linked-edit/🟦️.ts`: `transferPrimitives` renamed ids as plain strings against branded refs; `rename` is now generic over the id type and the record copies are typed spreads (no casts).
- `cad/.../🧪️tests/🔗️linked-editing/🟦️.test.ts`: typed fixture reads (hash string, positions record, warning code).
- `spatial-kernel/.../🌊️session/🧪️tests/⏱️tessellation/🟦️.ts` and `📋️bindings/🟦️.ts`: tuple/branded typing at the assertions.
- `cad/.../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts`: the intrinsic geometry policy expectation now includes `translation` and `translatedBounds`, which the authoritative fixture `🧫️fixtures/🔣️.json` (and the Rust test) already declare.
- `cad/.../🗿️artifact/🧪️tests/.../🗂️registries/📜️docs/🟦️.ts`: stays strict (actions and interactions both required); the assertion message now names the typology.
- Measure family done properly (schema-first): new action spec `measure.vertexDistance` (`📏️vertexDistance.json`), new interaction spec `measure.volume` (`🧴️volume.json`, key `n`), typologies `measure.distance` / `measure.volume` list them; Rust `Quantity::Volume` + `measures::solid_volume` + `measure.solidVolume` commit dispatch + HUD label; TS `measure.solidVolume` now syncs the kernel first (it returned 0); `buildVolumeInteractionSpec` + e2e case + action unit test; oracle `🐍️.py` gained two `measure.volume` cases (box 36, cylinder pi*r^2*h) and the fixture was regenerated; interaction counts 60 -> 61 (unique-keys oracle, Rust catalog test and docs).

## Final TS results (re-run after the measure work and the other agent's typology assets)
- tsc: 0 errors (also the former framework line is gone).
- vitest: 14 files / 535 tests (in-source suites incl. the strict registry test and e2e `measure.volume`), 4 extension suites (7 tests): pass.
- bun:test: 14 files / 104 tests: pass.
- Oracle `🐍️.py --check` of the interaction-commit fixture: clean.

## Remaining
- Rust: `repo test-file` of `🧾️commits/🦀️.rs` was not completed from here (first run aborted with "source identity changed before admission", second run killed on the coordinator's request). The new Rust code (`measures::solid_volume`, `Quantity::Volume`, dispatch, kit HUD label, catalog count 61) and the two volume fixture cases are unverified by cargo; the Rust agent owns the consolidated cargo run.
- `repo typecheck/test-file/run` for TS were unavailable (no idle fleet worker); native tsc/vitest/bun were used as documented above.
