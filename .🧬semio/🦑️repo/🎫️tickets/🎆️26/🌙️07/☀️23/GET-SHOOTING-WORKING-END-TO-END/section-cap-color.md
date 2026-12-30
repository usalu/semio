# Authored section cap RGB

The World3d section cap accepts optional `color` as exactly `#RRGGBB`, taking precedence over its tone. The schema and shared valid/invalid vectors cover two distinct colors, case preservation, shorthand, invalid digits, alpha, named colors and null. The existing AJV schema harness is the independent validation oracle; the TypeScript test also compares the valid hex colors with three.js. Rust fixture tests exercise both serde and the lane codec.

Shooting validates both `#RGB` and `#RRGGBB`. Its common section helper expands shorthand, and editor and viewer scene adapters pass the result to World3d. Both hosts select the authored RGB before the existing tone; the native host converts bytes to normalized channels. Existing neutral fallback and hatch behavior remain unchanged.

Targeted repository test invocation was submitted but is waiting for host capacity. Native compilation, test execution, actual browser and native rendered pixels, and visual cross-host color equivalence are unverified. The host currently has insufficient memory for a small repo-managed node invocation; a capacity blocker was reported.

## Browser material and pixel follow-up

The shared TypeScript contract and three.js suite passed through the light Bun lane: 12 tests, 266 assertions. A new light Bun test at `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🪟️surface-look/cap-pixel.test.ts` passed in Chromium with WebGL: one test and four assertions. It bundles the production `📏️modelling/🟦️.tsx` component, renders a clipped box and stencil cap with two authored colors, and reads the center framebuffer pixel. This verifies distinct red-dominant and blue-dominant output, not byte-exact native equivalence.

The renderer-free React host fixture also now checks the color sent through `🌍️scene-lanes/🟦️.ts` into the cap material. The real-fiber fixture checks the unlit stencil material with three.js as the color oracle. Both complete Vitest suites passed after their renderer-free WebGL availability seam was fixed: 77 tests across two files. No native GPU pixels were compared. The default neutral browser cap remains theme-mixed while native resolves neutral to foreground; hatch is not drawn by either solid-cap path.

The native World3d scene-pass fixture now checks both authored colors before the theme tone and requires the stencil cap pass. Its exact test is queued in `20261230T080123072Z-98168-po9m2i`. Native rendered pixels remain unverified.
