# Editor chrome and input checks

## Shared controls

The [drag controller](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/👻️PanelGhost/🟦️.tsx) tracks the pointer that started the gesture. Moves and releases from other pointers cannot steal it. Ending a drag before paint leaves no visible flash. An explicit interaction takes ownership immediately, including when a release frame is pending. The [nine event sequences](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/👻️PanelGhost/pointer-sessions.json) exercise those boundaries with React and Testing Library. Eight of the eleven drag tests failed before the change.

The shell checks now measure available space separately from preferred pane width, verify scroll containment below Actions and check border ownership at ribbon edges. The tests wait for dimming to paint and use the actual menu viewport allowance.

The [icon stylesheet](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎨️styling/🖌️ui/🎨️.css) covers the 79 previously unassigned catalog entries. Each returns to its resting pose. [Chromium](icon-feedback-browser.cjs) checked the installed animation name and reduced-motion suppression for every addition. This test checks CSS behavior, not a visual review of each animation.

## Folded panels

The [panel focus hook](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖼️Panel/⌨️keyboard-open/🟦️.ts) now restores the tab within the originating shell and anchor after React replaces a folded trigger. An empty panel offers a programmatically focusable scroll area. Search and interactive controls retain priority. The two host variants use the same [activation fixture](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖼️Panel/🧪️tests/🧩️component/open.json). The integration checks first failed for keyboard opening in both hosts. The focused run passed 18 tests across four files. An unclaimed keyboard request expires at the end of the opening task and cannot focus a different tab at the same anchor. The [real browser check](panel-focus-browser.cjs) exercised the hook with two roots, duplicate tab identifiers, Enter, Space, Escape and pointer activation.

## Coverage

The [package test configuration](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts) drops four obsolete paths and includes 35 additional Vitest entries. The earlier discovery run passed 2,915 assertions but could not load three files. File reads now resolve relative to the source directory in jsdom, the folded panel reuses its existing input cases, and the drawing union test has a [bounds fixture](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎬️scene/🌐️world3d/✏️drawing-plane/🧪️tests/bounds.json) distinct from the drawing-plane protocol. Three.js Box3 independently verified four cases including empty bounds and mixed negative coordinates.

The [aggregate run](vitest-ui-aggregate.config.ts) passed 592 tests including drag ownership. [TypeScript](editor-chrome-types.cjs) reported zero diagnostics in 16 selected sources from a 3,223-file program. These counts overlap the package run.

See also [wrapped controls, menu focus and table layout](wrapped-control-ownership.md).

## Package verification

The [package runner](react-suite.cjs) passed **2,955 tests in 185 files** using the package configuration with two workers. Its initial run exposed a pending keyboard request reaching another tab, plus an obsolete ShellSearch assertion about the wrapper height. The updated assertion covers the actual input height, minimum close-button clearance and logical end padding. The browser check passed again after supplying the same tab identifier as the real host. The suite still reports multiple Three.js instances. These checks cover React, not every implementation.

Native Cargo runs remain in progress. One was compiling, one had been waiting for the artifact lock, and six reported insufficient memory at the latest check. No pending result is counted as a pass. The native output directory remains in use.
