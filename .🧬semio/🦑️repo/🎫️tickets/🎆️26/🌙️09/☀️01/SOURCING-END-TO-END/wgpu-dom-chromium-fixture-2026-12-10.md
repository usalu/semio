# WGPU DOM Chromium Keyboard Fixture

The existing keyboard scope suite declares `@vitest-environment jsdom`, so its 48 passing cases do not establish Chromium focus behavior.

The ticket-only `wgpu-dom-chromium-fixture.cjs` transpiles the current production TypeScript accessibility mirror and input-wire modules in memory and executes them in headless Playwright Chromium with a stub accessibility projection and transport. A real Chromium Tab from the canvas reached the projected Grid. ArrowRight, Space and Tab each produced the expected keydown and keyup through the real keyboard wiring and retained Grid focus. Typing `abc` into a projected textbox remained native, emitted the accessibility-value update, and did not enter the raw keyboard route. No browser page errors were observed.

Run from repository root:

```sh
repo tools exec --light node -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/wgpu-dom-chromium-fixture.cjs'
```

Result: PASS on 2026-12-10. This fixture uses stubbed native projection and transport; it does not demonstrate native WGPU focus state, selection, rendering, or full application integration.

The fixture now reproduces the clipped accessibility mirror’s pointer-hit failure. Real Chromium Enter on a mirrored action button produced exactly one generation- and node-bound accessibility activation. The managed WGPU smoke uses that route to seed curated rows before its separately physical Grid checks.
