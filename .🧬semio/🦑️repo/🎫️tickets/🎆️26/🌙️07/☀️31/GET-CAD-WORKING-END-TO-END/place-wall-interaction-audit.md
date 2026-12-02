# Place Wall Interaction Audit

- The Building interaction is `building.building.placeWall`, labeled `Wand platzieren` in German. Its asset declares `start` → `first_point`; two ground `pointer.down` events select point A and the opposite corner point B, respectively. The second pick assigns height 2.7 and enters final state `committed`. Pointer moves only update the transient cursor and preview; no third point or height drag is declared.
- The final state prompts `Wand platzieren: Zum Erstellen bestätigen`; submitting the engagement invokes the commit action `building.building.placeWallFrom2PointsAndHeight` with typology `building.building.wall`.
- `cad_window_engagement` publishes inactive choices with the interaction ID as both option ID and `engagementPossibleSelect` argument `possibleId`, with pane `building`. Active-session choices instead use transition event kinds. The search input submits `engagementSubmit` for its pane.
- The React search popup is portalled under `[data-slot="search-autocomplete"]`; its `CommandItem` receives the interaction ID as its value, and selection occurs on pointer-down. Locate the popup globally and select its option by accessible label or exposed value rather than nesting under the Building window. The popup closes when the possibles array changes, so wait for the refreshed set before opening it again.

Evidence: CAD `placeWall.json`, CAD editor `🎭️modes/✏️edit/🦀️.rs`, framework UI `🔍️WindowSearch/🟦️.tsx`, and renderer `🛣️route-and-chrome/🟦️.tsx`.
