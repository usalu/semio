# Tree header checkbox seam

Tree header action groups are shared-border cell owners, and action buttons are framed cells. A trailing checkbox was an unmarked label, so it was omitted from the shared-border owner even though it touched the button. Header checkboxes now declare their wrapper as a shared-border cell. Property checkboxes retain their existing placement and semantics.

A live Chromium regression renders the production Tree with an action and trailing checkbox, compiles its rendered Tailwind classes, and checks their measured adjacency and actual shared-border owner. Before the fix the gap was 0 px but the checkbox owner was absent; after it, the gap remains 0 px and the owner is the action group. The browser also checks the checkbox toggles and the button dispatches once. The test passes (1 test); one earlier browser run timed out during interaction, and a subsequent run completed with bounded interaction timeouts. Neutral fixture records expected geometry, ownership and interaction results.

## Files

- [🟦️.tsx](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/⚡️actions/🟦️.tsx)
- [seam.test.ts](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧪️tests/🪟️header-seam/seam.test.ts)
- [seam.json](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🌳️Tree/🧪️tests/🪟️header-seam/seam.json)
