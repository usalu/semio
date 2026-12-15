# Window UI heads

Completed the half-landed refactor behind the `windowUiHeadsV1` / `publishWindowBodiesV1` "No matching export" errors.

## Design
- `WindowUiHeadV1 = { store: UiDocumentStore; activity?: BuiltNode["activity"] }` (Shell/state-shapes). `WindowUiState.windowUiByWindowId` is now `Record<string, WindowUiHeadV1>`.
- `publishWindowBodiesV1(cache, bodies)` (ShellHost/built-node-stores): loads each body into `window:<id>`; an `undefined` body keeps the store, or starts on the pending node; a structurally equal body is skipped (no revision bump, no re-render).
- `windowUiHeadsV1(cache, current, entries)`: heads in entry order, store from the cache, activity from the held node; returns `current` itself when nothing changed, otherwise a new record that reuses unchanged heads.
- `SET_WINDOW_UI_BY_WINDOW_ID` already accepted an `Updatable` and the reducer already used `resolveUpdatable`; no change needed there.
- `sameUiStructure` in UiDocumentStore is now exported for the equality check.

## Consumers
- `mode-windows`: reads `head.store` (falling back to the pending node only when no head exists) and `head.activity`.
- `contributions-refresh`: already dispatching the updater form.
- `tests/window-fault`: the two source-regex assertions now match the new shapes.
- `window-bodies.test.tsx` was in no vitest include list; added to `engineTestSuites` in `targets/react/tests/config`.

## Verification
- window-bodies (2), window-fault (14), shell-store-reducer (42): pass via `repo test-file`.
- Dev server (HMR off): contributions-refresh, built-node-stores, mode-windows and UiDocumentStore all return 200 text/javascript; `playground.log` still holds only the two stale pre-change errors.
- `repo typecheck` could not run: it queued behind the running `dev playground bim` on the capacity gate for over 1.5 h and was abandoned.
