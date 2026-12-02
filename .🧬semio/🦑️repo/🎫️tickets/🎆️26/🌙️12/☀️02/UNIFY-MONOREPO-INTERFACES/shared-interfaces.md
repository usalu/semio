# Shared controls and OS interfaces

Long form labels wrap inside their allotted column. Native form controls use the active semio accent and appearance. Selected text uses the matching accent foreground.

The navigation and footer bands keep centered controls together. When the measured controls exceed the available width, the band scrolls and every control remains reachable. Shared buttons render an identical explicit caption and inferred label once. Modals and popovers constrain oversized content and scroll it locally. Dialog actions wrap, and a localized description identical to the title is omitted.

The OS spaces screen shows presence in one member roster. Archive controls have an icon, a tooltip and a space-specific accessible name. Sign-in keeps actionable fields and account, local-only, error and progress feedback. Plain approval summaries appear once in the React and WGPU representations.

## Verification

The Playwright harness mounts the real shared React components with the shared Tailwind stylesheet and loads the repository’s Anta font asset. It checks accessible button names, pointer access to every navigation action, document overflow, modal bounds, the last modal action, popover bounds, the last popover option, wrapping of a German compound field label, plus native checkbox accent, text selection and browser scheme in both custom themes. Chromium, Firefox 157 and WebKit 27.2 all passed at 320 × 568, 568 × 256, 768 × 1024 and 1440 × 900. A second 320 × 568 run in right-to-left flow exposed a one-pixel border overlay overhang. The corrected overlay anchoring passed the same checks.

The English and German UIDialog regressions, navbar geometry cases, OS sign-in, member roster, and React approval cases passed their focused suites. The TypeScript compiler reported zero syntactic or semantic diagnostics across all ten changed production sources using the repository compiler options. The standard typecheck was stopped after its generator waited twenty minutes for the graph service. The shared-border compositor suite passed all 55 checks. Its mobile-panel test now follows the existing WindowChrome border owner. The Dialog component suite passed all 11 checks. The native approval fixture supplies the same expected lines to both implementations.

The three browser engines passed five cases each. WebKit exercised touch taps with a mobile viewport and 2× device scale in its compact cases. Firefox used isolated Mozilla app-data and cache directories because its default local profile registry was read-only. Physical hardware and every host composition were outside the browser sample.

Native WGPU approval actions flow into one, two or three columns with available width. Partially visible approval rows render and clip to the list. Wheel input over a decision scrolls the owning list, and offscreen action targets do not intercept clicks. A compiled Rust check executed the production layout functions and rectangle intersection at three spacing densities, three row widths, four viewports and all nine actions of a three-request queue. The compiler parsed all six changed native Rust source and test files. The Anta canvas measurement put the longest English or German button label at 136.8 px at the theme’s 12 px small text size. The layout reserves 144 px for that text plus the active density’s horizontal padding. The full native package build was stopped after more than 40 minutes compiling its dependency graph against the earlier workspace snapshot. The shell integration test was added but has not run in the full native shell.

## Files

- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔝️Navbar/🟦️.tsx`
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/💬️Dialog/🟦️.tsx`
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/📨️UIDialog/🟦️.tsx`
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/📨️UIDialog/🧪️tests/🧩️component/🟦️.tsx`
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/📨️UIDialog/🧪️tests/🧫️fixtures/♿️modal/🔣️.json`
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🗂️WindowChrome/shared-border.ts`
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🗨️Popover/🟦️.tsx`
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔳️ButtonGroup/🟦️.tsx`
- `🧰️framework/🔨️modules/🖱️ui/🧪️tests/🔝️navbar-centered-band/🟦️.ts`
- `🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/🔝️navbar-centered-band/🔣️.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔐️HubSignIn/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏘️SpaceBrowser/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏘️SpaceBrowser/🧪️tests/🧩️component/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🤖️AgentApprovals/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🤖️AgentApprovals/🎯️targets/🧊️wgpu/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🤖️AgentApprovals/🧪️tests/🧫️fixtures/🛡️summary/🔣️.json`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️02/UNIFY-MONOREPO-INTERFACES/shared-border.vitest.mts`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️02/UNIFY-MONOREPO-INTERFACES/shared-preview.tsx`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️02/UNIFY-MONOREPO-INTERFACES/shared-browser.mjs`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️02/UNIFY-MONOREPO-INTERFACES/shared-interfaces.md`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️02/UNIFY-MONOREPO-INTERFACES/shared-viewports.json`
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🗂️WindowChrome/shared-border.test.ts`
- `🧰️framework/🔨️modules/🖱️ui/🎨️styling/🖌️ui/🎨️.css`
- `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪢️SharedBorderRow/🟦️.tsx`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️02/UNIFY-MONOREPO-INTERFACES/shared-types.mjs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🤖️AgentApprovals/🧪️tests/🔬️wgpu-unit/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🗨️view-overlays/💬️chrome-dialog-and-tooltips/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🗨️view-overlays/🗨️chrome-overlays-and-tour/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🕹️input/🖱️pointer-input/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-agent-overlays/🦀️.rs`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️02/UNIFY-MONOREPO-INTERFACES/shared-native-geometry.py`
