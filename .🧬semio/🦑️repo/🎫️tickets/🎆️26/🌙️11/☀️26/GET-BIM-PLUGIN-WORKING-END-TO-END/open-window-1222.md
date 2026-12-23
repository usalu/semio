# OpenWindow in the React shell (host-surfaces)

## Finding (checked in code)

- Declared: Rust `Effect::OpenWindow { req, kind, params: DslValue }` (`🎠️kernel/🦀️.rs`), WIT `open-window-effect` (`📜️effects.wit`), TS `openWindow { req, kind, params: unknown }` (`🎠️kernel/⚡️effect/🟦️.ts`).
- React: the wire decoder produced the effect, but `⚡️host-effects/🟦️.ts` had no arm for it, so it was dropped silently.
- wgpu: also dropped (`⚙️settings-and-dock-persistence`, catch-all `effect dropped tag=...`).
- The contract already carries an initial window config: `params` is free-form. No contract or WIT change.

## `params` (schema `ShellHost/⚡️host-effects/🪟️open-window-effect/🔣️.schema.json`)

`null`, or `{ action?, args?, fallbackWindowKindId? }`. The host dispatches `action` to the window with `args` plus `windowId` and `windowKindId`. BIM: `{"action":"setView","args":{"field":"view","value":"<view id>"}}`.

## React behaviour (live)

- An open window of the kind is raised (the focused one, else the first), including one the person opened by hand. Otherwise the kind opens as a split at the right of the current layout; nothing else moves or is reseeded.
- Keyboard focus moves into the window; the result is announced in the interface language (same notices as `focusWindow`).
- A newly opened window is noted as `shell.windowSplit`, like one opened by hand, and closes like one.
- A kind the app does not declare, or the device layout lacks without a stand-in, is refused with a warning.
- Two requests in one batch open one window.

Files under `📺️renderer/🧑‍🎨engine`: new `ShellHost/⚡️host-effects/🪟️open-window-effect/{🟦️.ts,🔣️.schema.json}`; `ShellHost/⚡️host-effects/🟦️.ts` (arm); `ShellHost/🖱️shell-actions/🧭️input-funnel/🎯️focus-window/🟦️.ts` (placing shared with `focusWindow` as `applyFocusWindowV1`); `ShellHost/🎯️focus-window/🟦️.ts` (params reader); test `ShellHost/🧪️tests/🪟️open-window/🟦️.test.ts` with fixture `🧪️tests/🧫️fixtures/🪟️open-window/🔣️.json`; `🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts` (test registered).

## Patch `open-window-1222.patch` (not applied)

One wgpu arm: queues `focusWindow`, then the seeding action. `git apply --check` passes. Not compiled, no test. Without it, wgpu drops `OpenWindow`, so markers (now sending it) open nothing there. Unlike React, wgpu dispatches the seed to the active window without `windowId`, does not journal the split, and with a stand-in kind still names the requested kind.

## Tests

- New test: 7/7 (vitest and `bun test`); params checked with Ajv.
- `🎯️focus-window-of-kind` under `bun test`: 21 pass, 1 fail (keyboard focus case, needs a DOM; that function is unchanged).
- Narrow `tsc` over the three touched modules: no errors in them (323 elsewhere with `types: []`). `repo typecheck` was cancelled before reaching the compiler.

## Not verified

No browser run. Spawned-program (`s` host) path has no test. Focus-after-refresh timing not observed. Undo of the window note behaves as for a hand-opened window but was not exercised.

## Open with others

- scene-cache: markers send `OpenWindow`; the outliner row still dispatches `setView` to an open window only.
- tools: `setView` addressed to a window of the wrong kind could emit the same effect.
