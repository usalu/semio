# Canvas Pick Menu Keyboard Regression Scope

The existing owned test is `🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/📋️canvas-pick/🧪️tests/🔬️unit/🟦️.test.tsx`. Although the UI React package's explicit Vitest `include` omits it, `repo test-file` routes it to the framework DOM component suite, whose `**/*.test.tsx` include covers it. The read-only dry run `20261213T065550831Z-38277-tajhr2` resolved `vitest`, jsdom, `🧰️framework/📦️packages/🟦️typescript` root and `🧰️framework/🧪️tests/🧩️dom-components/🎚️config/🟦️.ts` config. The supported focused commands are:

```sh
repo test-file --dry-run -- '🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/📋️canvas-pick/🧪️tests/🔬️unit/🟦️.test.tsx'
repo test-file -- '🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/📋️canvas-pick/🧪️tests/🔬️unit/🟦️.test.tsx'
```

A live test-file invocation was cancelled while waiting after roughly one minute; the dry route is verified, an executed pass is not.

The current `CanvasPickMenu` rows are native `button type=button role=menuitem`, but only `onPointerDown` invokes `onPick`. A DOM component regression can render a request with two neutral target IDs and invoke the chosen row via its standard click activation (a detail-zero click represents keyboard or assistive technology activation); require exactly one callback carrying the selected target. A separate pointer sequence must also produce exactly one callback and preserve the original target/request, guarding against double dispatch if `click` is added. Test Escape dismissal and selection of the second row, with the menu mounted in a portal. A browser-level keyboard test should tab to a row and press Enter and Space, each in a fresh menu, because jsdom key events alone do not implement browser native button activation. Assert that the selected target is correct and callback count is one. Preserve pointer-down propagation protection and prevent click-through to the canvas. These tests are domain-neutral and should use the existing test owner and shared fixture conventions.

## Executed result

The DOM suite was invoked through the repository's existing Vitest runner and framework DOM configuration. It reproduced the missing keyboard callback (20261213T065815539Z-39985-it8f83). Native detail-zero button activation now selects once, with pointer activation still firing once. All 11 canvas-pick tests passed in 20261213T065835290Z-40344-eg4gao, and the focused TypeScript check reported zero diagnostics. Chromium run 20261213T065930332Z-40921-iax40g used real Enter for the upper layer and real Space for the target of a Shift pick. Rendering and exact selected IDs confirmed both.
