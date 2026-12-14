# Tree Accessible Names

Interpreter tree projection now carries the required UiNodeRecord accessibility label into shared TreeDataItem. Tree data views and item props propagate it to the property, group, leaf, and sortable row shells; an absent label leaves the visible text as the accessible name. The generated UiNodeRecord contract requires a non-null AccessibilitySpec, and existing Interpreter input views follow the same direct access.

The existing Interpreter accessible-label corpus covers authored names and visible fallback. The shared Tree component test now also covers sortable group and leaf labels and fallback.

Changed owners: Interpreter node-tree; Tree data, props, data views, item, sortable-item and component test.

Bun Transpiler syntax verification passed all seven edited TypeScript/TSX files using repo light run 20261212T135443879Z-41279-gwo61t. This is syntax verification only; the parent owns the managed Interpreter suite rerun. The Tree component test has not yet been executed.

The managed rerun failed against a stale captured Tree view lacking the data-view ariaLabel handoff; the live Tree view has it. The renderer Vitest configuration resolves its UI alias relative to its own checkout root. `repo test-file --help` exposes no fresh-capture switch; `repo stage test` explicitly uses a warm overlay. Run the owning test-file command from the live checkout and verify its actual source root. No additional Tree edit was warranted.
