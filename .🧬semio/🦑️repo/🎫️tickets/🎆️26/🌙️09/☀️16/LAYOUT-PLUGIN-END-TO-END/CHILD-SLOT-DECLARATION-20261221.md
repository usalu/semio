# Layout child slot declaration

The obsolete Hub `PluginBuilder.child_slot` call was removed. Layout’s artifact declaration now obtains its child and link slot tables from the canonical `LayoutSnapshot` through `ArtifactDeclaration::composition`. The snapshot schema declares both `pages` and `backgroundDrawing` with kind `s.draw.drawing`, so the registered composition follows the same schema the runtime reads. A focused declaration test asserts both slots.

A light independent schema check passed. The declaration test was not compiled or run. `repo limits --strict` reports five separate stale codec dependency edges in the Layout workspace lock; this change adds no package dependency.
