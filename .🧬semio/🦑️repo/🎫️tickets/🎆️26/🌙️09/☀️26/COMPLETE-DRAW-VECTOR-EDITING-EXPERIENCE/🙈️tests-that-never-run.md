# 🙈️ Tests that no config or target runs

Read-only audit, 24 December 2026, 17:27. Upper limits: owner scripts (`📜️script.ts`), `test-*-contract` scripts and the discovery of `repo test` were NOT read, so some of these files may run after all.

| Area | Test-like files | Not reached by any config read |
|---|---|---|
| Renderer engine (`🧑‍🎨engine`) | 834 | up to 302 |
| UI (`🔨️modules/🖱️ui`) | 370 | up to 211 |
| App channel | 3 | 3 |
| Store, TypeScript | 206 | up to 203 (many are `bun:test`) |
| Draw plugin | 4 TypeScript + 305 Rust | 4 + 81 (49 handled by pending lists, 32 remain) |

Draw's Rust numbers come from a module walk from every Cargo root (24 December, before build 3 was applied); the 36 first written here was wrong.

## How tests are chosen
- Engine: hand-written list, `🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts` lines 36 to 378. The default level runs only `quickTestSuite` (line 414); the hand list runs at `SEMIO_TEST_LEVEL=long`.
- `🧩️component/🟦️.tsx` files of the renderer are covered by a glob in `🛍️products/💻️os/🧪️tests/🧩️dom-components/🎚️config/🟦️.ts` line 20.
- UI: hand list in its react config, lines 26 to 124.
- Draw: explicit paths in `📦️packages/🟦️typescript/📜️script.ts` lines 64 to 163.

## Outdated, import names that no longer exist
- `🧪️tests/⌨️keyboard-claim/🟦️.ts` (certain)
- `📋️clipboard-activation/🧪️tests/shortcut-owner/🟦️.test.ts` (by name comparison)
- `🧪️tests/💾️media-export-and-natural-files/original-media-source.test.ts` (by name comparison)

## Listed, but the file does not exist
- Engine config lines 69, 332, 347, 377; UI config: four entries (`WindowChrome` three, `LayeredOverview` one).

## Clean solution, after the release
The finder exists: `🦑️repo/…/🏗️build/🧭️test-registration/🐍️.py` with its twin `🟦️.ts`, the list `🧪️tests/orphans.json` and a law. Run it and heed it; do not write another one. Its Python side found 82 draw orphans where `orphans.json` names 19, so the law should fail now. **Not confirmed**: the law never got memory to start and was ended; no blocker is filed until it has run. Besides that: every listed file must exist, and a target that could not start never counts as passed.
