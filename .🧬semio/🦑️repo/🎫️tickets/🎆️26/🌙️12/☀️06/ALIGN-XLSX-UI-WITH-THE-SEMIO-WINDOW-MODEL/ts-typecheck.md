# 🧪 TypeScript Typecheck: Tool Shortcuts

## Scope

- `🧱️elements/🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts` (`resolveToolShortcutIdV1`, `toolShortcutBlockedByFocus`)
- `🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx` (`handleAppKeydown`)
- `🧱️elements/🏛️ShellHost/🧪️tests/🧫️fixtures/🛠️tool-shortcuts/🔣️.json` (valid JSON, parsed OK)
- `🧪️tests/🛠️tool-shortcuts/🟦️.ts` (consumer of the fixture)

All paths are relative to `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/`.

## 1. Full project typecheck (not feasible)

```
node_modules/.bin/tsc --noEmit -p 🧰️framework/🛍️products/💻️os/tsconfig.json --incremental false
```

- Result: JavaScript heap out of memory (exit 134) at the default ~4 GiB heap.
- Retried with `node --max-old-space-size=5120`: still OOM (exit 134). Host has 16 GiB, so the heap was capped to stay within the memory guard.
- Because of this, the error count for the whole project is unknown.

## 2. Scoped typecheck (done)

Scoped config at `🗑️generated/ts/tsconfig.scoped.json` (since deleted), extending the os tsconfig, with `include` set to the three TS files above. Transitive imports are still checked.

```
node_modules/.bin/tsc --noEmit -p <generated>/tsconfig.scoped.json
```

- Result: 1 error (exit 2).
- Error: `🧱️elements/🗣️Interpreter/🟦️.tsx(100,239)`: TS2322, a `surfaceId/utilityId/read/readTool` object literal not assignable to the `Readonly<{... read?: ...; readTool?: ...}>` type. It is in a file outside the requested scope, so it was NOT fixed.
- No errors in `keyboard-chords/🟦️.ts`, `document-transfer-ref/🟦️.tsx`, or the tool-shortcuts test file.

## 3. Tests (done)

Vitest 4.1.12 with a scoped config (jsdom environment, include `🟦️.ts` in the tool-shortcuts test folder). The `repo` CLI was not used.

```
node_modules/.bin/vitest run --config <generated>/vitest.tool-shortcuts.config.mjs
```

- Result: 31 of 31 passed (fixture-driven focus/mode/modifier cases plus the chord oracle).
- Bun was not used. The test imports `vitest` and needs jsdom, so vitest is the matching runner.

## Fixes

- None needed in the three target files. No `file:line` edits were made.

## Open items

- Full-project typecheck remains unverified due to OOM. The 1 error in `Interpreter/🟦️.tsx:100` should be handled by its owner.

## Follow-up fix (2026-12-08 03:10)

- `🧱️elements/🗣️Interpreter/🟦️.tsx:17,83`: `readWindowUtility` and `readTool` props now use `ActiveInputReadV1<string | null>` (the context's contract), removing TS2322 at line 100.
- `🖱️ui/🎯️targets/⚛️react/🖌️render/🟦️.ts`: `UiTestRenderResult` gains `queryByRole` (the navigator test used it without it existing).
- `🖌️Paint2dHost/🧪️tests/🧭️navigator-camera/🟦️.tsx`: full `ActiveInputReadV1` reads (`revision`, `pending`), a void `onAction` callback, and the missing `ResizeObserver` stub in the viewer test.
- Scoped `tsc --noEmit` over the interpreter and that test: no errors in these files. `vitest run` of the navigator-camera suite: `Tests 10 passed (10)` (before: 1 failed, `ResizeObserver is not defined`).
