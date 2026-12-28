# Block editor layout and action ownership

## Evidence from the current editor

The [block editor](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧩️BlockListHost/🟦️.tsx) already used a shared frame and a foldable, independently scrolling palette. The older product audit described an earlier version. Chromium reproduced a different problem. Each row action was nested inside its own one-button group, bypassing the direct-cell sizing rules. The desktop action measured 22.390625 CSS pixels wide. At 390 and 1024 pixels the step list could scroll one pixel horizontally even though its children’s outer rectangles fit.

The action buttons now participate directly in the row. The [theme](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧵️styles/🎨️.css) keeps desktop targets at least 32 pixels wide and lets coarse pointers and touch layouts use the shared touch minimum. During verification the initial desktop rule took precedence on touch screens, leaving some targets at 32 pixels. Lowering its specificity restored the 44 pixel minimum.

## Input and ownership

The [palette](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧩️BlockListHost/🗃️palette/🟦️.tsx) previously inserted a block for each modified Enter or Space and again for a generated click. It now shares [activation checks](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🔨️modules/👂️dom-event-binding/🟦️.ts) with menu rows and the shell. Holding a choice through a selection change also reproduced delivery to the wrong step for both Enter and click. The choice identifies its step and block kind so the queue can reject a changed destination. With an unchanged target, it delivers once.

## Verification

- [35 block editor tests](vitest-block-viewport.config.ts) passed across three files. The [Chromium test](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🧩️block-list-presentation/viewport.test.tsx) used server-rendered production markup and compiled theme styles for six sizes from 160 × 240 through 1024 × 600, each with desktop, coarse pointer and tablet inputs. The measured list-to-palette gap was zero. Neither region nor the host overflowed horizontally. Focusing the final palette entry left the list scroll position unchanged.
- The [component checks](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🧩️block-list-presentation/🟦️.tsx) cover folding and reopening named groups, shortcuts, translated controls and delivery through the shell queue using the [shared cases](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🧩️block-list-presentation/viewport.json). These interactions ran in jsdom. The Chromium geometry test did not hydrate the application.
- Context menu tests passed 43 checks, delayed input tests passed 62 and the wider renderer suite passed 979. The suites may overlap. Some runs logged React act or duplicate Three.js warnings and simulated dropped effects. [TypeScript](block-viewport-types.cjs) reported zero errors for eight selected sources.
- The three native jobs remained live in the host memory queue. This pass does not establish native or full platform parity.
