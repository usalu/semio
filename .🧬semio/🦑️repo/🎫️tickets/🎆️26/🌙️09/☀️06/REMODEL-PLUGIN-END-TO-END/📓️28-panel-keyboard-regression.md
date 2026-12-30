# Panel keyboard regression

The shared Panel called its keyboard-opening hook without the required panel ref and assigned its void result as a JSX keyboard handler. The real hook registers its own Escape surface. It now receives the existing panel root ref, and the invalid handler is removed.

The existing neutral keyboard and pointer fixture was missing and was restored. The component test waits for the hook’s animation frame and supplies a focusable body control; it verifies both chrome-hosted and panel-hosted focus and Escape restoration. Before the fix, keyboard opening threw when reading the absent ref. Afterward the focused Panel and PanelTabBar Vitest run passed 22/22. This is a jsdom component test; no product browser or broad strict build was run.
